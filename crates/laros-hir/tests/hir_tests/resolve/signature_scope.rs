//! Signature bodies resolve in scopes of their own (Compiler → 10. The front end → Name
//! resolution → Scopes inside a body, "A signature body's names"): the arguments of a
//! declaration's own attributes, and of a tag's parameters', see the file's scope and every
//! parameter; a record's attribute and field-check arguments see the file's scope
//! only; a default sees what's written before it, a later one is named by its own error, and a
//! default can't read itself.

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, BodyResolution, Expr, ExprId, FileKind, ItemTree, LocalId, Path, Resolution,
    ResolveAnchor, lower_item_tree, lower_signature_body, resolve_file_scope,
    resolve_signature_body,
};
use laros_syntax::parse_file;

use crate::{RelatedLocal, body_anchor, fp, related_local, render_diag_fix, render_diag_message};

type Full = (Code, ResolveAnchor, String, String, Option<RelatedLocal>);

/// The signature body of the file's `nth` item, and its resolution.
fn signature(src: &str, nth: usize) -> (ItemTree, Body, BodyResolution) {
    signature_in("lib/sig.lr", FileKind::Ordinary, src, nth)
}

/// [`signature`], in the file `path` of `kind`.
fn signature_in(
    path: &str,
    kind: FileKind,
    src: &str,
    nth: usize,
) -> (ItemTree, Body, BodyResolution) {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) =
        resolve_file_scope(&path, kind, &tree, std::slice::from_ref(&path), |_| None);
    assert_eq!(scope_errors, vec![]);
    let item = &tree.items[nth];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_signature_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_signature_body(&item.key, kind, &body, &scope);
    (tree, body, res)
}

fn full(res: &BodyResolution) -> Vec<Full> {
    res.diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                body_anchor(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
                related_local(d),
            )
        })
        .collect()
}

fn local(body: &Body, name: &str) -> LocalId {
    body.locals
        .iter()
        .find(|(_, l)| l.name == Name::new(name))
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("local `{name}` not found"))
}

fn uses(body: &Body, name: &str) -> Vec<ExprId> {
    body.exprs
        .iter()
        .filter(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new(name))))
        .map(|(id, _)| id)
        .collect()
}

fn unknown(at: ExprId, name: &str) -> Full {
    (
        Code::F007,
        ResolveAnchor::Expr(at),
        format!("`{name}` isn't declared"),
        String::from("Check the spelling, or declare or import it."),
        None,
    )
}

fn reads_itself(at: ExprId, name: &str) -> Full {
    (
        Code::F012,
        ResolveAnchor::Expr(at),
        format!(
            "the default of `{name}` reads `{name}` itself, which has no value until its default is worked out"
        ),
        format!(
            "Give `{name}` a default that doesn't read it, like a constant or a parameter or field written before it."
        ),
        None,
    )
}

fn resolutions(res: &BodyResolution) -> Vec<(ExprId, Resolution)> {
    res.expr_resolutions
        .iter()
        .map(|(id, r)| (id, r.clone()))
        .collect()
}

#[test]
fn a_tags_parameter_attribute_sees_every_parameter_and_names_no_later_one_as_an_error() {
    let (_, body, res) = signature_in(
        "db/sig.lr",
        FileKind::Database,
        "tag Stock(@check(limit > 0, x, nope) number x, number limit)\n",
        0,
    );
    let nope = uses(&body, "nope")[0];
    assert_eq!(full(&res), [unknown(nope, "nope")]);
    assert_eq!(
        resolutions(&res),
        [
            (
                uses(&body, "limit")[0],
                Resolution::Local(local(&body, "limit"))
            ),
            (uses(&body, "x")[0], Resolution::Local(local(&body, "x"))),
            (nope, Resolution::Unknown),
        ]
    );
}

