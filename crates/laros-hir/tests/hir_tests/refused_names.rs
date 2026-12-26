//! What the item tree, a file's exports and a body hold of the declarations a syntax error
//! refuses, so that name resolution adds no second error for them ("One mistake gives one
//! message": Compiler → 12. Diagnostics → What stops a flood of follow-on errors): the names of
//! `enum Color { … }` and the type parameters of `interface Box<T>`, which stand on no node of a body,
//! and the type of `Hello there`, which has no value and "says so itself" (Compiler → 10. The front
//! end → Bodies).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, Container, FileKind, ImplKey, ItemKey, ItemKind, ItemName, ItemSourceMap,
    ItemTree, Stmt, TypeRef, TypeRefId, compute_file_exports, lower_body, lower_body_in,
    lower_item_tree, lower_signature_body_in,
};
use laros_syntax::{Parse, parse_file};

use crate::{fp, shown_codes};

const PATH: &str = "lib/a.lr";

fn names(names: &[&str]) -> Vec<Name> {
    names.iter().map(|name| Name::new(name)).collect()
}

/// `src` parsed with the errors `codes`, in order, and its item tree with its map.
#[track_caller]
fn lowered(src: &str, codes: &[Code]) -> (Parse, ItemTree, ItemSourceMap) {
    let parsed = parse_file(&fp(PATH), src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes, "{src}");
    let (tree, map) = lower_item_tree(&fp(PATH), &parsed.syntax());
    (parsed, tree, map)
}

#[test]
fn a_files_refused_names_are_those_of_its_top_level_alone() {
    let (_, tree, map) = lowered(
        concat!(
            "enum Color { Red, Green }\n",
            "export fn loadRows(number count) { fn inner() { } }\n",
            "let limit = 3\n",
            "const { a, b: x } = pair()\n",
            "record Row { string id }\n",
            "function void f() { fn local() { }\n  const other = 1 }\n",
            "interface Box<T> { function T get(T x) }\n",
        ),
        &[
            Code::S159,
            Code::S159,
            Code::S159,
            Code::S108,
            Code::S159,
            Code::S159,
            Code::S114,
        ],
    );
    let refused: BTreeSet<Name> = names(&["Color"]).into_iter().collect();
    assert_eq!(tree.refused_names, refused);
    // `loadRows` is a function in spite of its `fn`. `limit`, `a` and `x` are constants of the file, whose types
    // alone are missing, and the value of the last two has an item of its own, with no name.
    let declared: Vec<(ItemKind, &str)> = tree
        .items
        .iter()
        .map(|item| (item.kind(), item.name.as_str()))
        .collect();
    assert_eq!(
        declared,
        [
            (ItemKind::Function, "loadRows"),
            (ItemKind::Constant, "limit"),
            (ItemKind::Constant, "a"),
            (ItemKind::Constant, "x"),
            (ItemKind::Constant, ""),
            (ItemKind::Record, "Row"),
            (ItemKind::Function, "f"),
            (ItemKind::Interface, "Box"),
        ]
    );
    let exports = compute_file_exports(FileKind::Ordinary, &tree);
    assert_eq!(exports.refused_names, refused);
    let shared: Vec<&str> = exports.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(shared, ["loadRows", "limit", "a", "x", "Row", "f", "Box"]);
    // `Box`'s own list is refused around its function, and no other item has one around it.
    assert_eq!(map.refused_around.len(), 1);
}

/// The key of the function `name` in `container`.
fn function(name: &str, container: Container) -> ItemKey {
    ItemKey {
        file: fp(PATH),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
        container: Some(container),
    }
}

fn impl_of(target: &str, interface: Option<&str>) -> Container {
    Container::Impl(ImplKey {
        target_type: Name::new(target),
        interface_name: interface.map(Name::new),
    })
}

/// An `impl` writes a type there, which declares nothing.
#[test]
fn the_names_refused_around_a_function_are_the_type_parameters_of_its_interface() {
    let (_, _, map) = lowered(
        concat!(
            "interface Box<T, U> { function T get(T x); function U other(U x) }\n",
            "interface Plain { function string get(string x) }\n",
            "impl Page<T> { function T first(T x) { return x }; function void last() { } }\n",
            "impl Box for Rows<Todo, List<K>> { function K get(K x) { return x } }\n",
            "impl Page { function void whole() { } }\n",
            "page Home<T>(T a) { function T local(T x) { return x }; <p>a</p> }\n",
            "function void f() { }\n",
        ),
        &[Code::S114, Code::S114, Code::S114, Code::S114],
    );
    let in_box = Container::Interface(Name::new("Box"));
    let expected: BTreeMap<ItemKey, Vec<Name>> = [
        (function("get", in_box.clone()), names(&["T", "U"])),
        (function("other", in_box), names(&["T", "U"])),
    ]
    .into_iter()
    .collect();
    let found: BTreeMap<ItemKey, Vec<Name>> = map
        .refused_around
        .iter()
        .map(|(key, names)| (key.clone(), names.to_vec()))
        .collect();
    assert_eq!(found, expected);
    for (key, names) in &expected {
        assert_eq!(map.refused_around(key), names.as_slice());
    }
    for of_an_impl in [
        function("first", impl_of("Page", None)),
        function("get", impl_of("Rows", Some("Box"))),
        function("whole", impl_of("Page", None)),
    ] {
        assert!(map.item_ptrs.contains_key(&of_an_impl));
        assert_eq!(map.refused_around(&of_an_impl), []);
    }
}

