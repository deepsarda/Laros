//! What runs the queries about declared types again, `signature`, `type_decl`, `impls_of`, `inhabited` and
//! `decl_checks`, and what stops before them.

use laros_db::{
    ItemId, LarosDb, TypeDefKeyId, decl_checks, file_items, impls_of, inhabited, signature,
    type_decl,
};
use laros_types::TypeDefId;

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries};

fn prime_all_decl_queries(db: &LarosDb, paths: &[&str]) {
    for &path in paths {
        let lf = db.laros_file(&fp(path)).expect("Laros file");
        for item in file_items(db, lf).all_items() {
            let id = ItemId::new(db, item.key.clone());
            let _ = signature(db, id);
            let _ = type_decl(db, id);
            let _ = decl_checks(db, id);
            if item.key.kind.is_type() {
                let def = TypeDefKeyId::new(db, TypeDefId::Item(item.key.clone()));
                let _ = impls_of(db, def);
                let _ = inhabited(db, def);
            }
        }
    }
}

/// Adding a field to `record Todo` re-runs `type_decl(Todo)`, `inhabited(type:Todo)`, and
/// `decl_checks(Todo)`, while `signature(useTodo)` (a function taking `Todo` in another file)
/// and `decl_checks(useTodo)` MUST backdate and NOT re-run!
#[test]
fn adding_a_field_to_a_record_does_not_rerun_callers_signature_or_decl_checks() {
    let mut db = LarosDb::with_event_logging();
    let todos_path = "lib/todos.lr";
    let caller_path = "lib/caller.lr";
    let todos_v1 = "record Todo { string id; string title }\n";
    let caller_src = concat!(
        "import { Todo } from \"./todos\"\n",
        "function Todo echoTodo(Todo t) { return t }\n",
    );

    db.set_file(fp(todos_path), todos_v1);
    db.set_file(fp(caller_path), caller_src);
    prime_all_decl_queries(&db, &[todos_path, caller_path]);

    let keys = Keys::files(&db, &[todos_path, caller_path])
        .items(&db, todos_path)
        .items(&db, caller_path);
    forget_executed_queries(&db);

    let todos_v2 = "record Todo { string id; string title; boolean done }\n";
    db.set_file(fp(todos_path), todos_v2);
    prime_all_decl_queries(&db, &[todos_path, caller_path]);

    let ran = executed_queries(&db, &keys);
    assert_eq!(
        ran,
        queries(&[
            (todos_path, REPARSE),
            (
                todos_path,
                &[
                    "file_exports",
                    "file_item_source_map",
                    "file_scope_with_errors",
                ],
            ),
            (
                "Todo",
                &[
                    "item",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                    "type_decl",
                    "decl_checks",
                ],
            ),
            ("type:Todo", &["impls_of", "inhabited"]),
        ])
    );
    assert!(!ran.iter().any(|(_, k)| k == "echoTodo"));
}

/// Inserting comments and blank lines must backdate BEFORE `signature`, `type_decl`, `impls_of`,
/// `inhabited`, and `decl_checks` — asserting the exact set of executed queries.
#[test]
fn comment_and_whitespace_edit_backdates_before_every_query_about_declared_types() {
    let mut db = LarosDb::with_event_logging();
    let path = "lib/todos.lr";
    let v1 = concat!(
        "record Todo { string id }\n",
        "impl Todo {\n",
        "  function string label() { return self.id }\n",
        "}\n",
        "function Todo same(Todo t) { return t }\n",
    );
    db.set_file(fp(path), v1);
    prime_all_decl_queries(&db, &[path]);

    let keys = Keys::files(&db, &[path]).items(&db, path);
    forget_executed_queries(&db);

    let v2 = concat!(
        "<!-- header comment -->\n\n",
        "record Todo {\n  <!-- field comment -->\n  string id\n}\n\n",
        "impl Todo {\n",
        "  function string label() {\n    <!-- body comment -->\n    return self.id\n  }\n",
        "}\n\n",
        "function Todo same(Todo t) {\n  return t\n}\n",
    );
    db.set_file(fp(path), v2);
    prime_all_decl_queries(&db, &[path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (path, REPARSE),
            (path, &["file_item_source_map"]),
            ("Todo", &["lowered_signature_body_pair", "signature_body"]),
            (
                "impl Todo",
                &["lowered_signature_body_pair", "signature_body"],
            ),
            ("label", &["lowered_signature_body_pair", "signature_body"]),
            ("same", &["lowered_signature_body_pair", "signature_body"]),
        ])
    );
}

