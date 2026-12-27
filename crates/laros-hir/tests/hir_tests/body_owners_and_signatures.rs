//! What owns a body, and what a signature body holds (Compiler → 10. The front end → Bodies).

use laros_base::{Idx, Name};
use laros_hir::{
    AttrArgs, Block, BlockRole, Body, BodyOwner, CallArg, Expr, Literal, Local, LocalOrigin,
    MemberAttrArgs, NumberBits, Path, SignatureEntries, SignatureTypes, TypeRef, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::fp;
use crate::same_lines::assert_same_lines;

/// The owners of `src`'s top-level declarations, in order.
fn owners(path: &str, src: &str) -> Vec<BodyOwner> {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[], "{src}");
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    tree.items
        .iter()
        .map(|item| {
            let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
            BodyOwner::cast(decl).expect("a declaration")
        })
        .collect()
}

fn owner_kind(owner: &BodyOwner) -> &'static str {
    match owner {
        BodyOwner::Function(_) => "Function",
        BodyOwner::Component(_) => "Component",
        BodyOwner::Page(_) => "Page",
        BodyOwner::Layout(_) => "Layout",
        BodyOwner::Store(_) => "Store",
        BodyOwner::Test(_) => "Test",
        BodyOwner::Constant(_) => "Constant",
        BodyOwner::Config(_) => "Config",
        BodyOwner::Setup(_) => "Setup",
        BodyOwner::Declaration(_) => "Declaration",
    }
}

/// The whole body of a setup statement: a call, whose value nothing uses, and a value set.
#[test]
fn a_setup_statements_body_is_its_one_statement() {
    let src = "Chart.register(Tooltip)\nChart.defaults.color = \"red\"\n";
    let bodies: Vec<String> = owners("components/c.component.lr", src)
        .iter()
        .map(|owner| lower_body_alone(owner).0.dump())
        .collect();
    let call = concat!(
        "root: b0\n",
        "blocks:\n",
        "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
        "stmts:\n",
        "  s0: Expr(Idx(3))\n",
        "exprs:\n",
        "  e0: Path(Path { segments: [Name(\"Chart\")] })\n",
        "  e1: Field { base: Idx(0), name: Name(\"register\"), optional: false }\n",
        "  e2: Path(Path { segments: [Name(\"Tooltip\")] })\n",
        "  e3: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(2) }] }\n",
    );
    let value_set = concat!(
        "root: b0\n",
        "blocks:\n",
        "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
        "stmts:\n",
        "  s0: Assign { target: Idx(2), op: Assign, value: Idx(3) }\n",
        "exprs:\n",
        "  e0: Path(Path { segments: [Name(\"Chart\")] })\n",
        "  e1: Field { base: Idx(0), name: Name(\"defaults\"), optional: false }\n",
        "  e2: Field { base: Idx(1), name: Name(\"color\"), optional: false }\n",
        "  e3: Lit(String(\"red\"))\n",
    );
    assert_eq!(bodies.len(), 2);
    assert_same_lines!(bodies[0], call);
    assert_same_lines!(bodies[1], value_set);
}