/// The declaration `key` names, lowered as a build lowers it: with the names refused around it.
fn bodies(parsed: &Parse, map: &ItemSourceMap, key: &ItemKey) -> (Body, Body) {
    let node = map
        .item_ptr(key)
        .expect("the item")
        .to_node(&parsed.syntax());
    let owner = BodyOwner::cast(node).expect("a declaration");
    let around = map.refused_around(key);
    (
        lower_body_in(&owner, around).0,
        lower_signature_body_in(&owner, around).0,
    )
}

/// Both bodies of a declaration hold its head's refused names, and a function's hold the ones
/// around it first. [`lower_body`] alone knows only the declaration it's given.
#[test]
fn both_bodies_hold_the_refused_names_of_the_head_and_of_what_is_around_it() {
    let (parsed, tree, map) = lowered(
        concat!(
            "interface Box<T, U> { function T first<V>(T x) }\n",
            "page Home<A>(A a) { <p>a</p> }\n",
            "function void plain<T>(T x) { }\n",
        ),
        &[Code::S114, Code::S114],
    );
    let [block, home, plain] = &tree.items[..] else {
        panic!("three items: {:?}", tree.items);
    };
    let first = &block.inner[0];
    for (item, refused, type_params) in [
        (block, &["T", "U"][..], &[][..]),
        (first, &["T", "U"], &["V"]),
        (home, &["A"], &[]),
        (plain, &[], &["T"]),
    ] {
        let (body, signature) = bodies(&parsed, &map, &item.key);
        for body in [&body, &signature] {
            assert_eq!(body.refused_names, names(refused), "{:?}", item.name);
            assert_eq!(body.type_params, names(type_params), "{:?}", item.name);
        }
    }
    let node = map
        .item_ptr(&first.key)
        .expect("the method")
        .to_node(&parsed.syntax());
    let (alone, _) = lower_body(&BodyOwner::cast(node).expect("a function"));
    assert_eq!(alone.refused_names, []);
    // Nothing else tells the two apart.
    let (mut around, _) = bodies(&parsed, &map, &first.key);
    around.refused_names.clear();
    assert_eq!(around, alone);
}

/// The type `ty` of `body` as it's written, after `valueless` where its declaration stops before its
/// value.
fn written(body: &Body, ty: TypeRefId) -> String {
    match &body.types[ty] {
        TypeRef::Named { path, args } => {
            let args: Vec<String> = args.iter().map(|&arg| written(body, arg)).collect();
            let name = &path.segments[0];
            if args.is_empty() {
                name.to_string()
            } else {
                format!("{name}<{}>", args.join(", "))
            }
        }
        TypeRef::Nullable(inner) => format!("{}?", written(body, *inner)),
        TypeRef::Valueless(inner) => format!("valueless {}", written(body, *inner)),
        ty @ (TypeRef::Function { .. } | TypeRef::Missing) => format!("{ty:?}"),
    }
}

