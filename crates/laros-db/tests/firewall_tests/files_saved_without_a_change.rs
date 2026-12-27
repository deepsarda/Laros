//! "A text equal to the one already set sets nothing", as when "an editor" saves "a file unchanged" (Compiler →
//! Incremental builds and the 50 ms target → Applying changes, rule 2).

use laros_db::{LarosDb, SourceFile, front_end_diagnostics};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const PATH: &str = "lib/half.lr";

#[test]
fn a_file_saved_without_a_change_runs_no_query_and_one_with_another_text_does() {
    let text_with = |by: u32| format!("function number half(number n) {{ return n / {by} }}\n");
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), text_with(2));
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    let check = |db: &LarosDb, file: SourceFile| {
        let laros = file.laros(db).expect("a Laros file");
        assert_eq!(front_end_diagnostics(db, laros).to_vec(), []);
    };
    check(&db, file);
    forget_executed_queries(&db);

    assert_eq!(db.set_file(fp(PATH), text_with(2)), file);
    check(&db, file);
    assert_eq!(executed_queries(&db, &keys), []);

    assert_eq!(db.set_file(fp(PATH), text_with(3)), file);
    assert_eq!(*file.text(&db), *text_with(3));
    check(&db, file);
    // The file is read again, then the block that changed, and the file's errors, which are made from both. No
    // scope and no signature is.
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (
                PATH,
                &[
                    "parse",
                    "validate",
                    "file_items_with_map",
                    "front_end_diagnostics"
                ]
            ),
            (
                "half",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_resolution",
                    "lowered_signature_body_pair"
                ]
            ),
        ])
    );
}
