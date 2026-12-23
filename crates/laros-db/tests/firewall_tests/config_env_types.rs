//! A `config`'s values are its block body's and its `env` entries' types its signature body's
//! (Compiler → 10. The front end → Bodies, "What becomes a body", the row `config`), so an edit
//! of a value resolves no type again, and an edit of a type resolves no value again.

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, SourceFile, file_items, front_end_diagnostics};
use laros_diagnostics::Code;
use laros_hir::ItemKey;

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "app.config.lr";

/// Values and `env` entries inside a setting and outside one, with one type that names nothing.
const SRC: &str = concat!(
    "config {\n",
    "  retries: 3\n",
    "  db {\n",
    "    env { string url = \"a\"; Ordr key }\n",
    "    pool: 10\n",
    "  }\n",
    "  env { public string appUrl = \"b\" }\n",
    "}\n",
);

/// The database with `SRC` as the project's config, its one error read once, and the config's
/// key named `config`.
fn read_once() -> (LarosDb, SourceFile, Keys) {
    let mut db = LarosDb::with_event_logging();
    let path: FilePath = fp(PATH);
    let file = db.set_file(path, SRC);
    assert_eq!(errors(&db, file), [no_type_ordr(SRC)]);
    let config: ItemKey = file_items(&db, file.laros(&db).expect("a Laros file")).items[0]
        .key
        .clone();
    let keys = Keys::files(&db, &[PATH]).item(ItemId::new(&db, config), "config");
    forget_executed_queries(&db);
    (db, file, keys)
}

fn errors(db: &LarosDb, file: SourceFile) -> Vec<Shown> {
    shown(
        db,
        &front_end_diagnostics(db, file.laros(db).expect("a Laros file")),
    )
}

/// "no type named Ordr is declared or imported", at the one `Ordr` of `src`.
fn no_type_ordr(src: &str) -> Shown {
    Shown {
        code: Code::F034,
        at: (String::from(PATH), Some(nth_range(src, "Ordr", 0))),
        text: Some(String::from("Ordr")),
        message: String::from("no type named Ordr is declared or imported"),
        fix: String::from("Check the spelling, or import it: import { Ordr } from \"…\"."),
        edit: None,
    }
}

/// A setting's value, an `env` default inside a setting and one outside: the block body changes
/// and is resolved again. The signature body comes out equal, even where the edit moved the
/// types below it (the first two), so its types aren't resolved again, and the error of the one
/// that names nothing stands at its new place.
#[test]
fn an_edit_of_a_settings_value_or_an_env_default_resolves_no_type_again() {
    let moved: &[&str] = &["lowered_signature_body_pair", "signature_body"];
    let in_place: &[&str] = &["lowered_signature_body_pair"];
    let edits: [(&str, &str, &str, &[&str]); 3] = [
        ("a setting's value", "retries: 3", "retries: 30", moved),
        (
            "a default inside a setting",
            "url = \"a\"",
            "url = \"aa\"",
            moved,
        ),
        (
            "a default below every type",
            "appUrl = \"b\"",
            "appUrl = \"bb\"",
            in_place,
        ),
    ];
    for (what, from, to, signature) in edits {
        let (mut db, file, keys) = read_once();
        let edited = SRC.replace(from, to);
        assert_ne!(edited, SRC, "{what}");
        db.set_file(fp(PATH), edited.as_str());
        let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[
                (PATH, REPARSE),
                (
                    PATH,
                    &["validate", "file_item_source_map", "front_end_diagnostics"],
                ),
                ("config", &["lowered_body_pair", "body", "body_resolution"]),
                ("config", signature),
            ]),
            "{what}"
        );
        assert_eq!(shown(&db, &found), [no_type_ordr(&edited)], "{what}");
    }
}

/// A new setting, above every type: its name is in the item tree, so the file's items change,
/// and its value in the block body. The signature body holds neither, so it comes out equal.
#[test]
fn a_setting_added_resolves_no_type_again() {
    let (mut db, file, keys) = read_once();
    let edited = SRC.replace("  retries: 3\n", "  retries: 3\n  name: \"Bills\"\n");
    db.set_file(fp(PATH), edited.as_str());
    let found = front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (
                PATH,
                &[
                    "validate",
                    "file_item_source_map",
                    "file_scope",
                    "front_end_diagnostics",
                ],
            ),
            ("config", &["lowered_body_pair", "body", "body_resolution"]),
            ("config", &["lowered_signature_body_pair", "signature_body"]),
        ])
    );
    assert_eq!(shown(&db, &found), [no_type_ordr(&edited)]);
}

/// An entry's type named right: the signature body changes and is resolved again, so its error
/// is gone, and no value is resolved again, though the longer type moved those below it.
#[test]
fn an_edit_of_an_env_entrys_type_resolves_no_value_again() {
    let (mut db, file, keys) = read_once();
    db.set_file(fp(PATH), SRC.replace("Ordr key", "string key"));
    assert_eq!(errors(&db, file), []);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (
                PATH,
                &[
                    "validate",
                    "file_item_source_map",
                    "file_scope",
                    "front_end_diagnostics",
                ],
            ),
            ("config", &["lowered_body_pair", "body"]),
            (
                "config",
                &[
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                ],
            ),
        ])
    );
}
