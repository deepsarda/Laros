//! Which parameters an error took from a list, by their places in it: `f({ id }: Props, number n)`
//! declares two parameters, the first of a type nobody knows, so `f(p, 1)` isn't one argument too
//! many. A body keeps the places for each list it holds, since the parameters that are left don't
//! show where the lost ones stood ("One mistake gives one message": Compiler → 12. Diagnostics →
//! What stops a flood of follow-on errors).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, InnerBodyId, LocalId, ParamsOf, lower_body, lower_item_tree,
    lower_signature_body,
};
use laros_syntax::parse_file;

use crate::fp;

/// The block body and the signature body of the last declaration of `src`, or of the first
/// function in it where `inside` is set. The file has the errors `codes`.
#[track_caller]
fn bodies(path: &str, src: &str, inside: bool, codes: &[Code]) -> (Body, Body) {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    let found: Vec<Code> = parsed.errors().iter().map(|error| error.code).collect();
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let item = tree.items.last().expect("a declaration");
    let item = if inside { &item.inner[0] } else { item };
    let decl = map.item_ptr(&item.key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    (lower_body(&owner).0, lower_signature_body(&owner).0)
}

/// A list of parameters as it's written.
struct List {
    written: &'static str,
    codes: &'static [Code],
    lost: &'static [usize],
    left: &'static [&'static str],
}

const fn list(
    written: &'static str,
    codes: &'static [Code],
    lost: &'static [usize],
    left: &'static [&'static str],
) -> List {
    List {
        written,
        codes,
        lost,
        left,
    }
}

const LISTS: &[List] = &[
    // Lost at the first place, one in the middle, and the last.
    list("{ x }, number n", &[Code::S108], &[0], &["n"]),
    list(
        "number a, { x }, number b",
        &[Code::S108],
        &[1],
        &["a", "b"],
    ),
    list("number a, [y]", &[Code::S108], &[1], &["a"]),
    list("number a, { x }: Props,", &[Code::S108], &[1], &["a"]),
    list("{ x }", &[Code::S108], &[0], &[]),
    list(
        "[y], number a, { x = 1 }",
        &[Code::S108, Code::S108],
        &[0, 2],
        &["a"],
    ),
    // A `,` too many is an error with no parameter behind it.
    list("number a, , number b", &[Code::S020], &[], &["a", "b"]),
    list(", number b", &[Code::S020], &[], &["b"]),
    list("number a,,", &[Code::S020], &[], &["a"]),
    list("{ x }, , number b", &[Code::S108, Code::S020], &[0], &["b"]),
    list("number a, number b,", &[], &[], &["a", "b"]),
    list("", &[], &[], &[]),
];

/// JavaScript's rest parameter, which is one error in every list.
const REST: &[List] = &[
    list("...rest", &[Code::S068], &[0], &[]),
    list("number a, ...rest", &[Code::S068], &[1], &["a"]),
];

/// What's left over after a parameter is no other one. With words like these in it, `( … )` before a
/// `=>` isn't read as a lambda's list.
const LEFT_OVER: &[List] = &[
    list("number a b, number c", &[Code::S020], &[], &["a", "c"]),
    list("number a, number b c", &[Code::S020], &[], &["a", "b"]),
];

/// What each list of a body lost, as [`Body::lost_params`] holds it: nothing for one that lost none.
fn lost(of: &[ParamsOf], places: &[usize]) -> BTreeMap<ParamsOf, Vec<usize>> {
    let lists = of.iter().filter(|_| !places.is_empty());
    lists.map(|of| (*of, places.to_vec())).collect()
}

fn names(body: &Body, locals: impl IntoIterator<Item = LocalId>) -> Vec<String> {
    let names = locals.into_iter().map(|local| &body.locals[local].name);
    names.map(Name::to_string).collect()
}

fn inner(n: u32) -> InnerBodyId {
    InnerBodyId::from_raw(n)
}

