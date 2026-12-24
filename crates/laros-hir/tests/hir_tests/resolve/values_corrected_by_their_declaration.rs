//! "A value that the declaration's error already writes, like the `undefined` of
//! `let x = undefined`, whose advice says `null`, is `Missing`" (Compiler → 10. The front end →
//! Bodies): the node says that its error was given, so nothing looks the name up, and nothing more
//! is said of it. Where no error writes the value, it's a name like any other.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, FileKind, lower_body, lower_item_tree, lower_signature_body};
use laros_syntax::parse_file;

use super::whole_file::{Found, resolve_whole_file};
use super::{full, named_resolutions, resolve_first_item};
use crate::fp;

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
        syntax: parsed.errors().iter().map(|error| error.code).collect(),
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

fn no(name: &str) -> Vec<(Code, String, String)> {
    vec![(
        Code::F008,
        format!("Laros has no `{name}`"),
        String::from("Use `null`."),
    )]
}

#[test]
fn a_value_that_its_declarations_error_writes_as_null_is_missing() {
    let nullable = format!("{STRING}  t1: Nullable(Idx(0))\n");
    for name in NAMES {
        for (declaration, code, ty, types) in [
            ("const x =", Code::S156, 0, NO_TYPE),
            ("let x =", Code::S156, 0, NO_TYPE),
            ("var x =", Code::S156, 0, NO_TYPE),
            ("let x: string =", Code::S156, 0, STRING),
            ("x :=", Code::S149, 0, NO_TYPE),
            ("string x :=", Code::S149, 0, STRING),
            ("string? x :=", Code::S149, 1, &nullable),
            ("string x: string =", Code::S174, 0, STRING),
            ("string? x: string? =", Code::S174, 1, &nullable),
        ] {
            let src = format!("function void go() {{\n  {declaration} {name}\n}}\n");
            let expected = Resolved {
                syntax: vec![code],
                dump: dump(ty, 0, "  e0: Missing\n", types),
                names: vec![],
                errors: vec![],
            };
            assert_eq!(resolved(&src), expected, "{src}");
        }
    }
}

/// The block body and the signature body of the one declaration of `src`, whose only error is
/// `code`.
#[track_caller]
fn dumps(src: &str, code: Code) -> [String; 2] {
    let file = fp("lib/a.lr");
    let parsed = parse_file(&file, src);
    let codes: Vec<Code> = parsed.errors().iter().map(|error| error.code).collect();
    assert_eq!(codes, [code], "{src}");
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    [
        lower_body(&owner).0.dump(),
        lower_signature_body(&owner).0.dump(),
    ]
}

/// The block body of a constant is its value.
#[test]
fn the_value_of_a_files_constant_that_its_error_writes_as_null_is_missing() {
    let block = concat!(
        "root: b0\n",
        "blocks:\n",
        "  b0: Block { stmts: [Idx(0)], role: Value }\n",
        "stmts:\n",
        "  s0: Expr(Idx(0))\n",
        "exprs:\n",
        "  e0: Missing\n",
    );
    for name in NAMES {
        for (declaration, code) in [
            ("const x =", Code::S156),
            ("export let x =", Code::S156),
            ("x :=", Code::S149),
            ("string x :=", Code::S149),
            ("string x: string =", Code::S174),
        ] {
            let src = format!("{declaration} {name}\n");
            assert_eq!(dumps(&src, code)[0], block, "{src}");
        }
    }
}