/// Each kind of top-level declaration owns a body of its own kind; a declaration with no code
/// of its own (a record, a union, a tag, …) owns one that holds only its signature.
#[test]
fn every_kind_of_top_level_declaration_owns_its_kind_of_body() {
    let cases: &[(&str, &str, &[&str])] = &[
        ("lib/a.lr", "function void f() {}\n", &["Function"]),
        (
            "components/c.component.lr",
            "Chart.register(Tooltip)\ncomponent C() { <p>a</p> }\n",
            &["Setup", "Component"],
        ),
        ("routes/page.lr", "page P() { <p>a</p> }\n", &["Page"]),
        (
            "routes/layout.lr",
            "layout L(Markup children) { <main>@{children}</main> }\n",
            &["Layout"],
        ),
        (
            "stores/s.store.lr",
            "store S { mut number n = 0 }\n",
            &["Store"],
        ),
        ("lib/a.lr", "test \"t\" { assert true }\n", &["Test"]),
        ("lib/a.lr", "number limit = 5\n", &["Constant"]),
        (
            "app.config.lr",
            "config { env { string key } }\n",
            &["Config"],
        ),
        (
            "lib/a.lr",
            concat!(
                "record R { string id }\n",
                "union U = A | B\n",
                "newtype Id(string)\n",
                "interface Shape { function number area() }\n",
                "impl Shape for R { function number area() { return 1 } }\n",
                "cookie string currency\n",
                "metric Counter<string> visits\n",
            ),
            &["Declaration"; 7],
        ),
        (
            "content/blog.content.lr",
            "collection BlogPost from \"content/blog/*.md\" { string title }\n",
            &["Declaration"],
        ),
        (
            "lib/a.server.lr",
            "tag Carts(string owner)\n",
            &["Declaration"],
        ),
        (
            "tokens.lr",
            "tokens { color { primary: \"#000\" } }\n",
            &["Declaration"],
        ),
    ];
    for &(path, src, expected) in cases {
        let kinds: Vec<_> = owners(path, src).iter().map(owner_kind).collect();
        assert_eq!(kinds, expected, "{src}");
    }
    // A node that's no declaration owns nothing: the file itself, or an import.
    let parsed = parse_file(&fp("lib/a.lr"), "import { a } from \"./b\"\n");
    let root = parsed.syntax();
    assert!(BodyOwner::cast(root.clone()).is_none());
    let import = root.first_child().expect("the import");
    assert!(BodyOwner::cast(import).is_none());
}

pub(crate) fn lit_number(n: f64) -> Expr {
    Expr::Lit(Literal::Number(NumberBits::from_f64(n)))
}

fn named(name: &str) -> TypeRef {
    TypeRef::Named {
        path: Path::single(Name::new(name)),
        args: vec![],
    }
}

pub(crate) fn signature_body(path: &str, src: &str) -> Body {
    let [owner] = &owners(path, src)[..] else {
        panic!("one declaration in {src}");
    };
    let (body, _) = lower_signature_alone(owner);
    assert_eq!(body.diagnostics, vec![]);
    body
}

/// The block a signature body roots: empty, with no value, since its code is its entries.
fn the_empty_root(body: &Body) {
    assert_eq!(
        body.blocks
            .iter()
            .map(|(_, b)| b.clone())
            .collect::<Vec<_>>(),
        [Block {
            stmts: vec![],
            role: BlockRole::Unused,
        }]
    );
    assert_eq!(body.root, Idx::from_raw(0));
    assert_eq!(body.stmts.len(), 0);
}

