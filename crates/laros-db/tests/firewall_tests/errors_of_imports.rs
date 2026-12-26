//! A file's names and the errors of its imports are two answers. "An import that fails still declares
//! its name, of type `Unknown`" (Compiler → 10. The front end → Name resolution → Imports, item 1), so
//! what the error says changes no name. And "an edit stops at the first result that comes out equal"
//! (Compiler → 9. Incremental builds and the 50 ms target). So an edit that changes the text of an
//! import's error alone resolves no body again, and one that changes a name resolves those of the file.

use laros_db::{ItemId, LarosDb, body_resolution, file_items, file_scope, front_end_diagnostics};
use laros_diagnostics::{
    Message, NoteId,
    messages::{F002, F028},
};

use crate::{
    Keys, REPARSE, SCOPE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries,
    shown,
};

const LIB: &str = "lib/b.lr";
const READER: &str = "lib/a.lr";
/// The path of the import that names no file, and a file with a name near it.
const NOWHERE: &str = "lib/cat.lr";
const NEAR: &str = "lib/cats.lr";

const LIB_TEXT: &str = concat!(
    "function number one() { return 1 }\n",
    "function number two() { return 2 }\n",
);
/// `rate` and `far` have an error at their import, and `f` uses them beside `two`.
const READER_TEXT: &str = concat!(
    "import { rate, two } from \"./b\"\n",
    "import { far } from \"./cat\"\n",
    "function number f() { return two() + rate() + far() }\n",
    "function number g() { return 3 }\n",
);

/// The error `message` at `written`, the first time the reader has it.
fn error(written: &str, message: impl Into<Message>) -> Shown {
    Shown {
        at: (
            String::from(READER),
            Some(nth_range(READER_TEXT, written, 0)),
        ),
        text: Some(String::from(written)),
        ..Shown::saying(message)
    }
}

/// The error at an import's name that `lib/b.lr`, which shares `names`, doesn't declare.
fn declares_no(name: &str, names: &[&str]) -> Shown {
    let file = "lib/b.lr";
    let names = NoteId::Names.with(names.iter().copied());
    error(name, F028::OtherNames { name, file, names })
}

/// The error at the path that names no file.
fn no_file() -> Shown {
    let (found, file) = ("./cat", NOWHERE);
    error("\"./cat\"", F002::Unknown { found, file })
}

/// The errors of the two files as they are at first.
fn at_first() -> [Shown; 2] {
    [declares_no("rate", &["one", "two"]), no_file()]
}

fn errors(db: &LarosDb) -> Vec<Shown> {
    let file = db.laros_file(&fp(READER)).expect("a Laros file");
    shown(db, &front_end_diagnostics(db, file))
}

/// The two files, whose errors were read once: the reader's two imports have one each, and no use of
/// their names has another.
fn read_once() -> (LarosDb, Keys) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(LIB), LIB_TEXT);
    db.set_file(fp(READER), READER_TEXT);
    assert_eq!(errors(&db), at_first());
    let keys = Keys::files(&db, &[LIB, READER])
        .path(&db, NOWHERE)
        .items(&db, READER);
    forget_executed_queries(&db);
    (db, keys)
}

#[test]
fn an_edit_that_changes_an_import_errors_text_alone_resolves_no_body_again() {
    // Another function of the file, which the error lists.
    let (mut db, keys) = read_once();
    let reader = db.laros_file(&fp(READER)).expect("a Laros file");
    let names = file_scope(&db, reader);
    db.set_file(
        fp(LIB),
        format!("{LIB_TEXT}function number three() {{ return 3 }}\n"),
    );
    let lists_three = declares_no("rate", &["one", "two", "three"]);
    assert_eq!(errors(&db), [lists_three, no_file()]);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (LIB, REPARSE),
            (LIB, &["file_exports"]),
            (READER, SCOPE),
            (READER, &["front_end_diagnostics"]),
        ])
    );
    assert_eq!(file_scope(&db, reader), names);

    // Another file, whose name is near the path of the error. "Each `file_at(path)` that some query asked
    // for runs again and comes out equal": the imports asked for two, and the bodies for their own file.
    let (mut db, keys) = read_once();
    let reader = db.laros_file(&fp(READER)).expect("a Laros file");
    let names = file_scope(&db, reader);
    db.set_file(fp(NEAR), "function number far() { return 1 }\n");
    let holds_cats = F002::Near {
        found: "./cat",
        near: "./cats",
    };
    let path = nth_range(READER_TEXT, "\"./cat\"", 0);
    let holds_cats = Shown {
        edit: Some((vec![format!("replace {path:?} with \"./cats\"")], false)),
        ..error("\"./cat\"", holds_cats)
    };
    let [lists_two, _] = at_first();
    assert_eq!(errors(&db), [lists_two, holds_cats]);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (LIB, &["file_at"]),
            (NOWHERE, &["file_at"]),
            (READER, &["file_at"]),
            (READER, SCOPE),
            (READER, &["front_end_diagnostics"]),
        ])
    );
    assert_eq!(file_scope(&db, reader), names);
}

/// `two` is there no more, so what the file's names mean has changed, and each body reads them. Named
/// back, it's found again.
#[test]
fn an_edit_that_changes_a_name_a_body_uses_resolves_the_bodies_of_the_file_again() {
    let (mut db, keys) = read_once();
    let reader = db.laros_file(&fp(READER)).expect("a Laros file");
    let f = |db: &LarosDb| {
        let key = file_items(db, reader).items[0].key.clone();
        body_resolution(db, ItemId::new(db, key))
    };
    let (names, resolved) = (file_scope(&db, reader), f(&db));
    let ran = queries(&[
        (LIB, REPARSE),
        (LIB, &["file_exports"]),
        (READER, SCOPE),
        (READER, &["front_end_diagnostics"]),
        ("f", &["body_resolution", "signature_resolution"]),
        ("g", &["body_resolution", "signature_resolution"]),
    ]);

    db.set_file(fp(LIB), LIB_TEXT.replace("two", "owt"));
    assert_eq!(
        errors(&db),
        [
            declares_no("rate", &["one", "owt"]),
            declares_no("two", &["one", "owt"]),
            no_file(),
        ]
    );
    assert_eq!(executed_queries(&db, &keys), ran);
    assert_ne!(file_scope(&db, reader), names);
    assert_ne!(f(&db), resolved);

    forget_executed_queries(&db);
    db.set_file(fp(LIB), LIB_TEXT);
    assert_eq!(errors(&db), at_first());
    assert_eq!(executed_queries(&db, &keys), ran);
    assert_eq!(file_scope(&db, reader), names);
    assert_eq!(f(&db), resolved);
}
