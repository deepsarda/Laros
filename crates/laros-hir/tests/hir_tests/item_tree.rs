//! Exhaustive tests for `ItemTree`, `ItemSourceMap`, `Signature`, `ItemKey`,
//! `docs_for_item`, and BOM/CRLF position-independence.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_hir::{
    BodyOwner, Container, Field, FunctionSig, ImplKey, Item, ItemKey, ItemKind, ItemName, ItemTree,
    Param, RecordSig, Shared, Signature, WrittenType, docs_for_item, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;

#[test]
fn item_tree_is_position_free_and_docs_attach_only_without_blank_line() {
    let path = fp("lib/todos.server.lr");
    let v1 = concat!(
        "<!-- File header comment separated by blank line -->\n\n",
        "<!-- Represents a task item. -->\n",
        "record Todo {\n",
        "  string id\n",
        "  string title\n",
        "}\n\n",
        "<!-- Lists all todos for a user. -->\n",
        "expose function List<Todo> listTodos(UserId owner) {\n",
        "  return []\n",
        "}\n\n",
        "function Todo clean(Todo t) {\n",
        "  return t\n",
        "}\n",
    );

    // Insert comments, extra blank lines, and completely change the body of `listTodos` and `clean`!
    let v2 = concat!(
        "<!-- File header comment separated by blank line -->\n\n\n\n",
        "<!-- Updated doc comment on Todo -->\n",
        "record Todo {\n",
        "  <!-- field comment -->\n",
        "  string id\n",
        "  string title\n",
        "}\n\n\n",
        "expose function List<Todo> listTodos(UserId owner) {\n",
        "  <!-- completely different body! -->\n",
        "  List<Todo> items = []\n",
        "  return items\n",
        "}\n\n",
        "function Todo clean(Todo t) {\n",
        "  Todo copy = t\n",
        "  return copy\n",
        "}\n",
    );

    let p1 = parse_file(&path, v1);
    let p2 = parse_file(&path, v2);
    assert_eq!(p1.errors(), &[]);
    assert_eq!(p2.errors(), &[]);

    let (tree1, smap1) = lower_item_tree(&path, &p1.syntax());
    let (tree2, smap2) = lower_item_tree(&path, &p2.syntax());

    // Position-free firewall guarantee: ItemTree is 100% identical across comment, whitespace,
    // doc-comment, and body-only edits!
    assert_eq!(tree1, tree2);
    assert_ne!(smap1, smap2);

    // Assert the COMPLETE `ItemTree` structure (imports, items, keys, signatures, setup_count).
    let expected_tree = ItemTree {
        imports: vec![],
        items: vec![
            Item {
                key: ItemKey {
                    file: path.clone(),
                    kind: ItemKind::Record,
                    name: ItemName::Ident(Name::new("Todo")),
                    nth: 0,
                    container: None,
                },
                name: Name::new("Todo"),
                shared: Shared::None,
                attrs: vec![],
                signature: Signature::Record(RecordSig {
                    type_params: vec![],
                    fields: vec![
                        Field {
                            attrs: vec![],
                            ty: Some(WrittenType::new("string")),
                            name: Name::new("id"),
                            has_default: false,
                        },
                        Field {
                            attrs: vec![],
                            ty: Some(WrittenType::new("string")),
                            name: Name::new("title"),
                            has_default: false,
                        },
                    ],
                }),
                has_lost_part: false,
                inner: vec![],
            },
            Item {
                key: ItemKey {
                    file: path.clone(),
                    kind: ItemKind::Function,
                    name: ItemName::Ident(Name::new("listTodos")),
                    nth: 0,
                    container: None,
                },
                name: Name::new("listTodos"),
                shared: Shared::Expose,
                attrs: vec![],
                signature: Signature::Function(FunctionSig {
                    returns: Some(WrittenType::new("List < Todo >")),
                    type_params: vec![],
                    params: vec![Param {
                        attrs: vec![],
                        ty: Some(WrittenType::new("UserId")),
                        name: Name::new("owner"),
                        params: None,
                        has_default: false,
                    }],
                    clauses: vec![],
                }),
                has_lost_part: false,
                inner: vec![],
            },
            Item {
                key: ItemKey {
                    file: path.clone(),
                    kind: ItemKind::Function,
                    name: ItemName::Ident(Name::new("clean")),
                    nth: 0,
                    container: None,
                },
                name: Name::new("clean"),
                shared: Shared::None,
                attrs: vec![],
                signature: Signature::Function(FunctionSig {
                    returns: Some(WrittenType::new("Todo")),
                    type_params: vec![],
                    params: vec![Param {
                        attrs: vec![],
                        ty: Some(WrittenType::new("Todo")),
                        name: Name::new("t"),
                        params: None,
                        has_default: false,
                    }],
                    clauses: vec![],
                }),
                has_lost_part: false,
                inner: vec![],
            },
        ],
        assigned_names: BTreeMap::new(),
        refused_names: BTreeSet::new(),
        setup_count: 0,
    };
    assert_eq!(tree1, expected_tree);

    // Verify `docs_for_item` attaches directly-above comment and ignores blank-line-separated comment.
    let todo_doc1 = docs_for_item(&p1.syntax(), &smap1.item_ptr(&tree1.items[0].key).unwrap());
    let todo_doc2 = docs_for_item(&p2.syntax(), &smap2.item_ptr(&tree2.items[0].key).unwrap());
    let list_doc1 = docs_for_item(&p1.syntax(), &smap1.item_ptr(&tree1.items[1].key).unwrap());
    let list_doc2 = docs_for_item(&p2.syntax(), &smap2.item_ptr(&tree2.items[1].key).unwrap());
    assert_eq!(todo_doc1.as_deref(), Some("Represents a task item."));
    assert_eq!(todo_doc2.as_deref(), Some("Updated doc comment on Todo"));
    assert_eq!(list_doc1.as_deref(), Some("Lists all todos for a user."));
    assert_eq!(list_doc2, None);
}