#[test]
fn a_functions_own_attribute_sees_its_parameters_and_the_file() {
    let (tree, body, res) = signature(
        concat!(
            "record Todos { string owner }\n",
            "@reads(Todos(owner: owner))\n",
            "function number h(string owner) { return 1 }\n",
        ),
        1,
    );
    assert_eq!(full(&res), []);
    assert_eq!(
        resolutions(&res),
        [
            (
                uses(&body, "Todos")[0],
                Resolution::Item(tree.items[0].key.clone())
            ),
            (
                uses(&body, "owner")[0],
                Resolution::Local(local(&body, "owner"))
            ),
        ]
    );
}

#[test]
fn a_components_and_a_pages_own_attributes_see_their_parameters() {
    for (src, name) in [
        (
            "@check(n > 0) @range(n) component C(string label, number n) { <p>@{label}</p> }\n",
            "n",
        ),
        (
            "@shared(slug) page P(string slug) { <p>@{slug}</p> }\n",
            "slug",
        ),
    ] {
        let (_, body, res) = signature(src, 0);
        assert_eq!(full(&res), [], "{src}");
        let param = Resolution::Local(local(&body, name));
        assert_eq!(
            resolutions(&res),
            uses(&body, name)
                .into_iter()
                .map(|at| (at, param.clone()))
                .collect::<Vec<_>>(),
            "{src}"
        );
    }
}

#[test]
fn defaults_keep_their_order_rules_beside_attributes_that_see_every_parameter() {
    let (_, body, res) = signature(
        "@check(b, a) function void k(number a = b, number b = b) {}\n",
        0,
    );
    let [a, b] = [local(&body, "a"), local(&body, "b")];
    let [checked, before, itself] = uses(&body, "b")[..] else {
        panic!("three uses of b");
    };
    assert_eq!(
        full(&res),
        [
            (
                Code::F009,
                ResolveAnchor::Expr(before),
                String::from("the default of `a` reads `b`, a parameter written after it"),
                String::from("Move `b` before `a`, or work the value out in the body."),
                None,
            ),
            reads_itself(itself, "b"),
        ]
    );
    // Each name still resolves, so its type is known and nothing else is reported.
    assert_eq!(
        resolutions(&res),
        [
            (checked, Resolution::Local(b)),
            (uses(&body, "a")[0], Resolution::Local(a)),
            (before, Resolution::Local(b)),
            (itself, Resolution::Local(b)),
        ]
    );
}

#[test]
fn a_parameter_default_reading_itself_is_one_error() {
    let (_, body, res) = signature("function number f(number x = x) { return x }\n", 0);
    let x = uses(&body, "x")[0];
    assert_eq!(full(&res), [reads_itself(x, "x")]);
    assert_eq!(
        resolutions(&res),
        [(x, Resolution::Local(local(&body, "x")))]
    );
}

#[test]
fn a_records_attribute_and_field_checks_see_the_file_and_never_its_fields() {
    let (tree, body, res) = signature(
        concat!(
            "number limit = 9\n",
            "@status(code) record R { @length(1, limit) string title; number limit = 3; number z = z }\n",
        ),
        1,
    );
    let code = uses(&body, "code")[0];
    let z = uses(&body, "z")[0];
    assert_eq!(full(&res), [unknown(code, "code"), reads_itself(z, "z")]);
    assert_eq!(
        resolutions(&res),
        [
            (code, Resolution::Unknown),
            (
                uses(&body, "limit")[0],
                Resolution::Item(tree.items[0].key.clone())
            ),
            (z, Resolution::Local(local(&body, "z"))),
        ]
    );
}

#[test]
fn a_record_field_default_sees_the_fields_written_before_it() {
    let (_, body, res) = signature("record Range { number from; number to = from + 1 }\n", 0);
    assert_eq!(full(&res), []);
    assert_eq!(
        resolutions(&res),
        [(
            uses(&body, "from")[0],
            Resolution::Local(local(&body, "from"))
        )]
    );
}
