//! A `config`'s two bodies (Compiler → 10. The front end → Bodies, "What becomes a body", the
//! row `config`): the block body holds "every setting's value and every `env` default", and the
//! signature body "none of its code: only its `env` entries' types", each beside its entry of
//! the item tree. Which setting holds which value is in `config_settings`.

use std::ops::Range;

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{Body, BodyOwner, EnvEntry, ItemTree, TypeRef, TypeRefId, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::same_lines::assert_same_lines;
use crate::{fp, shown_errors, syntax_range, unmarked};

/// What `src`, whose first declaration is a `config`, lowers to: its item tree, the config's
/// signature body and block body, and the syntax errors that people see, by code and place.
fn lower_config(src: &str) -> (ItemTree, Body, Body, Vec<(Code, Range<usize>)>) {
    let path = fp("app.config.lr");
    let parsed = parse_file(&path, src);
    let errors = shown_errors(&parsed)
        .iter()
        .map(|e| (e.code(), syntax_range(e).into()))
        .collect();
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let decl = map
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let owner = BodyOwner::cast(decl).expect("a declaration");
    let (signature, _) = lower_signature_alone(&owner);
    let (block, _) = lower_body_alone(&owner);
    (tree, signature, block, errors)
}

/// The type `ty` of `body` as it's written, for the types these tests write.
fn written(body: &Body, ty: TypeRefId) -> String {
    match &body.types[ty] {
        TypeRef::Named { path, .. } => path.segments[0].to_string(),
        TypeRef::Nullable(inner) => format!("{}?", written(body, *inner)),
        ty @ (TypeRef::Function { .. } | TypeRef::Missing) => {
            format!("{ty:?}")
        }
    }
}

/// Both bodies whole, of a config with an `env` block inside a setting and one of its own: each
/// type once, a type's parts before it, and `env` naming each entry's outermost type in written
/// order, with the entries' attributes; each value once, in its setting, and each default in
/// its entry.
#[test]
fn a_configs_signature_body_holds_its_env_types_and_its_block_body_its_values() {
    let src = concat!(
        "config {\n",
        "  retries: 3\n",
        "  db {\n",
        "    env {\n",
        "      string url\n",
        "      Region? region = null\n",
        "    }\n",
        "    pool: 10\n",
        "  }\n",
        "  env {\n",
        "    public boolean beta = true\n",
        "    @masked List<string> tokens\n",
        "  }\n",
        "}\n",
    );
    let (_, signature, block, errors) = lower_config(src);
    assert_eq!(errors, []);
    assert_same_lines!(
        signature.dump(),
        concat!(
            "root: b0\n",
            "env: t0, t2, t3, t5\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"Region\")] }, args: [] }\n",
            "  t2: Nullable(Idx(1))\n",
            "  t3: Named { path: Path { segments: [Name(\"boolean\")] }, args: [] }\n",
            "  t4: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t5: Named { path: Path { segments: [Name(\"List\")] }, args: [Idx(4)] }\n",
            "signature_entries:\n",
            "  env_attr_args: EnvAttrArgs { entry: 3, attr: Name(\"masked\"), args: None }\n",
        )
    );
    assert_same_lines!(
        block.dump(),
        concat!(
            "root: b0\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0), Idx(3), Idx(4)], role: Unused }\n",
            "stmts:\n",
            "  s0: Setting { key: Name(Name(\"retries\")), value: Some(Idx(0)), nested: [] }\n",
            "  s1: EnvDefault { name: Name(\"region\"), value: Idx(1) }\n",
            "  s2: Setting { key: Name(Name(\"pool\")), value: Some(Idx(2)), nested: [] }\n",
            "  s3: Setting { key: Name(Name(\"db\")), value: None, nested: [Idx(1), Idx(2)] }\n",
            "  s4: EnvDefault { name: Name(\"beta\"), value: Idx(3) }\n",
            "exprs:\n",
            "  e0: Lit(Number(3))\n",
            "  e1: Null\n",
            "  e2: Lit(Number(10))\n",
            "  e3: Lit(Bool(true))\n",
        )
    );
}

/// An entry whose type is missing keeps its place in the signature body's types, so each type
/// after it is still its own entry's.
#[test]
fn an_env_entry_missing_its_type_keeps_the_types_after_it_at_their_entries() {
    let (src, places) = unmarked(concat!(
        "config {\n",
        "  env {\n",
        "    string url\n",
        "    @masked«» = \"x\"\n",
        "    Region region\n",
        "    number? port\n",
        "  }\n",
        "}\n",
    ));
    let (tree, signature, _, errors) = lower_config(&src);
    assert_eq!(errors, [(Code::S065, places[0].clone())]);
    assert_same_lines!(
        signature.dump(),
        concat!(
            "root: b0\n",
            "env: t0, t1, t2, t4\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"string\")] }, args: [] }\n",
            "  t1: Missing\n",
            "  t2: Named { path: Path { segments: [Name(\"Region\")] }, args: [] }\n",
            "  t3: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
            "  t4: Nullable(Idx(3))\n",
            "signature_entries:\n",
            "  env_attr_args: EnvAttrArgs { entry: 1, attr: Name(\"masked\"), args: None }\n",
        )
    );

    let entries: Vec<EnvEntry> = tree.items[0]
        .signature
        .env_entries()
        .into_iter()
        .cloned()
        .collect();
    let beside: Vec<(Name, bool, String)> = entries
        .iter()
        .zip(&signature.signature_types.env)
        .map(|(entry, ty)| {
            (
                entry.name.clone(),
                entry.has_default,
                written(&signature, *ty),
            )
        })
        .collect();
    assert_eq!(entries.len(), signature.signature_types.env.len());
    assert_eq!(
        beside,
        [
            (Name::new("url"), false, String::from("string")),
            (Name::new(""), true, String::from("Missing")),
            (Name::new("region"), false, String::from("Region")),
            (Name::new("port"), false, String::from("number?")),
        ]
    );
}