#[test]
fn item_tree_tracks_impl_and_interface_nested_methods_with_containers() {
    let path = fp("lib/money.lr");
    let src = concat!(
        "interface Printable {\n",
        "  function string format(Self value)\n",
        "}\n",
        "record Money { number cents }\n",
        "impl Money {\n",
        "  function boolean isZero() { return self.cents == 0 }\n",
        "  function number whole() { return self.cents / 100 }\n",
        "}\n",
        "impl Printable for Money {\n",
        "  function string format(Money value) { return \"\" }\n",
        "}\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());

    assert_eq!(tree.items.len(), 4);

    // Interface `Printable` contains nested method `format`, whose container is the interface
    // itself, never an `impl`.
    let iface = &tree.items[0];
    assert_eq!(iface.kind(), ItemKind::Interface);
    assert_eq!(iface.name, Name::new("Printable"));
    assert_eq!(iface.inner.len(), 1);
    assert_eq!(
        iface.inner[0].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new("format")),
            nth: 0,
            container: Some(Container::Interface(Name::new("Printable"))),
        }
    );

    // Inherent `impl Money` contains `isZero` and `whole` with `container: ImplKey { target_type: Money, interface_name: None }`.
    let inherent = &tree.items[2];
    assert_eq!(inherent.kind(), ItemKind::Impl);
    assert_eq!(inherent.inner.len(), 2);
    assert_eq!(
        inherent.inner[0].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new("isZero")),
            nth: 0,
            container: Some(Container::Impl(ImplKey {
                target_type: Name::new("Money"),
                interface_name: None,
            })),
        }
    );
    assert_eq!(
        inherent.inner[1].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new("whole")),
            nth: 0,
            container: Some(Container::Impl(ImplKey {
                target_type: Name::new("Money"),
                interface_name: None,
            })),
        }
    );

    // Trait `impl Printable for Money` contains `format` with `container: ImplKey { target_type: Money, interface_name: Some(Printable) }`.
    let trait_impl = &tree.items[3];
    assert_eq!(trait_impl.kind(), ItemKind::Impl);
    assert_eq!(trait_impl.inner.len(), 1);
    let trait_method_key = ItemKey {
        file: path.clone(),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new("format")),
        nth: 0,
        container: Some(Container::Impl(ImplKey {
            target_type: Name::new("Money"),
            interface_name: Some(Name::new("Printable")),
        })),
    };
    assert_eq!(trait_impl.inner[0].key, trait_method_key);

    // Every nested method is discoverable via `find_item`, `all_items`, and `ItemSourceMap`.
    assert_eq!(tree.all_items().count(), 8);
    assert_eq!(
        tree.find_item(&trait_method_key),
        Some(&trait_impl.inner[0])
    );
    assert!(smap.item_ptr(&trait_method_key).is_some());
    assert!(smap.item_ptr(&inherent.inner[0].key).is_some());
    assert!(smap.item_ptr(&inherent.inner[1].key).is_some());
}

