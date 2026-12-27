//! JavaScript's `undefined` and Go's `nil` as a declaration's value. They're names like any other, so one that
//! the program doesn't declare has an error of its own (`docs/errors.md`), beside the one of a declaration
//! that's written as in another language.

use laros_diagnostics::{Code, words::Place};
use laros_hir::FileKind;
use laros_syntax::parse_file;

use super::whole_file::{Found, resolve_whole_file};
use super::{full, named_resolutions, resolve_first_item};
use crate::same_lines::assert_same_lines;
use crate::{fp, of_word, shown_codes};

const NAMES: [&str; 2] = ["undefined", "nil"];

/// The codes of the syntax errors of `src`, the dump of its one function, what each name in it
/// resolves to, and the codes, messages and advice of its errors.
fn resolved(src: &str) -> Resolved {
    let file = fp("lib/a.lr");
    let parsed = parse_file(&file, src);
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, true);
    let errors = full(&res)
        .into_iter()
        .map(|(code, _, message, fix, _)| (code, message, fix))
        .collect();
    Resolved {
        syntax: shown_codes(&parsed),
        dump: body.dump(),
        names: named_resolutions(&body, &res),
        errors,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Resolved {
    syntax: Vec<Code>,
    dump: String,
    names: Vec<(String, String)>,
    errors: Vec<(Code, String, String)>,
}

/// The dump of a function whose one statement declares `x` with the value `value`.
fn dump(ty: usize, value: usize, exprs: &str, types: &str) -> String {
    format!(
        "root: b0\nlocals:\n  l0: Local {{ name: Name(\"x\"), origin: Value(Const) }}\nblocks:\n  b0: Block {{ stmts: [Idx(0)], role: Unused }}\nstmts:\n  s0: Value {{ attr_args: [], kind: Const, ty: Idx({ty}), local: Idx(0), init: Some(Idx({value})) }}\nexprs:\n{exprs}types:\n{types}"
    )
}

const NO_TYPE: &str = "  t0: Missing\n";
const STRING: &str = "  t0: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n";

/// The error of `name` in `declaration`. Its quick fix writes `null`, but not before a member, which `null`
/// has none of.
fn no(name: &str, declaration: &str) -> Vec<(Code, String, String)> {
    let (code, message, mut fix) = crate::replaced(name);
    if !declaration.ends_with(".length") {
        fix.push_str("\n[quick fix, safe: `null`]");
    }
    vec![(code, message, fix)]
}

/// No advice writes these, so each keeps its error: one behind a word or a sign whose row says how a
/// variable is made, one whose declaration has its type and so no error at all, and those whose error is
/// of the type alone.
#[test]
fn any_other_undefined_keeps_its_error() {
    for name in NAMES {
        let path = format!("  e0: Path(Path {{ segments: [Name(\"{name}\")] }})\n");
        let member = "  e1: Field { base: Idx(0), name: Name(\"length\"), optional: false }\n";
        let nullable = format!("{STRING}  t1: Nullable(Idx(0))\n");
        for (declaration, code, dump) in [
            (
                format!("const x = {name}"),
                Some(Code::S159),
                dump(0, 0, &path, NO_TYPE),
            ),
            (
                format!("let x: string = ({name})"),
                Some(Code::S159),
                dump(0, 0, &path, STRING),
            ),
            (
                format!("var x = {name}.length"),
                Some(Code::S159),
                dump(0, 1, &format!("{path}{member}"), NO_TYPE),
            ),
            (
                format!("string? x := {name}"),
                Some(Code::S159),
                dump(1, 0, &path, &nullable),
            ),
            (
                format!("x := {name}.length"),
                Some(Code::S159),
                dump(0, 1, &format!("{path}{member}"), NO_TYPE),
            ),
            (
                format!("string? x = {name}"),
                None,
                dump(1, 0, &path, &nullable),
            ),
            (
                format!("string x: string = {name}"),
                Some(Code::S104),
                dump(0, 0, &path, STRING),
            ),
            (
                format!("x: string = {name}"),
                Some(Code::S104),
                dump(0, 0, &path, STRING),
            ),
        ] {
            let src = format!("function void go() {{\n  {declaration}\n}}\n");
            let expected = Resolved {
                syntax: code.into_iter().collect(),
                dump,
                names: vec![(String::from(name), String::from("Unknown"))],
                errors: no(name, &declaration),
            };
            let found = resolved(&src);
            assert_same_lines!(found.dump, expected.dump, "{src}");
            assert_eq!(found, expected, "{src}");
        }
    }
}

/// A program may have a name of its own called so, and each use of it is that one.
#[test]
fn a_name_the_program_declares_is_its_own() {
    for name in NAMES {
        let src = format!(
            concat!(
                "function void go(string? {name}) {{\n",
                "  let a = {name}\n",
                "  string? b = {name}\n",
                "  mut string? c = ({name})\n",
                "  c = {name}\n",
                "  if (c == {name}) {{ return }}\n",
                "}}\n",
            ),
            name = name
        );
        let file = resolve_whole_file("lib/a.lr", &src);
        let own = "local 1:26";
        assert_eq!(
            file.names,
            [
                String::from("1:10 void = std void"),
                String::from("1:18 string = std string"),
                format!("2:11 {name} = {own}"),
                String::from("3:3 string = std string"),
                format!("3:15 {name} = {own}"),
                String::from("4:7 string = std string"),
                format!("4:20 {name} = {own}"),
                String::from("5:3 c = local 4:15"),
                format!("5:7 {name} = {own}"),
                String::from("6:7 c = local 4:15"),
                format!("6:12 {name} = {own}"),
            ]
        );
        let (code, message, fix) = of_word("let", Place::Statement);
        let of_the_let = Found {
            code,
            at: String::from("2:3"),
            text: String::from("let"),
            message,
            fix,
        };
        assert_eq!(file.errors, [of_the_let]);
    }
}