/// Both bodies of a declaration hold its parameters, so both say which it lost.
#[test]
fn both_bodies_of_a_declaration_keep_the_places_of_its_lost_parameters() {
    for (path, head, tail, inside) in [
        ("lib/a.lr", "function void f(", ") { }\n", false),
        (
            "lib/a.lr",
            "record R { }\nimpl R { function void f(",
            ") { } }\n",
            true,
        ),
        ("lib/a.lr", "interface I { function void f(", ") }\n", true),
        (
            "lib/c.component.lr",
            "component C(",
            ") { <p>a</p> }\n",
            false,
        ),
        ("routes/page.lr", "page P(", ") { <p>a</p> }\n", false),
        ("routes/layout.lr", "layout L(", ") { <p>a</p> }\n", false),
        ("db/a.lr", "tag T(", ")\n", false),
    ] {
        for list in LISTS.iter().chain(REST).chain(LEFT_OVER) {
            // `tag T()` is an error of its own.
            if list.written.is_empty() && head.starts_with("tag") {
                continue;
            }
            let src = [head, list.written, tail].concat();
            let (block, signature) = bodies(path, &src, inside, list.codes);
            for body in [block, signature] {
                let expected = lost(&[ParamsOf::Declaration], list.lost);
                assert_eq!(body.lost_params, expected, "{src}");
                assert_eq!(names(&body, body.params.clone()), list.left, "{src}");
            }
        }
    }
}

/// A case's fields are written in the signature alone. Each case has its own list, and the one
/// between them has none.
#[test]
fn a_unions_signature_keeps_the_places_of_each_cases_lost_fields() {
    for list in LISTS.iter().chain(REST).chain(LEFT_OVER) {
        // `Circle()` is an error of its own.
        if list.written.is_empty() {
            continue;
        }
        let written = list.written;
        let src = format!("union Shape = Circle({written}) | Square | Oval({written})\n");
        let codes = [list.codes, list.codes].concat();
        let (block, signature) = bodies("lib/a.lr", &src, false, &codes);
        assert_eq!(block.lost_params, BTreeMap::new(), "{src}");
        let expected = lost(&[ParamsOf::Member(0), ParamsOf::Member(2)], list.lost);
        assert_eq!(signature.lost_params, expected, "{src}");
        let members = signature.signature_types.members.iter();
        let left: Vec<Vec<String>> = members
            .map(|member| member.fields.iter().map(|f| f.0.to_string()).collect())
            .collect();
        let of_a_case: Vec<String> = list.left.iter().copied().map(String::from).collect();
        assert_eq!(left, [of_a_case.clone(), vec![], of_a_case], "{src}");
    }
}

/// A function in a body and a lambda each have a list of their own, whatever the one around them
/// lost. A lambda in a parameter's default is in the signature body.
#[test]
fn a_body_keeps_the_places_that_each_function_and_lambda_in_it_lost() {
    for list in LISTS {
        let written = list.written;
        let src = format!(
            "function void f([z], () => void g = ({written}) => 1) {{\n\
             \x20 function void h({written}) {{ }}\n\
             \x20 keep(({written}) => 1, (number other) => 2)\n\
             }}\n"
        );
        let codes = [&[Code::S108], list.codes, list.codes, list.codes].concat();
        let (block, signature) = bodies("lib/a.lr", &src, false, &codes);
        let own = lost(&[ParamsOf::Declaration], &[0]);

        let mut in_block = lost(
            &[ParamsOf::Inner(inner(0)), ParamsOf::Inner(inner(1))],
            list.lost,
        );
        in_block.extend(own.clone());
        assert_eq!(block.lost_params, in_block, "{src}");
        let left: Vec<Vec<String>> = block
            .inner
            .iter()
            .map(|(_, inner)| names(&block, inner.params.iter().map(|&(local, _)| local)))
            .collect();
        let of_a_list: Vec<String> = list.left.iter().copied().map(String::from).collect();
        let other = vec![String::from("other")];
        assert_eq!(left, [of_a_list.clone(), of_a_list.clone(), other], "{src}");

        let mut in_signature = lost(&[ParamsOf::Inner(inner(0))], list.lost);
        in_signature.extend(own);
        assert_eq!(signature.lost_params, in_signature, "{src}");
        let lambda = &signature.inner[inner(0)];
        let left = names(&signature, lambda.params.iter().map(|&(local, _)| local));
        assert_eq!(left, of_a_list, "{src}");
    }
}