/// Each declared type stands for its whole: in `List<Hello> b` it's the list that lacks its value,
/// and not its `Hello` too. Only a `url mut` of a nullable type needs none, and in `Hello k =` it's
/// the value that's missing.
#[test]
fn the_type_of_each_declaration_that_stops_before_its_value_says_so_itself() {
    let (parsed, tree, map) = lowered(
        concat!(
            "function void f() {\n",
            "  Hello a\n",
            "  List<Hello> b\n",
            "  Hello c = 1\n",
            "  mut Hello d\n",
            "  let Hello e\n",
            "  let Hello g = 1\n",
            "  for (Hello h of l) { Hello i }\n",
            "  Hello? j\n",
            "  Hello k =\n",
            "  url mut Hello m\n",
            "  url mut Hello? n\n",
            "}\n",
        ),
        &[
            Code::S085,
            Code::S085,
            Code::S085,
            Code::S159,
            Code::S159,
            Code::S085,
            Code::S085,
            Code::S065,
            Code::S085,
        ],
    );
    let (body, signature) = bodies(&parsed, &map, &tree.items[0].key);
    let mut declared: Vec<(&str, String, bool)> = body
        .stmts
        .iter()
        .map(|(_, stmt)| {
            let (local, ty, has_eq) = if let Stmt::Value {
                local, ty, init, ..
            } = stmt
            {
                (local, ty, init.is_some())
            } else if let Stmt::For { local, ty, .. } = stmt {
                (local, ty, false)
            } else {
                panic!("neither a value nor a loop: {stmt:?}")
            };
            let name = body.locals[*local].name.as_str();
            (name, written(&body, *ty), has_eq)
        })
        .collect();
    declared.sort_unstable();
    let expected = [
        ("a", "valueless Hello", false),
        ("b", "valueless List<Hello>", false),
        ("c", "Hello", true),
        ("d", "valueless Hello", false),
        ("e", "valueless Hello", false),
        ("g", "Hello", true),
        ("h", "Hello", false),
        ("i", "valueless Hello", false),
        ("j", "valueless Hello?", false),
        ("k", "Hello", true),
        ("m", "valueless Hello", false),
        ("n", "Hello?", false),
    ];
    assert_eq!(
        declared,
        expected.map(|(name, ty, has_eq)| (name, String::from(ty), has_eq))
    );
    assert_eq!(signature.dump(), FUNCTION_OF_NOTHING);
}

/// The signature body of `function void f()`.
const FUNCTION_OF_NOTHING: &str = concat!(
    "root: b0\n",
    "returns: t0\n",
    "blocks:\n",
    "  b0: Block { stmts: [], role: Unused }\n",
    "types:\n",
    "  t0: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
);

/// A constant's type is its signature's, so it says so there. A record's field has no value to lack.
#[test]
fn the_type_of_a_constant_that_stops_before_its_value_says_so_in_its_signature() {
    let (parsed, tree, map) = lowered(
        "Hello there\nHello other = 1\nHello lost =\nrecord R { Hello a }\n",
        &[Code::S085, Code::S065],
    );
    let dumps: Vec<[String; 2]> = tree
        .items
        .iter()
        .map(|item| {
            let (block, signature) = bodies(&parsed, &map, &item.key);
            [block.dump(), signature.dump()]
        })
        .collect();

    let block = |stmts: &str, role: &str, value: &str| {
        format!("root: b0\nblocks:\n  b0: Block {{ stmts: [{stmts}], role: {role} }}\n{value}")
    };
    let value_of = |value: &str| {
        let stmt = format!("stmts:\n  s0: Expr(Idx(0))\nexprs:\n  e0: {value}\n");
        block("Idx(0)", "Value", &stmt)
    };
    let signature = |declared: &str, valueless: &str| {
        format!(
            concat!(
                "root: b0\n",
                "{}",
                "blocks:\n",
                "  b0: Block {{ stmts: [], role: Unused }}\n",
                "types:\n",
                "  t0: Named {{ path: Path {{ segments: [Name(\"Hello\")] }}, args: [] }}\n",
                "{}",
            ),
            declared, valueless
        )
    };
    let field =
        "fields:\n  l0 (a): t0\nlocals:\n  l0: Local { name: Name(\"a\"), origin: Field }\n";
    let expected = [
        [
            block("", "Value", ""),
            signature("declared: t1\n", "  t1: Valueless(Idx(0))\n"),
        ],
        [value_of("Lit(Number(1))"), signature("declared: t0\n", "")],
        [value_of("Missing"), signature("declared: t0\n", "")],
        [block("", "Unused", ""), signature(field, "")],
    ];
    assert_eq!(dumps, expected);
}

/// The dump that every snapshot of a body is made of shows both.
#[test]
fn a_bodys_dump_shows_its_refused_names_and_each_type_without_a_value() {
    let (parsed, tree, map) = lowered(
        "page Home<T>() {\n  List<Hello> a\n}\n",
        &[Code::S114, Code::S085],
    );
    let (body, _) = bodies(&parsed, &map, &tree.items[0].key);
    assert_eq!(
        body.dump(),
        concat!(
            "root: b0\n",
            "refused_names: T\n",
            "locals:\n",
            "  l0: Local { name: Name(\"a\"), origin: Value(Const) }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Markup }\n",
            "stmts:\n",
            "  s0: Value { attr_args: [], kind: Const, ty: Idx(2), local: Idx(0), init: None }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"Hello\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"List\")] }, args: [Idx(0)] }\n",
            "  t2: Valueless(Idx(1))\n",
        )
    );
}