/// A record's and a collection's fields are its signature body's locals (`LocalOrigin::Field`)
/// and its parameters, in written order, with each check's arguments and each default.
#[test]
fn a_records_and_a_collections_fields_are_field_locals_of_their_signature_body() {
    let record = signature_body(
        "lib/a.lr",
        "record Order { @length(min: 1) string id = \"a\"; number qty = 1; string note }\n",
    );
    let field = |name: &str| Local {
        name: Name::new(name),
        origin: LocalOrigin::Field,
    };
    assert_eq!(
        record
            .locals
            .iter()
            .map(|(_, l)| l.clone())
            .collect::<Vec<_>>(),
        [field("id"), field("qty"), field("note")]
    );
    // A record has fields and no parameters: its members, and its types, are the fields' alone.
    assert_eq!(record.params, []);
    assert_eq!(
        record.fields,
        [Idx::from_raw(0), Idx::from_raw(1), Idx::from_raw(2)]
    );
    assert_eq!(
        record.signature_types,
        SignatureTypes {
            fields: vec![Idx::from_raw(0), Idx::from_raw(1), Idx::from_raw(2)],
            ..SignatureTypes::default()
        }
    );
    assert_eq!(
        record
            .types
            .iter()
            .map(|(_, t)| t.clone())
            .collect::<Vec<_>>(),
        [named("string"), named("number"), named("string")]
    );
    assert_eq!(
        record
            .exprs
            .iter()
            .map(|(_, e)| e.clone())
            .collect::<Vec<_>>(),
        [
            lit_number(1.0),
            Expr::Lit(Literal::String(String::from("a"))),
            lit_number(1.0),
        ]
    );
    assert_eq!(
        record.signature_entries,
        SignatureEntries {
            attr_args: vec![],
            param_attr_args: vec![],
            field_attr_args: vec![MemberAttrArgs {
                member: Idx::from_raw(0),
                attr: Name::new("length"),
                args: Some(vec![CallArg {
                    name: Some(Name::new("min")),
                    value: Idx::from_raw(0),
                }]),
            }],
            union_attr_args: vec![],
            env_attr_args: vec![],
            param_defaults: vec![],
            field_defaults: vec![
                (Idx::from_raw(0), Idx::from_raw(1)),
                (Idx::from_raw(1), Idx::from_raw(2)),
            ],
        }
    );
    the_empty_root(&record);

    let collection = signature_body(
        "content/blog.content.lr",
        concat!(
            "collection BlogPost from \"content/blog/*.md\" {\n",
            "  @length(max: 80) string title\n",
            "  number words = 0\n",
            "}\n",
        ),
    );
    assert_eq!(
        collection
            .locals
            .iter()
            .map(|(_, l)| l.clone())
            .collect::<Vec<_>>(),
        [field("title"), field("words")]
    );
    assert_eq!(
        collection.signature_entries,
        SignatureEntries {
            attr_args: vec![],
            param_attr_args: vec![],
            field_attr_args: vec![MemberAttrArgs {
                member: Idx::from_raw(0),
                attr: Name::new("length"),
                args: Some(vec![CallArg {
                    name: Some(Name::new("max")),
                    value: Idx::from_raw(0),
                }]),
            }],
            union_attr_args: vec![],
            env_attr_args: vec![],
            param_defaults: vec![],
            field_defaults: vec![(Idx::from_raw(1), Idx::from_raw(1))],
        }
    );
    the_empty_root(&collection);
}

/// A function's signature body: its parameters as locals, the declaration's attribute
/// arguments, each parameter's default, and no statements. A function's parameter takes no
/// attributes, so it has no arguments of one.
#[test]
fn a_functions_signature_body_holds_its_attributes_arguments_and_defaults() {
    let body = signature_body(
        "lib/a.lr",
        concat!(
            "@reads(Todos(owner: owner))\n",
            "function List<number> f(number a = 2, string owner, number b = a) {\n",
            "  return []\n",
            "}\n",
        ),
    );
    let param = |name: &str| Local {
        name: Name::new(name),
        origin: LocalOrigin::Param,
    };
    assert_eq!(
        body.locals
            .iter()
            .map(|(_, l)| l.clone())
            .collect::<Vec<_>>(),
        [param("a"), param("owner"), param("b")]
    );
    assert_eq!(
        body.exprs
            .iter()
            .map(|(_, e)| e.clone())
            .collect::<Vec<_>>(),
        [
            Expr::Path(Path::single(Name::new("Todos"))),
            Expr::Path(Path::single(Name::new("owner"))),
            Expr::Call {
                callee: Idx::from_raw(0),
                type_args: vec![],
                args: vec![CallArg {
                    name: Some(Name::new("owner")),
                    value: Idx::from_raw(1),
                }],
            },
            lit_number(2.0),
            Expr::Path(Path::single(Name::new("a"))),
        ]
    );
    // Its types: `List<number>` returned, then each parameter's.
    let ty = |raw| Idx::from_raw(raw);
    assert_eq!(
        body.types
            .iter()
            .map(|(_, t)| t.clone())
            .collect::<Vec<_>>(),
        [
            named("number"),
            TypeRef::Named {
                path: Path::single(Name::new("List")),
                args: vec![ty(0)],
            },
            named("number"),
            named("string"),
            named("number"),
        ]
    );
    assert_eq!(
        body.signature_types,
        SignatureTypes {
            returns: Some(ty(1)),
            params: vec![ty(2), ty(3), ty(4)],
            ..SignatureTypes::default()
        }
    );
    assert_eq!(
        body.params,
        [Idx::from_raw(0), Idx::from_raw(1), Idx::from_raw(2)]
    );
    assert_eq!(body.fields, []);
    assert_eq!(
        body.signature_entries,
        SignatureEntries {
            attr_args: vec![AttrArgs {
                attr: Name::new("reads"),
                args: Some(vec![CallArg {
                    name: None,
                    value: Idx::from_raw(2),
                }]),
            }],
            param_attr_args: vec![],
            field_attr_args: vec![],
            union_attr_args: vec![],
            env_attr_args: vec![],
            param_defaults: vec![
                (Idx::from_raw(0), Idx::from_raw(3)),
                (Idx::from_raw(2), Idx::from_raw(4)),
            ],
            field_defaults: vec![],
        }
    );
    the_empty_root(&body);
}

