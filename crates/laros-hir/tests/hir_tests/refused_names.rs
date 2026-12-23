//! What the item tree, a file's exports and a body hold of the declarations a syntax error
//! refuses, so that name resolution adds no second error for them ("One mistake gives one
//! message": Compiler → 12. Diagnostics → What stops a flood of follow-on errors): the names of
//! `enum Color { … }`, the type parameters of `impl Page<T>`, and the types of `Hello there`,
//! which has no value.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, Container, FileKind, ImplKey, ItemKey, ItemKind, ItemName, ItemSourceMap,
    ItemTree, Stmt, compute_file_exports, lower_body, lower_body_in, lower_item_tree,
    lower_signature_body_in,
};
use laros_syntax::{Parse, parse_file};

use crate::fp;

const PATH: &str = "lib/a.lr";

fn names(names: &[&str]) -> Vec<Name> {
    names.iter().map(|name| Name::new(name)).collect()
}

/// `src` parsed with the errors `codes`, in order, and its item tree with its map.
#[track_caller]
fn lowered(src: &str, codes: &[Code]) -> (Parse, ItemTree, ItemSourceMap) {
    let parsed = parse_file(&fp(PATH), src);
    let found: Vec<Code> = parsed.errors().iter().map(|error| error.code).collect();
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
            "function void f() { fn local() { }; const other = 1 }\n",
            "interface Box<T> { function T get(T x) }\n",
        ),
        &[
            Code::S156,
            Code::S156,
            Code::S156,
            Code::S156,
            Code::S156,
            Code::S156,
            Code::S114,
        ],
    );
    let refused: BTreeSet<Name> = names(&["Color", "loadRows"]).into_iter().collect();
    assert_eq!(tree.refused_names, refused);
    // `limit`, `a` and `x` are constants of the file, whose types alone are missing.
    let declared: Vec<(ItemKind, &str)> = tree
        .items
        .iter()
        .map(|item| (item.kind(), item.name.as_str()))
        .collect();
    assert_eq!(
        declared,
        [
            (ItemKind::Constant, "limit"),
            (ItemKind::Constant, "a"),
            (ItemKind::Constant, "x"),
            (ItemKind::Record, "Row"),
            (ItemKind::Function, "f"),
            (ItemKind::Interface, "Box"),
        ]
    );
    let exports = compute_file_exports(FileKind::Ordinary, &tree);
    assert_eq!(exports.refused_names, refused);
    let shared: Vec<&str> = exports.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(shared, ["limit", "a", "x", "Row", "f", "Box"]);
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

/// `Todo` is written where a type parameter would stand, so it counts too, though it exists.
#[test]
fn the_names_refused_around_a_function_are_those_of_the_head_it_stands_in() {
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
        (function("first", impl_of("Page", None)), names(&["T"])),
        (function("last", impl_of("Page", None)), names(&["T"])),
        (
            function("get", impl_of("Rows", Some("Box"))),
            names(&["Todo", "List", "K"]),
        ),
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
    let whole = function("whole", impl_of("Page", None));
    assert!(map.item_ptrs.contains_key(&whole));
    assert_eq!(map.refused_around(&whole), []);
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
            "impl Page<T, U> { function T first<V>(T x) { return x } }\n",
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

/// The types marked in `body` as lacking their value, each as the arena holds it.
fn valueless(body: &Body) -> Vec<String> {
    body.valueless_types
        .iter()
        .map(|&ty| format!("{ty:?} {:?}", body.types[ty]))
        .collect()
}

/// Each declared type stands for its whole: `List<Hello> b` marks the list, not its `Hello` too.
#[test]
fn a_body_marks_the_type_of_each_declaration_that_stops_before_its_value() {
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
            "}\n",
        ),
        &[
            Code::S085,
            Code::S032,
            Code::S085,
            Code::S156,
            Code::S156,
            Code::S085,
        ],
    );
    let (body, signature) = bodies(&parsed, &map, &tree.items[0].key);
    let marked: Vec<(&str, bool)> = body
        .stmts
        .iter()
        .filter_map(|(_, stmt)| {
            if let Stmt::Value { ty, local, .. } = stmt {
                Some((
                    body.locals[*local].name.as_str(),
                    body.valueless_types.contains(ty),
                ))
            } else {
                assert!(matches!(stmt, Stmt::For { .. }), "{stmt:?}");
                None
            }
        })
        .collect();
    let mut by_name = marked;
    by_name.sort_unstable();
    assert_eq!(
        by_name,
        [
            ("a", true),
            ("b", true),
            ("c", false),
            ("d", true),
            ("e", true),
            ("g", false),
            ("i", true),
        ]
    );
    assert_eq!(body.valueless_types.len(), 5, "{:?}", valueless(&body));
    assert_eq!(valueless(&signature), Vec::<String>::new());
}

/// A constant's type is its signature's, so the signature body marks it. A record's field has no
/// value to lack.
#[test]
fn a_signature_marks_the_type_of_a_constant_that_stops_before_its_value() {
    let (parsed, tree, map) = lowered(
        "Hello there\nHello other = 1\nrecord R { Hello a }\n",
        &[Code::S085],
    );
    let [there, other, record] = &tree.items[..] else {
        panic!("three items: {:?}", tree.items);
    };
    let (block, signature) = bodies(&parsed, &map, &there.key);
    assert_eq!(valueless(&block), Vec::<String>::new());
    assert_eq!(
        signature.dump(),
        concat!(
            "root: b0\n",
            "valueless_types: t0\n",
            "declared: t0\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"Hello\")] }, args: [] }\n",
        )
    );
    for item in [other, record] {
        let (block, signature) = bodies(&parsed, &map, &item.key);
        assert_eq!(valueless(&block), Vec::<String>::new());
        assert_eq!(valueless(&signature), Vec::<String>::new());
    }
}

/// The dump that every snapshot of a body is made of shows both lists.
#[test]
fn a_bodys_dump_shows_its_refused_names_and_its_types_without_a_value() {
    let (parsed, tree, map) = lowered(
        "impl Page<T> { function void f() { List<Hello> a } }\n",
        &[Code::S114, Code::S032],
    );
    let (body, _) = bodies(&parsed, &map, &tree.items[0].inner[0].key);
    assert_eq!(
        body.dump(),
        concat!(
            "root: b0\n",
            "refused_names: T\n",
            "valueless_types: t1\n",
            "locals:\n",
            "  l0: Local { name: Name(\"a\"), origin: Value(Const) }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
            "stmts:\n",
            "  s0: Value { attr_args: [], kind: Const, ty: Idx(1), local: Idx(0), init: None }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"Hello\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"List\")] }, args: [Idx(0)] }\n",
        )
    );
}
