//! `assert`, `mock` and `provide` (Language specification → Statements → Statements in a
//! test) and the test helpers (API reference → 19.1 Writing a test): the three statements
//! lower in a `test` block and are ordinary names everywhere else; the helpers are in scope in a
//! `test` block and anywhere in a `.test.lr` file, and nowhere else; and a test's body is of
//! the test kind (Effects and contexts: "A test body has its own context").

use laros_base::{ArenaMap, Idx, Name};
use laros_diagnostics::messages::{F007, F034};
use laros_diagnostics::words::Place;
use laros_hir::{
    BinaryOp, Block, BlockRole, BodyKind, BodyKinds, CallArg, Expr, ExprId, FileKind, ItemKind,
    Literal, NumberBits, Path, ResolveAnchor, Stmt, compute_body_kinds,
};

use crate::of_word;
use crate::resolve::{
    Full, fixed, full, full_at, named_resolutions, resolution_text, resolve_first_item,
};

fn e(raw: u32) -> ExprId {
    Idx::from_raw(raw)
}

fn path(name: &str) -> Expr {
    Expr::Path(Path::single(Name::new(name)))
}

fn number(n: f64) -> Expr {
    Expr::Lit(Literal::Number(NumberBits::from_f64(n)))
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|&(a, b)| (String::from(a), String::from(b)))
        .collect()
}

fn assert_outside_a_test(at: ExprId) -> Full {
    let (code, message, fix) = of_word("assert", Place::Statement);
    (code, ResolveAnchor::Expr(at), message, fix, None)
}

fn not_declared(at: ExprId, name: &str, near: Option<&str>) -> Full {
    let at = ResolveAnchor::Expr(at);
    match near {
        Some(near) => fixed(
            full_at(at, F007::Near { name, near }, None),
            &format!("not safe: `{near}`"),
        ),
        None => full_at(at, F007::Unknown { name }, None),
    }
}

fn no_function(at: ExprId, name: &str) -> Full {
    full_at(ResolveAnchor::Expr(at), F007::Function { name }, None)
}

#[test]
fn a_tests_provide_mock_and_assert_lower_in_order_and_their_values_resolve() {
    let src = concat!(
        "test \"counts\" {\n",
        "  provide Viewer { name: \"Asha\" }\n",
        "  mock listTodos => 1\n",
        "  assert listTodos() == 1\n",
        "}\n",
        "function number listTodos() { return 0 }\n",
        "record Viewer { string name }\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        body.stmts
            .iter()
            .map(|(_, s)| s.clone())
            .collect::<Vec<_>>(),
        [
            Stmt::Provide(e(1)),
            Stmt::Mock {
                target: e(2),
                value: e(3),
            },
            Stmt::Assert(e(7)),
        ]
    );
    assert_eq!(
        body.exprs
            .iter()
            .map(|(_, x)| x.clone())
            .collect::<Vec<_>>(),
        [
            Expr::Lit(Literal::String(String::from("Asha"))),
            Expr::Record {
                ty: Idx::from_raw(0),
                fields: vec![(Name::new("name"), e(0))],
            },
            path("listTodos"),
            number(1.0),
            path("listTodos"),
            Expr::Call {
                callee: e(4),
                type_args: vec![],
                args: vec![],
            },
            number(1.0),
            Expr::Binary {
                op: BinaryOp::Eq,
                lhs: e(5),
                rhs: e(6),
            },
        ]
    );
    // A test's block has no value of its own.
    assert_eq!(
        body.blocks
            .iter()
            .map(|(_, b)| b.clone())
            .collect::<Vec<_>>(),
        [Block {
            stmts: body.stmts.iter().map(|(id, _)| id).collect(),
            role: BlockRole::Unused,
        }]
    );
    assert_eq!(full(&res), []);
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("listTodos", "item listTodos"),
            ("listTodos", "item listTodos"),
        ])
    );
    assert_eq!(
        res.type_resolutions
            .iter()
            .map(|(_, r)| resolution_text(&body, r))
            .collect::<Vec<_>>(),
        ["item Viewer"]
    );
    assert_eq!(
        compute_body_kinds(ItemKind::Test, FileKind::Ordinary, &body, &res),
        BodyKinds {
            root: BodyKind::Test,
            inner: Default::default(),
        }
    );
}

/// A mock's target is a name the test uses: one that names nothing is the one error, at the
/// `mock` statement, and the target resolves to `Unknown`. With members after it, the head is
/// still the one error and its members resolve to nothing.
#[test]
fn a_mock_of_a_name_that_names_nothing_is_one_error_at_the_mock() {
    for (src, target) in [
        ("test \"t\" {\n  mock nope => 1\n}\n", e(0)),
        (
            "test \"t\" {\n  mock nope.users.isAdmin => false\n}\n",
            e(2),
        ),
    ] {
        let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
        let (mock, stmt) = body.stmts.iter().next().expect("the mock");
        assert_eq!(
            *stmt,
            Stmt::Mock {
                target,
                value: Idx::from_raw(target.into_raw() + 1),
            },
            "{src}"
        );
        assert_eq!(
            full(&res),
            [full_at(
                ResolveAnchor::Stmt(mock),
                F007::Function { name: "nope" },
                None
            )],
            "{src}"
        );
        assert_eq!(
            named_resolutions(&body, &res),
            pairs(&[("nope", "Unknown")]),
            "{src}"
        );
        assert_eq!(res.member_resolutions, ArenaMap::default(), "{src}");
    }
}

