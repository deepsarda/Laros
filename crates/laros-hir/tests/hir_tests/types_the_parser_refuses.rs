//! `int[]`, `"x" | "y"` and `{ id: string }` are how TypeScript writes a type, and each is the
//! parser's one error (Language specification → Declarations → Scope, and Types → Writing types).
//! "One mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on
//! errors). So such a type is an unknown one in its own place, and the types after it stay in
//! theirs: `Map<int[], number>` has two type arguments, and its values are numbers.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::same_lines::assert_same_lines;
use crate::{fp, shown_codes};

/// The types a body holds for one that's written, each after the ones inside it. `#n` is the place
/// of the `n`th of these.
type Types = &'static [(&'static str, &'static str)];

/// How a dump writes `types`, whose first one is `first`.
fn listed(types: Types, first: usize) -> String {
    let mut lines = String::new();
    for (n, (name, parts)) in types.iter().enumerate() {
        let mut parts = (*parts).to_owned();
        for m in 0..n {
            parts = parts.replace(&format!("#{m}"), &format!("Idx({})", first + m));
        }
        let ty = match *name {
            "Missing" => "Missing".to_owned(),
            "?" => format!("Nullable({parts})"),
            "=>" => format!("Function {{ {parts} }}"),
            name => format!(
                "Named {{ path: Path {{ segments: [Name(\"{name}\")] }}, args: [{parts}] }}"
            ),
        };
        lines.push_str(&format!("  t{}: {ty}\n", first + n));
    }
    lines
}

/// The dumps of the signature body and the block body of the function `src`, whose syntax errors
/// are `codes`.
#[track_caller]
fn dumps(src: &str, codes: &[Code]) -> [String; 2] {
    println!("{src}");
    let parsed = parse_file(&fp("lib/a.lr"), src);
    assert_eq!(parsed.syntax().text(), src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes);
    let (tree, map) = lower_item_tree(&fp("lib/a.lr"), &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    [lower_signature_alone(&owner).0, lower_body_alone(&owner).0].map(|body| body.dump())
}

/// Asserts the whole signature body of a function with a parameter of the type `written`, which has
/// the errors `codes`.
#[track_caller]
fn assert_types_of_a_parameter(written: &str, codes: &[Code], types: Types) {
    let [found, _] = dumps(&format!("function void f({written} a) {{ }}\n"), codes);
    let signature = format!(
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (a): t{last}\n",
            "returns: t0\n",
            "locals:\n",
            "  l0: Local {{ name: Name(\"a\"), origin: Param }}\n",
            "blocks:\n",
            "  b0: Block {{ stmts: [], role: Unused }}\n",
            "types:\n",
            "  t0: Named {{ path: Path {{ segments: [Name(\"void\")] }}, args: [] }}\n",
            "{types}",
        ),
        last = types.len(),
        types = listed(types, 1),
    );
    assert_same_lines!(found, signature);
}

/// Asserts the whole block body of a function with a local of the type `written`, which has the
/// errors `codes`.
#[track_caller]
fn assert_types_of_a_local(written: &str, codes: &[Code], types: Types) {
    let [_, found] = dumps(&format!("function void f() {{ {written} b = c }}\n"), codes);
    let block = format!(
        concat!(
            "root: b0\n",
            "locals:\n",
            "  l0: Local {{ name: Name(\"b\"), origin: Value(Const) }}\n",
            "blocks:\n",
            "  b0: Block {{ stmts: [Idx(0)], role: Unused }}\n",
            "stmts:\n",
            "  s0: Value {{ attr_args: [], kind: Const, ty: Idx({last}), local: Idx(0), init: Some(Idx(0)) }}\n",
            "exprs:\n",
            "  e0: Path(Path {{ segments: [Name(\"c\")] }})\n",
            "types:\n",
            "{types}",
        ),
        last = types.len() - 1,
        types = listed(types, 0),
    );
    assert_same_lines!(found, block);
}

#[track_caller]
fn assert_types(written: &str, codes: &[Code], types: Types) {
    assert_types_of_a_parameter(written, codes, types);
    assert_types_of_a_local(written, codes, types);
}

const MISSING: (&str, &str) = ("Missing", "");

#[test]
fn a_refused_type_argument_keeps_its_place() {
    for (written, codes, types) in [
        ("int[]", &[Code::S152][..], &[MISSING][..]),
        (
            "Map<int[], number>",
            &[Code::S152],
            &[MISSING, ("number", ""), ("Map", "#0, #1")],
        ),
        (
            "Map<number, int[]>",
            &[Code::S152],
            &[("number", ""), MISSING, ("Map", "#0, #1")],
        ),
        (
            "Map<string[],\n{ id: string }>",
            &[Code::S152, Code::S172],
            &[MISSING, MISSING, ("Map", "#0, #1")],
        ),
        (
            "Map<\"x\" | \"y\", number>",
            &[Code::S152],
            &[MISSING, ("number", ""), ("Map", "#0, #1")],
        ),
        (
            "List<List<int[]>?>",
            &[Code::S152],
            &[MISSING, ("List", "#0"), ("?", "#1"), ("List", "#2")],
        ),
    ] {
        assert_types(written, codes, types);
    }
}

#[test]
fn a_refused_type_of_a_function_types_parameter_keeps_its_place() {
    for (written, codes, types) in [
        (
            "(string | boolean, number) => string",
            &[Code::S152][..],
            &[
                MISSING,
                ("number", ""),
                ("string", ""),
                ("=>", "params: [#0, #1], ret: #2"),
            ][..],
        ),
        (
            "(number, int[], boolean) => string",
            &[Code::S152],
            &[
                ("number", ""),
                MISSING,
                ("boolean", ""),
                ("string", ""),
                ("=>", "params: [#0, #1, #2], ret: #3"),
            ],
        ),
    ] {
        assert_types(written, codes, types);
    }
}

/// A comma too many is a slip of its own, and nobody left a type out there.
#[test]
fn a_comma_too_many_adds_no_type_argument() {
    for (written, codes, types) in [
        (
            "List<string,,>",
            &[Code::S020][..],
            &[("string", ""), ("List", "#0")][..],
        ),
        (
            "Map<string,, number>",
            &[Code::S020],
            &[("string", ""), ("number", ""), ("Map", "#0, #1")],
        ),
        (
            "Map<int[],\n, number>",
            &[Code::S152, Code::S020],
            &[MISSING, ("number", ""), ("Map", "#0, #1")],
        ),
    ] {
        assert_types(written, codes, types);
    }
    assert_types_of_a_parameter(
        "(string,, number) => string",
        &[Code::S020],
        &[
            ("string", ""),
            ("number", ""),
            ("string", ""),
            ("=>", "params: [#0, #1], ret: #2"),
        ],
    );
}