/// "`impl T for T` and an interface's own signature can never share an id" (Compiler → 10. The
/// front end → A file's items, exports and kind): the same file, kind, name and `nth`, told
/// apart by the kind of container alone. An `impl T` with no interface is a third.
#[test]
fn an_interfaces_signature_and_an_impl_of_it_for_itself_have_ids_of_their_own() {
    let path = fp("lib/shape.lr");
    let src = concat!(
        "interface Shape {\n",
        "  function number area(Self value)\n",
        "}\n",
        "impl Shape for Shape {\n",
        "  function number area(Shape value) { return 1 }\n",
        "}\n",
        "impl Shape {\n",
        "  function number area() { return 2 }\n",
        "}\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let area = |container| ItemKey {
        file: path.clone(),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new("area")),
        nth: 0,
        container: Some(container),
    };
    let shape = |interface_name| {
        Container::Impl(ImplKey {
            target_type: Name::new("Shape"),
            interface_name,
        })
    };
    let keys = [
        area(Container::Interface(Name::new("Shape"))),
        area(shape(Some(Name::new("Shape")))),
        area(shape(None)),
    ];
    assert_eq!(
        tree.items
            .iter()
            .flat_map(|item| &item.inner)
            .map(|item| item.key.clone())
            .collect::<Vec<_>>(),
        keys
    );
    // Each id finds its own declaration, in the tree and in the text.
    for (key, written) in keys.iter().zip([
        "function number area(Self value)",
        "function number area(Shape value) { return 1 }",
        "function number area() { return 2 }",
    ]) {
        assert_eq!(tree.find_item(key).map(|item| &item.key), Some(key));
        let node = smap
            .item_ptr(key)
            .expect("a pointer for each id")
            .to_node(&parsed.syntax());
        assert_eq!(node.text().to_string().trim(), written);
    }
}