/// "Outside every `test` declaration, the three words are ordinary names": a function may
/// declare one. Calling an `assert` that nobody declared gets the error of its row, in a `.test.lr`
/// file's helper function as anywhere else.
#[test]
fn outside_a_test_assert_mock_and_provide_are_ordinary_names() {
    let src = concat!(
        "function number f() {\n",
        "  number mock = 1\n",
        "  assert(true)\n",
        "  return mock\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert!(
        body.stmts
            .iter()
            .all(|(_, s)| !matches!(s, Stmt::Assert(_) | Stmt::Mock { .. } | Stmt::Provide(_)))
    );
    let mock = crate::resolve::local(&body, "mock").into_raw();
    assert_eq!(full(&res), [assert_outside_a_test(e(1))]);
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("assert", "Unknown"),
            ("mock", &format!("local mock#{mock}"))
        ])
    );

    let (body, res) = resolve_first_item(
        "lib/a.test.lr",
        FileKind::Test,
        "function void f() {\n  assert(true)\n}\n",
        false,
    );
    assert_eq!(
        body.exprs
            .iter()
            .map(|(_, x)| x.clone())
            .collect::<Vec<_>>(),
        [
            path("assert"),
            Expr::Lit(Literal::Bool(true)),
            Expr::Call {
                callee: e(0),
                type_args: vec![],
                args: vec![CallArg {
                    name: None,
                    value: e(1),
                }],
            },
        ]
    );
    assert_eq!(full(&res), [assert_outside_a_test(e(0))]);
}

const HELPERS: &str = concat!(
    "  Screen s = render(<p>a</p>)\n",
    "  network.offline()\n",
    "  clock.advance(1s)\n",
    "  s.getByRole(\"button\").click()\n",
);

/// The test helpers are built in, with no import, in a `test` block (API reference → 19.1
/// Writing a test). `getByRole` and `click` are members, which wait for type checking.
#[test]
fn the_test_helpers_are_in_scope_in_a_test_block() {
    let src = format!("test \"t\" {{\n{HELPERS}}}\n");
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
    assert_eq!(full(&res), []);
    let s = crate::resolve::local(&body, "s").into_raw();
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("render", "std render"),
            ("network", "std network"),
            ("clock", "std clock"),
            ("s", &format!("local s#{s}")),
        ])
    );
    assert_eq!(
        res.type_resolutions
            .iter()
            .map(|(_, r)| resolution_text(&body, r))
            .collect::<Vec<_>>(),
        ["std Screen"]
    );
}

/// "Anywhere in a `.test.lr` file": a helper function there can render and return its
/// `Screen`, and its body is of the test kind.
#[test]
fn the_test_helpers_are_in_scope_in_a_test_files_function_and_its_body_is_a_tests() {
    let src = format!("function void f() {{\n{HELPERS}}}\n");
    let (body, res) = resolve_first_item("lib/a.test.lr", FileKind::Test, &src, false);
    assert_eq!(full(&res), []);
    let s = crate::resolve::local(&body, "s").into_raw();
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("render", "std render"),
            ("network", "std network"),
            ("clock", "std clock"),
            ("s", &format!("local s#{s}")),
        ])
    );
    assert_eq!(
        compute_body_kinds(ItemKind::Function, FileKind::Test, &body, &res).root,
        BodyKind::Test
    );
}

/// Outside a test, the helpers aren't in scope: each is the error an unknown name is, and the
/// `Screen` type an unknown type, while the members wait.
#[test]
fn outside_a_test_the_test_helpers_are_unknown_names() {
    let src = format!("function void f() {{\n{HELPERS}}}\n");
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
    let render = crate::resolve::uses(&body, "render")[0];
    let network = crate::resolve::uses(&body, "network")[0];
    let clock = crate::resolve::uses(&body, "clock")[0];
    assert_eq!(
        full(&res),
        [
            full_at(
                ResolveAnchor::TypeSegment {
                    ty: Idx::from_raw(0),
                    segment: 0,
                },
                F034::Unknown { name: "Screen" },
                None
            ),
            no_function(render, "render"),
            not_declared(network, "network", None),
            not_declared(clock, "clock", None),
        ]
    );
    assert_eq!(
        compute_body_kinds(ItemKind::Function, FileKind::Ordinary, &body, &res).root,
        BodyKind::WaitedCalls
    );
}

/// `click()` and `fill("…")` are a `Locator`'s members (API reference → 19.2 Rendering and
/// finding), not helpers: written bare in a test they name nothing. `clock`, a helper one edit
/// from `click`, is offered.
#[test]
fn a_locators_members_written_bare_in_a_test_are_unknown_names() {
    let src = "test \"t\" {\n  click()\n  fill(\"x\")\n}\n";
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        [
            not_declared(
                crate::resolve::uses(&body, "click")[0],
                "click",
                Some("clock"),
            ),
            no_function(crate::resolve::uses(&body, "fill")[0], "fill"),
        ]
    );
}
