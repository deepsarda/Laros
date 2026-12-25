//! `x is null`, `x is not null` and `x is not True` are how other languages write `x == null`,
//! `x != null` and `x != true`, and `x is not Admin` is `!(x is Admin)` (Language specification →
//! Expressions → is, rule 1). The one error is the parser's, so a body holds what was meant, and
//! nothing after it is checked as something else.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_body, lower_item_tree, lower_signature_body};
use laros_syntax::parse_file;

use crate::{fp, shown_codes};

/// The dumps of the block body and the signature body of the declaration `src`, whose syntax
/// errors are `codes`.
#[track_caller]
fn dumps(path: &str, src: &str, codes: &[Code]) -> [String; 2] {
    let parsed = parse_file(&fp(path), src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&fp(path), &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    [lower_body(&owner).0, lower_signature_body(&owner).0].map(|body| {
        assert_eq!(body.diagnostics, [], "{src}");
        body.dump()
    })
}

/// Where a condition stands: in a body's code, its markup, and a parameter's default value. Each is on a
/// line of its own, since a line shows one error.
const PLACES: [(&str, &str); 8] = [
    ("lib/a.lr", "function boolean go(number? x) { return § }\n"),
    (
        "lib/a.lr",
        "function void go(number? x) { if (§) { f(x) } else { g() } }\n",
    ),
    (
        "lib/a.lr",
        "function void go(number? x) { while (y && §) { f(x) } }\n",
    ),
    (
        "lib/a.lr",
        "function void go(number? x) { boolean b = § || y; f(b) }\n",
    ),
    (
        "lib/a.lr",
        "function void go(number? x) {\n  f(() => §,\n    [§, y])\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go(number? x, boolean b = §) { f(b) }\n",
    ),
    (
        "components/a.component.lr",
        "component A(number? x) {\n  <div hidden=@{§}>\n    @if (§) { <p>a</p> } b</div>\n}\n",
    ),
    (
        "components/a.component.lr",
        "component A(number? x) {\n  <p>@{if (§) 1 else 2}</p>\n}\n",
    ),
];

/// Asserts that `written` after each tested value lowers in each place as `right` does. `¤` is the
/// tested value.
#[track_caller]
fn assert_lowered_alike(written: &str, right: &str) {
    for tested in ["x", "p.q", "f(1)", "(x ?? 1)"] {
        let [written, right] = [written, right].map(|text| text.replace('¤', tested));
        for (path, place) in PLACES {
            let codes = vec![Code::S149; place.matches('§').count()];
            let src = place.replace('§', &written);
            let meant = dumps(path, &place.replace('§', &right), &[]);
            assert_eq!(dumps(path, &src, &codes), meant, "{src}");
        }
    }
}

#[test]
fn a_test_for_null_is_lowered_as_the_comparison_with_null() {
    assert_lowered_alike("¤ is null", "¤ == null");
}

#[test]
fn a_test_that_is_not_for_null_is_lowered_as_the_comparison_with_null() {
    for name in ["null", "None", "undefined", "nil"] {
        assert_lowered_alike(&format!("¤ is not {name}"), "¤ != null");
    }
}

#[test]
fn a_test_for_another_value_is_lowered_as_the_comparison_with_it() {
    for (written, right) in [
        ("¤ is true", "¤ == true"),
        ("¤ is not true", "¤ != true"),
        ("¤ is not True", "¤ != true"),
        ("¤ is not False", "¤ != false"),
        ("¤ is 3", "¤ == 3"),
        ("¤ is not \"a\"", "¤ != \"a\""),
    ] {
        assert_lowered_alike(written, right);
    }
}

#[test]
fn a_test_that_is_not_for_a_type_is_lowered_as_the_test_under_a_bang() {
    for ty in ["Admin", "lib.User", "string", "Map<string, List<Todo>>"] {
        assert_lowered_alike(&format!("¤ is not {ty}"), &format!("!(¤ is {ty})"));
    }
}

/// Fields stand in a pattern alone, and the advice leaves them out. The names they would have given are
/// refused, so a use of one is no second mistake.
#[test]
fn the_body_of_a_test_that_is_not_for_a_case_with_fields() {
    let [body, _] = dumps(
        "lib/a.lr",
        "function void go(Shape x) { f(x is not Circle(r)) }\n",
        &[Code::S149],
    );
    assert_eq!(
        body,
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (x)\n",
            "locals:\n",
            "  l0: Local { name: Name(\"x\"), origin: Param }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
            "stmts:\n",
            "  s0: Expr(Idx(5))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"f\")] })\n",
            "  e1: Path(Path { segments: [Name(\"x\")] })\n",
            "  e2: Is { value: Idx(1), target: Idx(0) }\n",
            "  e3: Unary { op: Not, operand: Idx(2) }\n",
            "  e4: Refused { names: [Name(\"r\")], value: Idx(3) }\n",
            "  e5: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(4) }] }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"Circle\")] }, args: [] }\n",
        )
    );
}

/// Written out, since two texts could be lowered alike and both wrong.
#[test]
fn the_body_of_a_test_that_is_not_for_none() {
    let [body, _] = dumps(
        "lib/a.lr",
        "function void go(number? x) { f(x is not None) }\n",
        &[Code::S149],
    );
    assert_eq!(
        body,
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (x)\n",
            "locals:\n",
            "  l0: Local { name: Name(\"x\"), origin: Param }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
            "stmts:\n",
            "  s0: Expr(Idx(4))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"f\")] })\n",
            "  e1: Path(Path { segments: [Name(\"x\")] })\n",
            "  e2: Null\n",
            "  e3: Binary { op: Ne, lhs: Idx(1), rhs: Idx(2) }\n",
            "  e4: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(3) }] }\n",
        )
    );
}
