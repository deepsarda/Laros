//! Exhaustive tests for `ItemTree`, `ItemSourceMap`, `SignatureText`, `ItemKey`,
//! `docs_for_item`, and BOM/CRLF position-independence.

use laros_base::Name;
use laros_hir::{
    ImplKey, Item, ItemKey, ItemKind, ItemTree, Shared, SignatureText, docs_for_item, lower_body,
    lower_item_tree,
};
use laros_syntax::parse_file;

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

    let p1 = parse_file(v1);
    let p2 = parse_file(v2);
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
                    name: Name::new("Todo"),
                    nth: 0,
                    container: None,
                },
                kind: ItemKind::Record,
                name: Name::new("Todo"),
                shared: Shared::None,
                attrs: vec![],
                signature: SignatureText {
                    canonical: String::from("Todo string id ; string title ;"),
                    is_void_return: false,
                    param_names: vec![],
                    field_names: vec![Name::new("id"), Name::new("title")],
                    env_decls: vec![],
                },
                inner: vec![],
            },
            Item {
                key: ItemKey {
                    file: path.clone(),
                    kind: ItemKind::Function,
                    name: Name::new("listTodos"),
                    nth: 0,
                    container: None,
                },
                kind: ItemKind::Function,
                name: Name::new("listTodos"),
                shared: Shared::Expose,
                attrs: vec![],
                signature: SignatureText {
                    canonical: String::from("List < Todo > listTodos ( UserId owner , )"),
                    is_void_return: false,
                    param_names: vec![Name::new("owner")],
                    field_names: vec![],
                    env_decls: vec![],
                },
                inner: vec![],
            },
            Item {
                key: ItemKey {
                    file: path.clone(),
                    kind: ItemKind::Function,
                    name: Name::new("clean"),
                    nth: 0,
                    container: None,
                },
                kind: ItemKind::Function,
                name: Name::new("clean"),
                shared: Shared::None,
                attrs: vec![],
                signature: SignatureText {
                    canonical: String::from("Todo clean ( Todo t , )"),
                    is_void_return: false,
                    param_names: vec![Name::new("t")],
                    field_names: vec![],
                    env_decls: vec![],
                },
                inner: vec![],
            },
        ],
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
        "  function string format(Self value) { return \"\" }\n",
        "}\n",
    );
    let parsed = parse_file(src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());

    assert_eq!(tree.items.len(), 4);

    // Interface `Printable` contains nested method `format` with `container: ImplKey { target_type: Printable, interface_name: Some(Printable) }`.
    let iface = &tree.items[0];
    assert_eq!(iface.kind, ItemKind::Interface);
    assert_eq!(iface.name, Name::new("Printable"));
    assert_eq!(iface.inner.len(), 1);
    assert_eq!(
        iface.inner[0].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: Name::new("format"),
            nth: 0,
            container: Some(ImplKey {
                target_type: Name::new("Printable"),
                interface_name: Some(Name::new("Printable")),
            }),
        }
    );

    // Inherent `impl Money` contains `isZero` and `whole` with `container: ImplKey { target_type: Money, interface_name: None }`.
    let inherent = &tree.items[2];
    assert_eq!(inherent.kind, ItemKind::Impl);
    assert_eq!(inherent.inner.len(), 2);
    assert_eq!(
        inherent.inner[0].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: Name::new("isZero"),
            nth: 0,
            container: Some(ImplKey {
                target_type: Name::new("Money"),
                interface_name: None,
            }),
        }
    );
    assert_eq!(
        inherent.inner[1].key,
        ItemKey {
            file: path.clone(),
            kind: ItemKind::Function,
            name: Name::new("whole"),
            nth: 0,
            container: Some(ImplKey {
                target_type: Name::new("Money"),
                interface_name: None,
            }),
        }
    );

    // Trait `impl Printable for Money` contains `format` with `container: ImplKey { target_type: Money, interface_name: Some(Printable) }`.
    let trait_impl = &tree.items[3];
    assert_eq!(trait_impl.kind, ItemKind::Impl);
    assert_eq!(trait_impl.inner.len(), 1);
    let trait_method_key = ItemKey {
        file: path.clone(),
        kind: ItemKind::Function,
        name: Name::new("format"),
        nth: 0,
        container: Some(ImplKey {
            target_type: Name::new("Money"),
            interface_name: Some(Name::new("Printable")),
        }),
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

#[test]
fn item_tree_disambiguates_duplicate_declarations_with_nth() {
    let path = fp("lib/dups.lr");
    let src = concat!(
        "function number calc() { return 1 }\n",
        "function number calc() { return 2 }\n",
        "record Point { number x }\n",
        "record Point { number y }\n",
    );
    let parsed = parse_file(src);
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
fn signature_text_changes_when_default_value_is_added_or_removed() {
    let path = fp("lib/defaults.lr");
    let without_defaults = concat!(
        "function string greet(string name) { return name }\n",
        "record Range { number from; number to }\n",
    );
    let with_defaults = concat!(
        "function string greet(string name = \"world\") { return name }\n",
        "record Range { number from = 0; number to = 10 }\n",
    );

    let p_no = parse_file(without_defaults);
    let p_yes = parse_file(with_defaults);
    assert_eq!(p_no.errors(), &[]);
    assert_eq!(p_yes.errors(), &[]);

    let (t_no, _) = lower_item_tree(&path, &p_no.syntax());
    let (t_yes, _) = lower_item_tree(&path, &p_yes.syntax());

    assert_ne!(t_no.items[0].signature, t_yes.items[0].signature);
    assert_ne!(t_no.items[1].signature, t_yes.items[1].signature);
    assert_eq!(
        t_no.items[0].signature.canonical,
        "string greet ( string name , )"
    );
    assert_eq!(
        t_yes.items[0].signature.canonical,
        "string greet ( string name = _ , )"
    );
    assert_eq!(
        t_no.items[1].signature.canonical,
        "Range number from ; number to ;"
    );
    assert_eq!(
        t_yes.items[1].signature.canonical,
        "Range number from = _ ; number to = _ ;"
    );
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
        "  return `${label}: ${item.name}`\n",
        "}\n",
    );
    // Replace backticks? No — Laros uses standard `"${...}"` strings.
    let lf_src = lf_src.replace('`', "\"");
    let bom_crlf_src = format!("\u{FEFF}{}", lf_src.replace('\n', "\r\n"));

    let p_lf = parse_file(&lf_src);
    let p_crlf = parse_file(&bom_crlf_src);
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

    let (body_lf, bmap_lf) = lower_body(fn_item.kind, &decl_lf, false);
    let (body_crlf, bmap_crlf) = lower_body(fn_item.kind, &decl_crlf, false);
    assert_eq!(body_lf, body_crlf);
    assert_eq!(body_lf.diagnostics, vec![]);
    assert_ne!(bmap_lf, bmap_crlf);
}