/// The error of a function kept in a constant writes its whole header, its defaults too:
/// `function … f(string? a = null, …)`. Such a function is one of the body it's in, or one of the
/// file.
#[test]
fn a_default_that_the_error_of_a_function_kept_in_a_constant_writes_as_null_is_missing() {
    let in_a_function = r#"root: b1
locals:
  l0: Local { name: Name("f"), origin: Function }
  l1: Local { name: Name("a"), origin: Param }
  l2: Local { name: Name("b"), origin: Param }
  l3: Local { name: Name("c"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
  b1: Block { stmts: [Idx(1)], role: Unused }
stmts:
  s0: Return(Some(Idx(3)))
  s1: Function(Idx(0))
exprs:
  e0: Missing
  e1: Lit(Number(1))
  e2: Missing
  e3: Path(Path { segments: [Name("a")] })
types:
  t0: Named { path: Path { segments: [Name("string")] }, args: [] }
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Missing
inner:
  in0: InnerBody { name: Some(Name("f")), local: Some(Idx(0)), origin: NestedFunction { is_void: false }, type_params: [], params: [(Idx(1), Idx(0)), (Idx(2), Idx(1)), (Idx(3), Idx(2))], return_type: None, clauses: [], attr_args: [], param_defaults: [(Idx(1), Idx(0)), (Idx(2), Idx(1)), (Idx(3), Idx(2))], block: Idx(0) }
"#;
    let of_the_file = r#"root: b0
params:
  l0 (a): t0
  l1 (b): t1
  l2 (c): t2
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("b"), origin: Param }
  l2: Local { name: Name("c"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Missing
  e1: Lit(Number(1))
  e2: Missing
types:
  t0: Named { path: Path { segments: [Name("string")] }, args: [] }
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Missing
signature_entries:
  param_defaults: (Idx(0), Idx(0))
  param_defaults: (Idx(1), Idx(1))
  param_defaults: (Idx(2), Idx(2))
"#;
    for name in NAMES {
        let kept =
            format!("const f = (a: string = {name}, b: number = 1, c = {name}) => {{ return a }}");
        let src = format!("function void go() {{\n  {kept}\n}}\n");
        let expected = Resolved {
            syntax: vec![Code::S156],
            dump: String::from(in_a_function),
            names: vec![(String::from("a"), String::from("local a#1"))],
            errors: vec![],
        };
        assert_eq!(resolved(&src), expected, "{src}");

        let src = format!("{kept}\n");
        assert_eq!(dumps(&src, Code::S156)[1], of_the_file, "{src}");
    }
}

/// The advice doesn't write these, so each keeps its error: one in parentheses, one before a
/// member, one whose declaration has its type and so no error at all, and those whose error is of
/// the type alone.
#[test]
fn any_other_undefined_keeps_its_error() {
    for name in NAMES {
        let path = format!("  e0: Path(Path {{ segments: [Name(\"{name}\")] }})\n");
        let member = "  e1: Field { base: Idx(0), name: Name(\"length\"), optional: false }\n";
        let nullable = format!("{STRING}  t1: Nullable(Idx(0))\n");
        for (declaration, code, dump) in [
            (
                format!("let x = ({name})"),
                Some(Code::S156),
                dump(0, 0, &path, NO_TYPE),
            ),
            (
                format!("let x = {name}.length"),
                Some(Code::S156),
                dump(0, 1, &format!("{path}{member}"), NO_TYPE),
            ),
            (
                format!("x := {name}.length"),
                Some(Code::S149),
                dump(0, 1, &format!("{path}{member}"), NO_TYPE),
            ),
            (
                format!("string? x = {name}"),
                None,
                dump(1, 0, &path, &nullable),
            ),
            (
                format!("any x := {name}"),
                Some(Code::S150),
                dump(0, 0, &path, NO_TYPE),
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
                errors: no(name),
            };
            assert_eq!(resolved(&src), expected, "{src}");
        }
    }
}

/// A program may have a name of its own called so, and each use of it is that one, but where an
/// error rewrites the use as `null`.
#[test]
fn a_name_the_program_declares_is_its_own_where_no_error_rewrites_it() {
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
        let of_the_let = Found {
            code: Code::S156,
            at: String::from("2:3"),
            text: String::from("let"),
            message: String::from("Laros has no `let`"),
            fix: String::from("Write a type, like mut …? a = null."),
        };
        assert_eq!(file.errors, [of_the_let]);
    }
}
