//! `BodyResolution::key_errors`: the error each bare key would have if its braces were a map,
//! kept for the type checker where one of the keys is a string. There "a bare key that names
//! nothing in scope is an error only once the expected type is known to be a map" (Language
//! specification → Expressions → Literals), so none is among the body's own errors.

use laros_diagnostics::{
    Message,
    messages::{F006, F007, F009, F010},
};
use laros_hir::{Body, BodyResolution, ExprId, FileKind, ResolveAnchor};

use crate::resolve::{
    Full, full, full_at, local, resolve_first_item, resolve_first_signature, uses,
};
use crate::{
    RelatedLocal, RelatedLocalKind, body_anchor, related_local, render_diag_fix,
    render_diag_message,
};

/// Every held error of `res`, in order, with its key, as [`full`] gives a body's own.
fn held_with_keys(res: &BodyResolution) -> Vec<(ExprId, Full)> {
    res.key_errors
        .iter()
        .map(|(key, d)| {
            let error = (
                d.code(),
                body_anchor(d),
                render_diag_message(&d.message),
                render_diag_fix(&d.message),
                related_local(d),
            );
            (*key, error)
        })
        .collect()
}

/// Every held error of `res`, in order, each at its key.
fn held(res: &BodyResolution) -> Vec<Full> {
    held_with_keys(res)
        .into_iter()
        .map(|(key, error)| {
            assert_eq!(error.1, ResolveAnchor::Expr(key));
            error
        })
        .collect()
}

/// One of each: a name near none, one near a name in scope, one declared below, a JavaScript
/// name, and one that's in scope and so has no error, on both sides of the quoted key and in
/// braces inside them.
#[test]
fn each_bare_key_beside_a_quoted_one_keeps_its_own_error_in_written_order() {
    let src = concat!(
        "function void f(string color, number k) {\n",
        "  g({ zebra: 1, colr: 2, \"function\": 3, later: 4, k: 5, inner: { document: 6, \"if\": 7 } })\n",
        "  string later = \"a\"\n",
        "}\n",
        "function void g(Map<string, number> all) { }\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(full(&res), []);

    let key = |name: &str| ResolveAnchor::Expr(uses(&body, name)[0]);
    let later = local(&body, "later");
    let (code, message, fix) = crate::replaced("document");
    assert_eq!(
        held(&res),
        [
            full_at(key("zebra"), F007::Unknown { name: "zebra" }, None),
            full_at(
                key("colr"),
                F007::Near {
                    name: "colr",
                    near: "color"
                },
                None
            ),
            full_at(
                key("later"),
                F006 {
                    name: "later",
                    line: format!("[f block local {}]", later.into_raw())
                },
                Some(RelatedLocal {
                    local: later,
                    kind: RelatedLocalKind::DeclaredBelow,
                })
            ),
            full_at(key("inner"), F007::Unknown { name: "inner" }, None),
            (code, key("document"), message, fix, None),
        ]
    );
}

#[test]
fn a_key_that_reads_a_later_parameter_in_a_default_keeps_its_error() {
    let src = "function void f(Tool a = { b: 1, \"function\": 2 }, string b = \"a\") { }\nrecord Tool { string id }\n";
    let (body, res) = resolve_first_signature("lib/a.lr", FileKind::Ordinary, src);
    assert_eq!(full(&res), []);
    assert_eq!(
        held(&res),
        [full_at(
            ResolveAnchor::Expr(uses(&body, "b")[0]),
            F009 {
                name: "a",
                later: "b",
            },
            None
        )]
    );
}

/// With no string among the keys the braces are a map's, whose error is the body's own, or an
/// object's, whose keys are read as no name at all. A string with a hole is no field's name.
#[test]
fn where_no_key_is_a_string_no_error_is_held() {
    for (braces, own) in [
        ("{ mode: 1, 2: 3 }", 1),
        ("{ mode: 1, \"b@{k}\": 3 }", 1),
        ("{ mode: 1, other: 3 }", 0),
        ("{ \"a\": 1, \"b\": 3 }", 0),
        ("{ \"a\": mode, \"b\": 3 }", 1),
        ("{ mode.id: 1, \"b\": 3 }", 1),
        ("[mode, \"b\"]", 1),
    ] {
        let src = format!("function void f(string k) {{\n  log.info({braces})\n}}\n");
        let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
        assert_eq!(held(&res), [], "{braces}");
        // Beside a string, a value may be one too.
        let message = if braces.contains("\"a\": mode") || braces.starts_with('[') {
            Message::from(F007::UnknownOrAText { name: "mode" })
        } else {
            Message::from(F007::Unknown { name: "mode" })
        };
        let expected: Vec<Full> = (0..own)
            .map(|nth| {
                let at = ResolveAnchor::Expr(uses(&body, "mode")[nth]);
                full_at(at, message.clone(), None)
            })
            .collect();
        assert_eq!(full(&res), expected, "{braces}");
    }
}

/// The error is at the initializer whose call reaches the read, as ever, and kept with the key
/// that may be that read. Where another read of the value is certain, that one is the body's own
/// error, and nothing is left to wait.
#[test]
fn an_initializer_that_reaches_a_key_keeps_its_error_with_that_key() {
    let component = |result: &str| {
        let src = format!(
            concat!(
                "component C() {{\n",
                "  function Map<string, number> first() {{ return second() }}\n",
                "  Map<string, number> t = first()\n",
                "  number mode = 1\n",
                "  function Map<string, number> second() {{ return {} }}\n",
                "  <p>@{{t.size}}</p>\n",
                "}}\n",
            ),
            result
        );
        resolve_first_item(
            "components/c.component.lr",
            FileKind::Component,
            &src,
            false,
        )
    };
    let reads_below = |body: &Body| {
        full_at(
            ResolveAnchor::Expr(uses(body, "first")[0]),
            F010 {
                name: "t",
                function: "first",
                later: "mode",
            },
            None,
        )
    };

    let (body, res) = component("{ mode: 1, \"function\": 2 }");
    assert_eq!(full(&res), []);
    assert_eq!(
        held_with_keys(&res),
        [(uses(&body, "mode")[0], reads_below(&body))]
    );

    for certain in [
        "{ mode: mode, \"function\": 2 }",
        "{ mode: 1, \"function\": mode }",
    ] {
        let (body, res) = component(certain);
        assert_eq!(full(&res), [reads_below(&body)], "{certain}");
        assert_eq!(held_with_keys(&res), [], "{certain}");
    }
}

/// The value a key may be reading is declared above the initializer, so the read is a good one,
/// and so is the key.
#[test]
fn a_key_spelled_like_a_value_above_the_initializer_that_reaches_it_is_no_error() {
    let (_, res) = resolve_first_item(
        "components/c.component.lr",
        FileKind::Component,
        concat!(
            "component C() {\n",
            "  number mode = 1\n",
            "  function Map<string, number> first() { return second() }\n",
            "  Map<string, number> t = first()\n",
            "  number later = 2\n",
            "  function Map<string, number> second() { return { mode: 1, \"function\": 2 } }\n",
            "  <p>@{t.size}</p>\n",
            "}\n",
        ),
        false,
    );
    assert_eq!(full(&res), []);
    assert_eq!(held_with_keys(&res), []);
}
