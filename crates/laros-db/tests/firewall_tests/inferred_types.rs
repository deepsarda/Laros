//! What runs `infer` of a declaration again, and what stops before it.

use laros_db::{ItemId, LarosDb, file_items, infer};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries};

fn prime_infer(db: &LarosDb, paths: &[&str]) {
    for &path in paths {
        let lf = db.laros_file(&fp(path)).expect("Laros file");
        for item in file_items(db, lf).all_items() {
            let _ = infer(db, ItemId::new(db, item.key.clone()));
        }
    }
}

/// Editing a function's body must re-run `infer` ONLY for that function — NEVER for its callers.
#[test]
fn editing_function_body_reruns_infer_only_for_that_function_not_callers() {
    let mut db = LarosDb::with_event_logging();
    let lib_path = "lib/math.lr";
    let caller_path = "lib/caller.lr";
    db.set_file(
        fp(lib_path),
        "function number double(number x) { return x * 2 }\n",
    );
    db.set_file(
        fp(caller_path),
        concat!(
            "import { double } from \"./math\"\n",
            "function number quad(number n) { return double(double(n)) }\n",
        ),
    );
    prime_infer(&db, &[lib_path, caller_path]);

    let keys = Keys::files(&db, &[lib_path, caller_path])
        .items(&db, lib_path)
        .items(&db, caller_path);
    forget_executed_queries(&db);

    db.set_file(
        fp(lib_path),
        "function number double(number x) { return x + x }\n",
    );
    prime_infer(&db, &[lib_path, caller_path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (lib_path, &["parse", "validate", "file_items_with_map"]),
            (
                "double",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_kinds",
                    "body_resolution",
                    "lowered_signature_body_pair",
                    "infer",
                ],
            ),
        ])
    );
}

/// Positive counterpart: editing a callee's signature MUST re-run `infer` for its caller.
#[test]
fn editing_callee_signature_reruns_infer_of_caller() {
    let mut db = LarosDb::with_event_logging();
    let lib_path = "lib/math.lr";
    let caller_path = "lib/caller.lr";
    db.set_file(
        fp(lib_path),
        "function number double(number x) { return x * 2 }\n",
    );
    db.set_file(
        fp(caller_path),
        concat!(
            "import { double } from \"./math\"\n",
            "function number quad(number n) { return double(double(n)) }\n",
        ),
    );
    prime_infer(&db, &[lib_path, caller_path]);

    let keys = Keys::files(&db, &[lib_path, caller_path])
        .items(&db, lib_path)
        .items(&db, caller_path);
    forget_executed_queries(&db);

    db.set_file(
        fp(lib_path),
        "function string double(number x) { return \"@{x}\" }\n",
    );
    prime_infer(&db, &[lib_path, caller_path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (lib_path, REPARSE),
            (lib_path, &["file_item_source_map"]),
            (
                "double",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_kinds",
                    "body_resolution",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                    "infer",
                ],
            ),
            ("quad", &["infer"]),
        ])
    );
}

/// Inserting comments and blank lines must backdate BEFORE `infer` — asserting the exact set
/// of executed queries.
#[test]
fn comment_and_whitespace_edit_backdates_before_infer() {
    let mut db = LarosDb::with_event_logging();
    let path = "lib/a.lr";
    db.set_file(
        fp(path),
        "function number add(number a, number b) { return a + b }\n",
    );
    prime_infer(&db, &[path]);

    let keys = Keys::files(&db, &[path]).items(&db, path);
    forget_executed_queries(&db);

    db.set_file(
        fp(path),
        concat!(
            "<!-- leading comment -->\n\n",
            "function number add(number a, number b) {\n",
            "  <!-- body comment -->\n",
            "  return a + b\n",
            "}\n",
        ),
    );
    prime_infer(&db, &[path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (path, REPARSE),
            (path, &["file_item_source_map"]),
            (
                "add",
                &[
                    "lowered_body_pair",
                    "body",
                    "lowered_signature_body_pair",
                    "signature_body",
                ],
            ),
        ])
    );
}

/// Adding a field to `record Todo` must NOT re-run `infer` of a function that only passes `Todo`
/// through without reading any fields of `Todo` (since `infer` never queries `type_decl(Todo)`).
#[test]
fn adding_field_to_record_does_not_rerun_infer_of_pass_through_function() {
    let mut db = LarosDb::with_event_logging();
    let todo_path = "lib/todo.lr";
    let pass_path = "lib/pass.lr";
    db.set_file(fp(todo_path), "record Todo { string id }\n");
    db.set_file(
        fp(pass_path),
        concat!(
            "import { Todo } from \"./todo\"\n",
            "function Todo forward(Todo todo) { return todo }\n",
        ),
    );
    prime_infer(&db, &[todo_path, pass_path]);

    let keys = Keys::files(&db, &[todo_path, pass_path])
        .items(&db, todo_path)
        .items(&db, pass_path);
    forget_executed_queries(&db);

    db.set_file(fp(todo_path), "record Todo { string id; boolean done }\n");
    prime_infer(&db, &[todo_path, pass_path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (todo_path, REPARSE),
            (
                todo_path,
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
                    "lowered_body_pair",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                ],
            ),
        ])
    );
}

/// Positive counterpart: adding a field to `record Todo` DOES re-run `infer` for a function that
/// reads a field of `Todo` (because its `infer` queries `type_decl(Todo)`).
#[test]
fn adding_field_to_record_reruns_infer_of_field_reading_function() {
    let mut db = LarosDb::with_event_logging();
    let todo_path = "lib/todo.lr";
    let reader_path = "lib/reader.lr";
    db.set_file(fp(todo_path), "record Todo { string id }\n");
    db.set_file(
        fp(reader_path),
        concat!(
            "import { Todo } from \"./todo\"\n",
            "function string readId(Todo todo) { return todo.id }\n",
        ),
    );
    prime_infer(&db, &[todo_path, reader_path]);

    let keys = Keys::files(&db, &[todo_path, reader_path])
        .items(&db, todo_path)
        .items(&db, reader_path);
    forget_executed_queries(&db);

    db.set_file(fp(todo_path), "record Todo { string id; boolean done }\n");
    prime_infer(&db, &[todo_path, reader_path]);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (todo_path, REPARSE),
            (
                todo_path,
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
                    "lowered_body_pair",
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                    "signature",
                    "type_decl",
                ],
            ),
            ("readId", &["infer"]),
        ])
    );
}