/// Editing a function body must NOT re-run `signature` or `decl_checks`.
#[test]
fn editing_a_function_body_does_not_rerun_signature_or_decl_checks() {
    let mut db = LarosDb::with_event_logging();
    let path = "lib/math.lr";
    let v1 = "function number compute(number x) { return x + 1 }\n";
    db.set_file(fp(path), v1);
    prime_all_decl_queries(&db, &[path]);

    let keys = Keys::files(&db, &[path]).items(&db, path);
    forget_executed_queries(&db);

    let v2 = "function number compute(number x) { return x * 2 + 10 }\n";
    db.set_file(fp(path), v2);
    prime_all_decl_queries(&db, &[path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (path, REPARSE),
            (path, &["file_item_source_map"]),
            ("compute", &["lowered_signature_body_pair"]),
        ])
    );
}

/// Editing `record A { string x }` -> `record A { number x }` re-runs `inhabited(type:A)`,
/// which backdates to `TRUE`, so `inhabited(type:B)` and `decl_checks(B)` in another file
/// holding `A` MUST NOT re-run.
#[test]
fn editing_record_field_type_backdates_cross_file_inhabited_and_decl_checks() {
    let mut db = LarosDb::with_event_logging();
    let a_path = "lib/a.lr";
    let b_path = "lib/b.lr";
    db.set_file(fp(a_path), "record A { string x }\n");
    db.set_file(fp(b_path), "import { A } from \"./a\"\nrecord B { A a }\n");
    prime_all_decl_queries(&db, &[a_path, b_path]);

    let keys = Keys::files(&db, &[a_path, b_path])
        .items(&db, a_path)
        .items(&db, b_path);
    forget_executed_queries(&db);

    db.set_file(fp(a_path), "record A { number x }\n");
    prime_all_decl_queries(&db, &[a_path, b_path]);

    let ran = executed_queries(&db, &keys);
    assert_eq!(
        ran,
        queries(&[
            (a_path, &["parse", "validate", "file_items_with_map"]),
            (
                "A",
                &[
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                    "type_decl",
                    "decl_checks",
                ],
            ),
            ("type:A", &["inhabited"]),
        ])
    );
    assert!(!ran.iter().any(|(_, k)| k == "B" || k == "type:B"));
}

/// Editing a record field in `lib/m.lr` must NOT invalidate `signature` or `decl_checks` of a
/// function in `lib/a.lr` referencing `m.Todo` via namespace import.
#[test]
fn editing_record_field_does_not_invalidate_namespace_importer_signature() {
    let mut db = LarosDb::with_event_logging();
    let m_path = "lib/m.lr";
    let a_path = "lib/a.lr";
    db.set_file(fp(m_path), "record Todo { string id }\n");
    db.set_file(
        fp(a_path),
        concat!(
            "import * as m from \"./m\"\n",
            "function m.Todo echo(m.Todo t) { return t }\n",
        ),
    );
    prime_all_decl_queries(&db, &[m_path, a_path]);

    let keys = Keys::files(&db, &[m_path, a_path])
        .items(&db, m_path)
        .items(&db, a_path);
    forget_executed_queries(&db);

    db.set_file(fp(m_path), "record Todo { string id; boolean done }\n");
    prime_all_decl_queries(&db, &[m_path, a_path]);

    let ran = executed_queries(&db, &keys);
    assert_eq!(
        ran,
        queries(&[
            (m_path, REPARSE),
            (
                m_path,
                &[
                    "file_exports",
                    "file_item_source_map",
                    "file_scope_with_errors",
                ],
            ),
            (
                "Todo",
                &[
                    "item",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                    "type_decl",
                    "decl_checks",
                ],
            ),
            ("type:Todo", &["impls_of", "inhabited"]),
        ])
    );
    assert!(!ran.iter().any(|(_, k)| k == "echo"));
}
