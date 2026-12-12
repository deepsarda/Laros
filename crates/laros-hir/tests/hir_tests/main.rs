//! Exhaustive tests for `laros-hir`: file kinds, position-free `ItemTree`, `FileExports`,
//! `ProjectModules`, `FileScope`, `Body` arenas, `BodySourceMap`, `BodyResolution`,
//! `BodyKinds`, `StyleCss`, literal decoding, multi-line dedent, and markup whitespace.

mod body;
mod file_kind;
mod item_tree;
mod resolve;
mod scope;
mod style_css;

use laros_base::{FilePath, Name};
use laros_diagnostics::{Arg, Code, render_text};
use laros_hir::{
    BodyKind, FileKind, MarkupChild, Resolution, compute_body_kinds, compute_file_exports,
    lower_body, lower_item_tree, resolve_body, resolve_file_scope,
};
use laros_syntax::parse_file;

pub fn fp(s: &str) -> FilePath {
    FilePath::new(s).expect("valid test path")
}

pub fn render_diag_message(code: Code, args: &[Arg]) -> String {
    render_text(code.row().text, args)
}

pub fn render_diag_fix(code: Code, args: &[Arg]) -> String {
    render_text(code.row().fix, args)
}

#[test]
fn todo_item_body_resolution_body_kinds_and_comment_backdating() {
    let path = fp("components/todo-item.component.lr");
    let src_before = concat!(
        "import { Todo } from \"~/db/todos\"\n\n",
        "component TodoItem(Todo todo, Async<void>? status, void mark(boolean done), void retry()) {\n",
        "  <li class:done=@{todo.done}>\n",
        "    <label>\n",
        "      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n",
        "    </label>\n",
        "    @match (status) {\n",
        "      null | Pending | Done => nothing\n",
        "      Failed(GaveUp(_))     => <button class=\"note\" on:click=@{() => retry()}>Not saved. Try again</button>\n",
        "      Failed                => raise\n",
        "    }\n",
        "  </li>\n",
        "}\n",
    );

    // Exact design-doc backdating example (`docs/design.md:28980-28991`):
    // insert a 42-byte comment above `<button ...>`.
    let src_after = src_before.replace(
        "      Failed(GaveUp(_))",
        "      <!-- shown when the save failed -->\n      Failed(GaveUp(_))",
    );

    let db_path = fp("db/todos.lr");
    let db_parse = parse_file("record Todo { string id; string title; boolean done }\n");
    let (db_tree, _) = lower_item_tree(&db_path, &db_parse.syntax());
    let db_exp = compute_file_exports(FileKind::Database, &db_tree);

    let p_before = parse_file(src_before);
    let p_after = parse_file(src_after.as_str());
    assert_eq!(p_before.errors(), &[]);
    assert_eq!(p_after.errors(), &[]);

    let (tree_b, smap_b) = lower_item_tree(&path, &p_before.syntax());
    let (tree_a, smap_a) = lower_item_tree(&path, &p_after.syntax());
    assert_eq!(tree_b, tree_a);

    let item = &tree_b.items[0];
    let decl_b = smap_b
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&p_before.syntax());
    let decl_a = smap_a
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&p_after.syntax());

    let (body_b, bmap_b) = lower_body(item.kind, &decl_b, false);
    let (body_a, bmap_a) = lower_body(item.kind, &decl_a, false);

    // Core Salsa backdating invariant: comment edit leaves Body 100% EQUAL, while BodySourceMap changes!
    assert_eq!(body_b, body_a);
    assert_ne!(bmap_b, bmap_a);

    // Verify markup whitespace rules on `TodoItem`:
    // `<label>` children must be: [Element(input), Text(" "), Insertion(todo.title)].
    let label_el = body_b
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("label"))
        .map(|(_, el)| el)
        .expect("label element");
    assert_eq!(label_el.children.len(), 3);
    assert!(matches!(label_el.children[0], MarkupChild::Element(_)));
    assert_eq!(label_el.children[1], MarkupChild::Text(String::from(" ")));
    assert!(matches!(label_el.children[2], MarkupChild::Insertion(_)));

    // Resolve names in `TodoItem`: ZERO diagnostics; Pending/Done/Failed/GaveUp are CaseWaiting!
    let scope = resolve_file_scope(
        &path,
        FileKind::Component,
        &tree_b,
        &[db_path.clone(), path.clone()],
        |p| if p == &db_path { Some(&db_exp) } else { None },
    );
    assert_eq!(scope.diagnostics, vec![]);

    let res = resolve_body(item.kind, FileKind::Component, &body_b, &scope);
    assert_eq!(
        res.diagnostics,
        vec![],
        "unexpected resolution errors: {}",
        res.dump()
    );

    let case_waiting_count = res
        .pat_resolutions
        .values()
        .filter(|r| matches!(r, Resolution::CaseWaiting))
        .count();
    assert_eq!(case_waiting_count, 5);

    let kinds = compute_body_kinds(item.kind, FileKind::Component, &body_b, &res);
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(kinds.inner.len(), 2);
    for k in kinds.inner.values() {
        assert_eq!(*k, BodyKind::Lifetime);
    }

    let full_dump = format!(
        "=== BODY ===\n{}=== RESOLUTION ===\n{}=== BODY KINDS ===\n{:?}\n",
        body_b.dump(),
        res.dump(),
        kinds
    );
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!("todo_item_hir_and_resolution", full_dump);
    });
}