/// A tag's signature body: its parameters as locals, and its own attributes and its parameters',
/// each with its arguments. One with no parentheses, like `@owner`, has none.
#[test]
fn a_tags_signature_body_holds_its_parameters_and_their_attributes_arguments() {
    let body = signature_body(
        "db/carts.lr",
        "@check(1) tag Carts(@owner string owner, @check(min(2)) @range(3, max: owner) number n)\n",
    );
    let param = |name: &str| Local {
        name: Name::new(name),
        origin: LocalOrigin::Param,
    };
    assert_eq!(
        body.locals
            .iter()
            .map(|(_, l)| l.clone())
            .collect::<Vec<_>>(),
        [param("owner"), param("n")]
    );
    assert_eq!(body.params, [Idx::from_raw(0), Idx::from_raw(1)]);
    assert_eq!(body.fields, []);
    let positional = |raw| CallArg {
        name: None,
        value: Idx::from_raw(raw),
    };
    assert_eq!(
        body.exprs
            .iter()
            .map(|(_, e)| e.clone())
            .collect::<Vec<_>>(),
        [
            lit_number(1.0),
            Expr::Path(Path::single(Name::new("min"))),
            lit_number(2.0),
            Expr::Call {
                callee: Idx::from_raw(1),
                type_args: vec![],
                args: vec![positional(2)],
            },
            lit_number(3.0),
            Expr::Path(Path::single(Name::new("owner"))),
        ]
    );
    assert_eq!(
        body.types
            .iter()
            .map(|(_, t)| t.clone())
            .collect::<Vec<_>>(),
        [named("string"), named("number")]
    );
    assert_eq!(
        body.signature_types,
        SignatureTypes {
            params: vec![Idx::from_raw(0), Idx::from_raw(1)],
            ..SignatureTypes::default()
        }
    );
    let of_n = |attr: &str, args| MemberAttrArgs {
        member: Idx::from_raw(1),
        attr: Name::new(attr),
        args: Some(args),
    };
    assert_eq!(
        body.signature_entries,
        SignatureEntries {
            attr_args: vec![AttrArgs {
                attr: Name::new("check"),
                args: Some(vec![positional(0)]),
            }],
            param_attr_args: vec![
                MemberAttrArgs {
                    member: Idx::from_raw(0),
                    attr: Name::new("owner"),
                    args: None,
                },
                of_n("check", vec![positional(3)]),
                of_n(
                    "range",
                    vec![
                        positional(4),
                        CallArg {
                            name: Some(Name::new("max")),
                            value: Idx::from_raw(5),
                        },
                    ],
                ),
            ],
            field_attr_args: vec![],
            union_attr_args: vec![],
            env_attr_args: vec![],
            param_defaults: vec![],
            field_defaults: vec![],
        }
    );
    the_empty_root(&body);
}