#[test]
fn item_tree_disambiguates_duplicate_declarations_with_nth() {
    let path = fp("lib/dups.lr");
    let src = concat!(
        "function number calc() { return 1 }\n",
        "function number calc() { return 2 }\n",
        "record Point { number x }\n",
        "record Point { number y }\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());

    assert_eq!(tree.items.len(), 4);
    assert_eq!(tree.items[0].key.nth, 0);
    assert_eq!(tree.items[1].key.nth, 1);
    assert_eq!(tree.items[2].key.nth, 0);
    assert_eq!(tree.items[3].key.nth, 1);

    assert_ne!(
        smap.item_ptr(&tree.items[0].key),
        smap.item_ptr(&tree.items[1].key)
    );
    assert_ne!(
        smap.item_ptr(&tree.items[2].key),
        smap.item_ptr(&tree.items[3].key)
    );
}

#[test]
fn signature_changes_when_default_value_is_added_or_removed() {
    let path = fp("lib/defaults.lr");
    let without_defaults = concat!(
        "function string greet(string name) { return name }\n",
        "record Range { number from; number to }\n",
    );
    let with_defaults = concat!(
        "function string greet(string name = \"world\") { return name }\n",
        "record Range { number from = 0; number to = 10 }\n",
    );

    let p_no = parse_file(&path, without_defaults);
    let p_yes = parse_file(&path, with_defaults);
    assert_eq!(p_no.errors(), &[]);
    assert_eq!(p_yes.errors(), &[]);

    let (t_no, _) = lower_item_tree(&path, &p_no.syntax());
    let (t_yes, _) = lower_item_tree(&path, &p_yes.syntax());

    assert_ne!(t_no.items[0].signature, t_yes.items[0].signature);
    assert_ne!(t_no.items[1].signature, t_yes.items[1].signature);
    let greet = |has_default: bool| {
        Signature::Function(FunctionSig {
            returns: Some(WrittenType::new("string")),
            type_params: vec![],
            params: vec![Param {
                attrs: vec![],
                ty: Some(WrittenType::new("string")),
                name: Name::new("name"),
                params: None,
                has_default,
            }],
            clauses: vec![],
        })
    };
    let range = |has_default: bool| {
        let field = |name: &str| Field {
            attrs: vec![],
            ty: Some(WrittenType::new("number")),
            name: Name::new(name),
            has_default,
        };
        Signature::Record(RecordSig {
            type_params: vec![],
            fields: vec![field("from"), field("to")],
        })
    };
    assert_eq!(t_no.items[0].signature, greet(false));
    assert_eq!(t_yes.items[0].signature, greet(true));
    assert_eq!(t_no.items[1].signature, range(false));
    assert_eq!(t_yes.items[1].signature, range(true));
}

#[test]
fn bom_and_crlf_produce_identical_item_tree_and_body_as_lf_without_bom() {
    let path = fp("lib/line-endings.lr");
    let lf_src = concat!(
        "record Item {\n",
        "  string name\n",
        "}\n\n",
        "function string formatItem(Item item) {\n",
        "  string label = \"\"\"\n",
        "    hello\n",
        "    world\n",
        "  \"\"\"\n",
        "  return \"@{label}: @{item.name}\"\n",
        "}\n",
    );
    let bom_crlf_src = format!("\u{FEFF}{}", lf_src.replace('\n', "\r\n"));

    let p_lf = parse_file(&path, lf_src);
    let p_crlf = parse_file(&path, &bom_crlf_src);
    assert_eq!(p_lf.errors(), &[]);
    assert_eq!(p_crlf.errors(), &[]);

    let (tree_lf, smap_lf) = lower_item_tree(&path, &p_lf.syntax());
    let (tree_crlf, smap_crlf) = lower_item_tree(&path, &p_crlf.syntax());
    assert_eq!(tree_lf, tree_crlf);
    assert_ne!(smap_lf, smap_crlf);

    let fn_item = &tree_lf.items[1];
    let decl_lf = smap_lf
        .item_ptr(&fn_item.key)
        .unwrap()
        .to_node(&p_lf.syntax());
    let decl_crlf = smap_crlf
        .item_ptr(&fn_item.key)
        .unwrap()
        .to_node(&p_crlf.syntax());

    let (body_lf, bmap_lf) =
        lower_body_alone(&BodyOwner::cast(decl_lf.clone()).expect("a declaration"));
    let (body_crlf, bmap_crlf) =
        lower_body_alone(&BodyOwner::cast(decl_crlf.clone()).expect("a declaration"));
    assert_eq!(body_lf, body_crlf);
    assert_eq!(body_lf.diagnostics, vec![]);
    assert_ne!(bmap_lf, bmap_crlf);
}
