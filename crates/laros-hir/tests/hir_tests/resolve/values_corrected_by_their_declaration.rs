//! The value `undefined` of `let x = undefined` adds no error, "since the declaration's advice
//! already writes `null`" (API reference → 3.10 JavaScript globals and what replaces them). So a
//! body holds which of its values are so, and its resolution leaves out their error alone.

use laros_diagnostics::Code;
use laros_hir::{Expr, FileKind};

use super::{full, named_resolutions, resolve_first_item};

/// The function `src`: its dump, what `undefined` or `nil` resolves to, and the codes, messages
/// and advice of the errors in it.
fn resolved(src: &str) -> (String, String, Vec<(Code, String, String)>) {
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, true);
    let names = named_resolutions(&body, &res);
    let [(_, resolution)] = names.as_slice() else {
        panic!("one name in {src}, not {names:?}");
    };
    let errors = full(&res)
        .into_iter()
        .map(|(code, _, message, fix, _)| (code, message, fix))
        .collect();
    (body.dump(), resolution.clone(), errors)
}

/// The dump of a function whose one statement declares `x`, with the line `corrected`.
fn dump(corrected: &str, ty: usize, value: usize, exprs: &str, types: &str) -> String {
    format!(
        "root: b0\n{corrected}locals:\n  l0: Local {{ name: Name(\"x\"), origin: Value(Const) }}\nblocks:\n  b0: Block {{ stmts: [Idx(0)], role: Unused }}\nstmts:\n  s0: Value {{ attr_args: [], kind: Const, ty: Idx({ty}), local: Idx(0), init: Some(Idx({value})) }}\nexprs:\n{exprs}types:\n{types}"
    )
}

fn no(name: &str) -> Vec<(Code, String, String)> {
    vec![(
        Code::F008,
        format!("Laros has no `{name}`"),
        String::from("Use `null`."),
    )]
}

#[test]
fn a_value_that_its_declarations_error_writes_as_null_is_unknown_with_no_error() {
    for name in ["undefined", "nil"] {
        for word in ["const", "let", "var"] {
            let src = format!("function void go() {{\n  {word} x = {name}\n}}\n");
            let path = format!("  e0: Path(Path {{ segments: [Name(\"{name}\")] }})\n");
            assert_eq!(
                resolved(&src),
                (
                    dump("corrected_values: e0\n", 0, 0, &path, "  t0: Missing\n"),
                    String::from("Unknown"),
                    Vec::new(),
                ),
                "{src}"
            );
        }
    }
}

/// The advice doesn't write these, so each keeps its error: one in parentheses, one before a
/// member, and one whose declaration has its type and so no error at all.
#[test]
fn any_other_undefined_keeps_its_error() {
    for name in ["undefined", "nil"] {
        let path = format!("  e0: Path(Path {{ segments: [Name(\"{name}\")] }})\n");
        let member = "  e1: Field { base: Idx(0), name: Name(\"length\"), optional: false }\n";
        let nullable = concat!(
            "  t0: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t1: Nullable(Idx(0))\n",
        );
        let missing = "  t0: Missing\n";
        for (declaration, dump) in [
            (format!("let x = ({name})"), dump("", 0, 0, &path, missing)),
            (
                format!("let x = {name}.length"),
                dump("", 0, 1, &format!("{path}{member}"), missing),
            ),
            (
                format!("string? x = {name}"),
                dump("", 1, 0, &path, nullable),
            ),
        ] {
            let src = format!("function void go() {{\n  {declaration}\n}}\n");
            assert_eq!(
                resolved(&src),
                (dump, String::from("Unknown"), no(name)),
                "{src}"
            );
        }
    }
}

/// What the declaration's error says of the value never hides a name that's there: type checking
/// reads what it resolves to.
#[test]
fn an_undefined_that_the_function_declares_is_its_own_there_too() {
    let src = "function void go(number undefined) {\n  let x = undefined\n}\n";
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, true);
    let corrected: Vec<&Expr> = body
        .corrected_values
        .iter()
        .map(|id| &body.exprs[*id])
        .collect();
    assert_eq!(
        corrected,
        body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>()
    );
    assert_eq!(
        named_resolutions(&body, &res),
        [(String::from("undefined"), String::from("local undefined#0"))]
    );
    assert_eq!(full(&res), []);
}
