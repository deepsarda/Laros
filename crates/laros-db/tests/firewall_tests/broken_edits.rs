//! The rows of the spec's table of what an edit rebuilds (Compiler → The front end, the
//! `todo-item.component.lr` table) whose edit breaks the file: a stray `<` in a tag, and the
//! component's closing `}` deleted. Each asserts which queries run again, for which file or
//! item, and the one error the file then has.

use laros_db::{
    ItemId, LarosDb, body, body_resolution, file_exports, file_items, file_scope,
    file_scope_errors, front_end_diagnostics,
};
use laros_diagnostics::Code;

use crate::{
    DB_TODOS_SRC, Keys, PAGE_SRC, REPARSE, Shown, TODO_ITEM_SRC, executed_queries, fp, nth_range,
    queries, shown,
};

const COMPONENT: &str = "routes/todos/todo-item.component.lr";
const PAGE: &str = "routes/todos/page.lr";

/// "A `<` typed in the middle of the `<li …>` line": `parse` runs and reports one error at the
/// stray `<`, and `body(TodoItem)` runs and comes out equal, since the error node stands among
/// the tag's attributes, where a body keeps nothing. So `file_items` and `file_exports` come
/// out equal, the page's scope isn't rebuilt, and `TodoItem`'s resolution doesn't run again;
/// the diagnostic is what holds `TodoItem` back.
#[test]
fn a_stray_less_than_in_a_tag_reruns_the_body_which_comes_out_equal() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("db/todos.lr"), DB_TODOS_SRC);
    let component = db.set_file(fp(COMPONENT), TODO_ITEM_SRC);
    let page = db.set_file(fp(PAGE), PAGE_SRC);
    let laros = |db: &LarosDb, file: laros_db::SourceFile| file.laros(db).expect("a Laros file");

    let key = file_items(&db, laros(&db, component)).items[0].key.clone();
    let todo_item = ItemId::new(&db, key.clone());
    let exports = file_exports(&db, laros(&db, component));
    let _ = file_scope(&db, laros(&db, page));
    let body_before = body(&db, todo_item);
    let resolution_before = body_resolution(&db, todo_item);
    assert_eq!(resolution_before.diagnostics, vec![]);
    let keys = Keys::files(&db, &[COMPONENT, PAGE, "db/todos.lr"]).item(todo_item, "TodoItem");
    let _ = executed_queries(&db, &keys);

    let broken = TODO_ITEM_SRC.replace(
        "<li class:done=@{todo.done}>",
        "<li class:done=@{todo.done} <>",
    );
    db.set_file(fp(COMPONENT), broken.as_str());
    let todo_item = ItemId::new(&db, key);
    assert_eq!(file_exports(&db, laros(&db, component)), exports);
    let _ = file_scope(&db, laros(&db, page));
    assert_eq!(body(&db, todo_item), body_before);
    assert_eq!(body_resolution(&db, todo_item), resolution_before);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            ("TodoItem", &["lowered_body_pair", "body"]),
        ])
    );

    // The one error, at the stray `<`. The table names no wording for it, so its code and
    // place are pinned.
    let diagnostics = shown(&db, &front_end_diagnostics(&db, laros(&db, component)));
    let stray = nth_range(&broken, "<>", 0);
    assert_eq!(
        diagnostics
            .iter()
            .map(|d| (d.at.clone(), d.text.clone()))
            .collect::<Vec<_>>(),
        [(
            (String::from(COMPONENT), Some(stray.start..stray.start + 1)),
            Some(String::from("<")),
        )],
        "{diagnostics:#?}"
    );
}

/// "The `}` that closes the component deleted": `parse` runs, with its second parse ending the
/// component where the first did, so `file_items` runs and comes out equal and nothing after
/// it runs again. The file has one error, at the component's `{`.
#[test]
fn deleting_the_components_closing_brace_reruns_only_the_parse_and_the_items() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("db/todos.lr"), DB_TODOS_SRC);
    let component = db.set_file(fp(COMPONENT), TODO_ITEM_SRC);
    let page = db.set_file(fp(PAGE), PAGE_SRC);
    let laros = |db: &LarosDb, file: laros_db::SourceFile| file.laros(db).expect("a Laros file");

    let items = file_items(&db, laros(&db, component));
    let exports = file_exports(&db, laros(&db, component));
    let scope = file_scope(&db, laros(&db, page));
    let scope_errors = file_scope_errors(&db, laros(&db, page));
    assert_eq!(scope_errors.as_ref(), &[]);
    let keys = Keys::files(&db, &[COMPONENT, PAGE, "db/todos.lr"]);
    let _ = executed_queries(&db, &keys);

    let unclosed = TODO_ITEM_SRC
        .strip_suffix("}\n")
        .expect("the component closes on the last line");
    db.set_file(fp(COMPONENT), unclosed);
    assert_eq!(file_items(&db, laros(&db, component)), items);
    assert_eq!(file_exports(&db, laros(&db, component)), exports);
    assert_eq!(file_scope(&db, laros(&db, page)), scope);
    assert_eq!(file_scope_errors(&db, laros(&db, page)), scope_errors);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(COMPONENT, REPARSE)])
    );

    let component_brace = nth_range(unclosed, "{\n", 0);
    assert_eq!(
        shown(&db, &front_end_diagnostics(&db, laros(&db, component))),
        [Shown {
            code: Code::S021,
            at: (
                String::from(COMPONENT),
                Some(component_brace.start..component_brace.start + 1),
            ),
            text: Some(String::from("{")),
            message: String::from("this `{` is never closed"),
            fix: String::from("Close it with `}` where its block ends."),
            edit: None,
        }]
    );
}
