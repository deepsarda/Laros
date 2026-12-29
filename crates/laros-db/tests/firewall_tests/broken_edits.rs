//! The rows of the spec's table of what an edit rebuilds (Compiler → The front end, the
//! `todo-item.component.lr` table) whose edit breaks the file: a stray `<` in a tag, and the
//! component's closing `}` deleted. Each asserts which queries run again, for which file or
//! item, and the one error the file then has.

use laros_db::{
    ItemId, LarosDb, body, body_resolution, file_exports, file_items, file_scope,
    file_scope_errors, front_end_diagnostics,
};
use laros_diagnostics::messages::S021;

use crate::{
    DB_TODOS_SRC, Keys, PAGE_SRC, REPARSE, Shown, TODO_ITEM_SRC, executed_queries, fp, nth_range,
    queries, shown,
};

const COMPONENT: &str = "routes/todos/todo-item.component.lr";
const PAGE: &str = "routes/todos/page.lr";

/// "A `<` typed in the middle of the `<li …>` line": `parse` runs and reports one error at the
/// stray `<`, and `body(TodoItem)` runs, "where the error node leaves an attribute with no name, so its
/// resolution and type checking too". `file_items` and `file_exports` come out equal, "so nothing outside
/// of `TodoItem` runs again": the page's scope isn't rebuilt. The diagnostic is what holds `TodoItem` back.
#[test]
fn a_stray_less_than_in_a_tag_reruns_the_body_and_its_resolution_and_nothing_outside_them() {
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
    // One line of the body changes: the `<li>` has an attribute with no name behind its first.
    let before = body_before.dump();
    let first = "attrs: [Attr { prefix: Class, name: Name(\"done\"), value: Value(Idx(1)) }";
    let lost = "Attr { prefix: Plain, name: Name(<missing>), value: Missing }";
    assert_eq!(before.matches(first).count(), 1, "{before}");
    let after = before.replace(first, &format!("{first}, {lost}"));
    assert_eq!(body(&db, todo_item).dump(), after);
    assert_eq!(body_resolution(&db, todo_item), resolution_before);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            (
                "TodoItem",
                &["lowered_body_pair", "body", "body_resolution"],
            ),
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

/// A record says only that something was lost, and an error inside a function is the body's. So neither a second
/// lost field nor a first error in a body changes an item, and nothing that reads the items runs again. The
/// first lost field does change one.
#[test]
fn another_field_lost_or_an_error_in_a_body_reruns_only_the_parse_and_the_items() {
    const PATH: &str = "lib/todo.lr";
    let source = concat!(
        "record Todo {\n  []string a\n  number n\n}\n",
        "impl Todo {\n  function void f() { g(1) }\n}\n",
        "function void g(number n) { }\n",
    );
    for (from, to, is_same) in [
        ("  []string a\n", "  []string a\n  []string b\n", true),
        ("g(1)", "g(1 2)", true),
        ("  []string a\n", "", false),
    ] {
        let mut db = LarosDb::with_event_logging();
        db.set_file(fp(PATH), source);
        let laros = |db: &LarosDb| db.laros_file(&fp(PATH)).expect("a Laros file");
        let items = file_items(&db, laros(&db));
        assert!(items.items[0].has_lost_part, "{:?}", items.items[0]);
        let exports = file_exports(&db, laros(&db));
        let scope = file_scope(&db, laros(&db));
        let keys = Keys::files(&db, &[PATH]);
        let _ = executed_queries(&db, &keys);

        db.set_file(fp(PATH), source.replacen(from, to, 1));
        assert_eq!(file_items(&db, laros(&db)) == items, is_same, "{to:?}");
        assert_eq!(file_exports(&db, laros(&db)), exports, "{to:?}");
        assert_eq!(file_scope(&db, laros(&db)), scope, "{to:?}");
        let mut expected = REPARSE.to_vec();
        if !is_same {
            expected.extend(["file_exports", "file_scope_with_errors"]);
        }
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[(PATH, &expected)]),
            "{to:?}"
        );
    }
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
            at: (
                String::from(COMPONENT),
                Some(component_brace.start..component_brace.start + 1),
            ),
            text: Some(String::from("{")),
            edit: None,
            ..Shown::saying(S021::Brace {})
        }]
    );
}
