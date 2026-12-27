//! `pub struct AttrArgs { attr: Name, args: Option<Vec<CallArg>> }`: "each attribute written, in
//! order; `None`: no parentheses" (Compiler → 10. The front end → Bodies). What an attribute
//! does is often said by its name alone, `@keepAtSignOut`, so a body keeps it wherever it's
//! written, and `@reads()`, which names no data, isn't `@reads`.

use laros_base::{Idx, Name};
use laros_hir::{
    AttrArgs, Body, BodyOwner, CallArg, EnvAttrArgs, MemberAttrArgs, SignatureEntries,
    UnionAttrArgs, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::fp;
use crate::same_lines::assert_same_lines;

/// The signature body and the block body of `src`'s first declaration, which has no error.
fn bodies(path: &str, src: &str) -> (Body, Body) {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), [], "{src}");
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let decl = map
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let owner = BodyOwner::cast(decl).expect("a declaration");
    (lower_signature_alone(&owner).0, lower_body_alone(&owner).0)
}

/// In a body: each attribute of a local and of a nested function, in written order. `@reads()`
/// has an empty list of arguments, and `@reads` none.
#[test]
fn a_block_body_keeps_every_attribute_of_its_locals_and_functions() {
    let (_, block) = bodies(
        "lib/prefs.store.lr",
        concat!(
            "store Prefs {\n",
            "  @keepAtSignOut local mut string? theme = null\n",
            "  local mut string? plan = null\n",
            "  @reads() @trace function number one() { return 1 }\n",
            "  @reads function void two() { }\n",
            "  function void three() { }\n",
            "}\n",
        ),
    );
    assert_same_lines!(
        block.dump(),
        concat!(
            "root: b3\n",
            "locals:\n",
            "  l0: Local { name: Name(\"theme\"), origin: Value(LocalMut) }\n",
            "  l1: Local { name: Name(\"plan\"), origin: Value(LocalMut) }\n",
            "  l2: Local { name: Name(\"one\"), origin: Function }\n",
            "  l3: Local { name: Name(\"two\"), origin: Function }\n",
            "  l4: Local { name: Name(\"three\"), origin: Function }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(2)], role: Value }\n",
            "  b1: Block { stmts: [], role: Unused }\n",
            "  b2: Block { stmts: [], role: Unused }\n",
            "  b3: Block { stmts: [Idx(0), Idx(1), Idx(3), Idx(4), Idx(5)], role: Unused }\n",
            "stmts:\n",
            "  s0: Value { attr_args: [AttrArgs { attr: Name(\"keepAtSignOut\"), args: None }], kind: LocalMut, ty: Idx(1), local: Idx(0), init: Some(Idx(0)) }\n",
            "  s1: Value { attr_args: [], kind: LocalMut, ty: Idx(3), local: Idx(1), init: Some(Idx(1)) }\n",
            "  s2: Return(Some(Idx(2)))\n",
            "  s3: Function(Idx(0))\n",
            "  s4: Function(Idx(1))\n",
            "  s5: Function(Idx(2))\n",
            "exprs:\n",
            "  e0: Null\n",
            "  e1: Null\n",
            "  e2: Lit(Number(1))\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t1: Nullable(Idx(0))\n",
            "  t2: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t3: Nullable(Idx(2))\n",
            "  t4: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
            "  t5: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
            "  t6: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
            "inner:\n",
            "  in0: InnerBody { name: Some(Name(\"one\")), local: Some(Idx(2)), origin: NestedFunction { is_void: false }, type_params: [], params: [], return_type: Some(Idx(4)), clauses: [], attr_args: [AttrArgs { attr: Name(\"reads\"), args: Some([]) }, AttrArgs { attr: Name(\"trace\"), args: None }], param_defaults: [], block: Idx(0) }\n",
            "  in1: InnerBody { name: Some(Name(\"two\")), local: Some(Idx(3)), origin: NestedFunction { is_void: true }, type_params: [], params: [], return_type: Some(Idx(5)), clauses: [], attr_args: [AttrArgs { attr: Name(\"reads\"), args: None }], param_defaults: [], block: Idx(1) }\n",
            "  in2: InnerBody { name: Some(Name(\"three\")), local: Some(Idx(4)), origin: NestedFunction { is_void: true }, type_params: [], params: [], return_type: Some(Idx(6)), clauses: [], attr_args: [], param_defaults: [], block: Idx(2) }\n",
        )
    );
}

fn attr(name: &str, args: Option<Vec<CallArg>>) -> AttrArgs {
    AttrArgs {
        attr: Name::new(name),
        args,
    }
}

/// The `n`th expression of the body, as an argument with no name.
fn argument(n: u32) -> CallArg {
    CallArg {
        name: None,
        value: Idx::from_raw(n),
    }
}

/// In a signature: a function's own, a tag's and its parameters', a record's fields', a union's
/// members' and a case's fields', and a config's `env` entries'.
#[test]
fn a_signature_body_keeps_every_attribute_beside_what_its_on() {
    let entries = |path: &str, src: &str| bodies(path, src).0.signature_entries;
    assert_eq!(
        entries(
            "lib/a.server.lr",
            "@trace @reads() @maxBody(1) export function number all() { return 1 }\n",
        ),
        SignatureEntries {
            attr_args: vec![
                attr("trace", None),
                attr("reads", Some(vec![])),
                attr("maxBody", Some(vec![argument(0)])),
            ],
            ..SignatureEntries::default()
        }
    );
    let member = |n: u32, name: &str, args| MemberAttrArgs {
        member: Idx::from_raw(n),
        attr: Name::new(name),
        args,
    };
    assert_eq!(
        entries(
            "db/todos.lr",
            "tag Todos(string list, @owner string owner)\n",
        ),
        SignatureEntries {
            param_attr_args: vec![member(1, "owner", None)],
            ..SignatureEntries::default()
        }
    );
    assert_eq!(
        entries(
            "lib/a.lr",
            "record Input { string name; @email @length() string email; @uuid string id }\n",
        ),
        SignatureEntries {
            field_attr_args: vec![
                member(1, "email", None),
                member(1, "length", Some(vec![])),
                member(2, "uuid", None),
            ],
            ..SignatureEntries::default()
        }
    );
    let of_union = |member: usize, field: Option<usize>, name: &str, args| UnionAttrArgs {
        member,
        field,
        attr: Name::new(name),
        args,
    };
    assert_eq!(
        entries(
            "lib/a.lr",
            "union E = Closed | @status(404) @trace Gone | Bad(string why, @email string who)\n",
        ),
        SignatureEntries {
            union_attr_args: vec![
                of_union(1, None, "status", Some(vec![argument(0)])),
                of_union(1, None, "trace", None),
                of_union(2, Some(1), "email", None),
            ],
            ..SignatureEntries::default()
        }
    );
    assert_eq!(
        entries(
            "app.config.lr",
            "config {\n  env { string a; @masked string b }\n  env { @masked() string c }\n}\n",
        ),
        SignatureEntries {
            env_attr_args: vec![
                EnvAttrArgs {
                    entry: 1,
                    attr: Name::new("masked"),
                    args: None,
                },
                EnvAttrArgs {
                    entry: 2,
                    attr: Name::new("masked"),
                    args: Some(vec![]),
                },
            ],
            ..SignatureEntries::default()
        }
    );
}
