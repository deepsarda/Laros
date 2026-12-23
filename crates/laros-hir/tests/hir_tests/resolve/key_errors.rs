//! `BodyResolution::key_errors`: the error each bare key would have if its braces were a map,
//! kept for the type checker where one of the keys is a string. There "a bare key that names
//! nothing in scope is an error only once the expected type is known to be a map" (Language
//! specification → Expressions → Literals), so none is among the body's own errors.

use laros_diagnostics::Code;
use laros_hir::{Body, BodyResolution, ExprId, FileKind, ResolveAnchor};

use crate::resolve::{Full, full, local, resolve_first_item, resolve_first_signature, uses};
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
                d.code,
                body_anchor(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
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
    assert_eq!(
        held(&res),
        [
            (
                Code::F007,
                key("zebra"),
                String::from("`zebra` isn't declared"),
                String::from("Check the spelling, or declare or import it."),
                None,
            ),
            (
                Code::F007,
                key("colr"),
                String::from("`colr` isn't declared"),
                String::from("Check the spelling, or declare or import it. Did you mean `color`?"),
                None,
            ),
            (
                Code::F006,
                key("later"),
                format!(
                    "`later` isn't declared yet: it's declared below, at [f block local {}]",
                    later.into_raw()
                ),
                String::from("Move its declaration above this line."),
                Some(RelatedLocal {
                    local: later,
                    kind: RelatedLocalKind::DeclaredBelow,
                }),
            ),
            (
                Code::F007,
                key("inner"),
                String::from("`inner` isn't declared"),
                String::from("Check the spelling, or declare or import it."),
                None,
            ),
            (
                Code::F008,
                key("document"),
                String::from("Laros has no `document`"),
                String::from("Use `dom.document`."),
                None,
            ),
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
        [(
            Code::F009,
            ResolveAnchor::Expr(uses(&body, "b")[0]),
            String::from("the default of `a` reads `b`, a parameter written after it"),
            String::from("Move `b` before `a`, or work the value out in the body."),
            None,
        )]
    );
}

/// With no string among the keys the braces are a map's, whose error is the body's own, or an
/// object's, whose keys are read as no name at all. A string with a hole is no field's name.
#[test]
fn where_no_key_is_a_string_no_error_is_held() {
    for (braces, own) in [
        ("{ mode: 1, 2: 3 }", 1),
        ("{ mode: 1, \"b${k}\": 3 }", 1),
        ("{ mode: 1, other: 3 }", 0),
        ("{ \"a\": 1, \"b\": 3 }", 0),
        ("{ \"a\": mode, \"b\": 3 }", 1),
        ("{ mode.id: 1, \"b\": 3 }", 1),
        ("[mode, \"b\"]", 1),
    ] {
        let src = format!("function void f(string k) {{\n  log.info({braces})\n}}\n");
        let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
        assert_eq!(held(&res), [], "{braces}");
        let expected: Vec<Full> = (0..own)
            .map(|nth| {
                (
                    Code::F007,
                    ResolveAnchor::Expr(uses(&body, "mode")[nth]),
                    String::from("`mode` isn't declared"),
                    String::from("Check the spelling, or declare or import it."),
                    None,
                )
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
        (
            Code::F010,
            ResolveAnchor::Expr(uses(body, "first")[0]),
            String::from(
                "`t` is set by calling first, which calls second, which reads `mode`, declared below",
            ),
            String::from("Move `mode` above `t`."),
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