/// A rest parameter is as lost in a list inside a body as in a declaration's.
#[test]
fn a_function_and_a_lambda_in_a_body_keep_the_place_of_a_rest_parameter() {
    for list in REST {
        let written = list.written;
        let src = format!(
            "function void f() {{ function void g({written}) {{ }}; keep(({written}) => 1) }}\n"
        );
        let codes = [list.codes, list.codes].concat();
        let (block, signature) = bodies("lib/a.lr", &src, false, &codes);
        let of = [ParamsOf::Inner(inner(0)), ParamsOf::Inner(inner(1))];
        assert_eq!(block.lost_params, lost(&of, list.lost), "{src}");
        assert_eq!(signature.lost_params, BTreeMap::new(), "{src}");
        for (_, inner) in block.inner.iter() {
            let left = names(&block, inner.params.iter().map(|&(local, _)| local));
            assert_eq!(left, list.left, "{src}");
        }
    }
}

#[test]
fn the_lambda_of_an_event_keeps_the_places_it_lost() {
    let src = "component C() { <button on:click=@{({ x }, number n) => n}>a</button> }\n";
    let (block, _) = bodies("lib/c.component.lr", src, false, &[Code::S108]);
    let expected = lost(&[ParamsOf::Inner(inner(0))], &[0]);
    assert_eq!(block.lost_params, expected);
}

/// The dump that the snapshots of bodies are made of shows them, with the parameters that are left
/// at places of their own.
#[test]
fn a_bodys_dump_shows_the_places_of_the_lost_parameters_of_each_list() {
    let src = "function void f(number a, { x }, number b, [y]) { keep(([z], { v }) => z) }\n";
    let codes = [Code::S108; 4];
    let (block, signature) = bodies("lib/a.lr", src, false, &codes);
    let expected = r#"root: b1
refused_names: x, y
refused_params: in0 (z, v)
lost_params: 1, 3
lost_params: in0 (0, 1)
params:
  l0 (a)
  l1 (b)
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("b"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Lambda }
  b1: Block { stmts: [Idx(1)], role: Unused }
stmts:
  s0: Expr(Idx(1))
  s1: Expr(Idx(3))
exprs:
  e0: Path(Path { segments: [Name("keep")] })
  e1: Path(Path { segments: [Name("z")] })
  e2: Lambda(Idx(0))
  e3: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(2) }] }
inner:
  in0: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }
"#;
    assert_eq!(block.dump(), expected);
    let expected = r#"root: b0
refused_names: x, y
lost_params: 1, 3
params:
  l0 (a): t1
  l1 (b): t2
returns: t0
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("b"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Named { path: Path { segments: [Name("number")] }, args: [] }
"#;
    assert_eq!(signature.dump(), expected);

    let src = "union Shape = Square | Circle({ x }, number r)\n";
    let (_, signature) = bodies("lib/a.lr", src, false, &[Code::S108]);
    let expected = r#"root: b0
lost_params: member 1 (0)
member ()
member (r: t0)
blocks:
  b0: Block { stmts: [], role: Unused }
types:
  t0: Named { path: Path { segments: [Name("number")] }, args: [] }
"#;
    assert_eq!(signature.dump(), expected);
}

/// A parameter written as a function, `void each({ x }, number n)`, is one parameter with a
/// function type, and there a lost one is a type like the others: a missing one, at its place.
#[test]
fn a_parameter_written_as_a_function_has_a_missing_type_where_it_lost_one() {
    let src = concat!(
        "function void f(void each({ x }, number n), void last(number m, void deep([y]))) ",
        "{ }\n",
    );
    let (block, signature) = bodies("lib/a.lr", src, false, &[Code::S108; 2]);
    assert_eq!(block.lost_params, BTreeMap::new());
    let expected = r#"root: b0
params:
  l0 (each): t4
  l1 (last): t10
returns: t0
locals:
  l0: Local { name: Name("each"), origin: Param }
  l1: Local { name: Name("last"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Named { path: Path { segments: [Name("void")] }, args: [] }
  t2: Missing
  t3: Named { path: Path { segments: [Name("number")] }, args: [] }
  t4: Function { params: [Idx(2), Idx(3)], ret: Idx(1) }
  t5: Named { path: Path { segments: [Name("void")] }, args: [] }
  t6: Named { path: Path { segments: [Name("number")] }, args: [] }
  t7: Named { path: Path { segments: [Name("void")] }, args: [] }
  t8: Missing
  t9: Function { params: [Idx(8)], ret: Idx(7) }
  t10: Function { params: [Idx(6), Idx(9)], ret: Idx(5) }
"#;
    assert_eq!(signature.dump(), expected);
}
