//! A name error that another file settles goes away with an edit of that other file, and comes
//! back when the edit is undone: what a `db/` file, a file brought in with `import * as`, the
//! config's `env` block or an imported union declares (Language specification → Modules →
//! Imports; Compiler → 10. The front end → Queries, and what an edit rebuilds). The file with the
//! name in it never changes, so its errors are right only while every query between the two files
//! says that its answer changed. And each says nothing when it didn't: "an answer that comes out
//! equal stops the rebuild".

use laros_db::{ItemId, LarosDb, body_kinds, body_resolution, file_items, front_end_diagnostics};
use laros_diagnostics::{
    Message, NoteId,
    messages::{F007, F028, F034, F043, F046},
    words::Place,
};

use crate::{
    CONFIG, Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range,
    queries, row_says, shown,
};

/// A file with a name another file settles, that other file, and an edit of it.
struct Edited<'a> {
    /// The path and text of the file with the name in it, which never changes.
    reader: (&'a str, &'a str),
    /// The path of the file the edit is of.
    other: &'a str,
    /// Its text before the edit, or `None` for a file the edit adds.
    from: Option<&'a str>,
    to: &'a str,
}

type Ran<'a> = &'a [(&'a str, &'a [&'a str])];

impl Edited<'_> {
    /// The database before the edit, with the reader's errors read once.
    fn before(&self) -> LarosDb {
        let mut db = LarosDb::with_event_logging();
        db.set_file(fp(self.reader.0), self.reader.1);
        if let Some(text) = self.from {
            db.set_file(fp(self.other), text);
        }
        db
    }

    /// The names of what runs: both files, `db/`, the config file, and each declaration of the
    /// two files.
    fn keys(&self, db: &LarosDb) -> Keys {
        let mut paths = vec![self.reader.0, self.other];
        if self.other != CONFIG {
            paths.push(CONFIG);
        }
        let mut keys = Keys::files(db, &paths).folder(db, "db");
        for path in [self.reader.0, self.other] {
            if path != CONFIG && db.source_file(&fp(path)).is_some() {
                keys = keys.items(db, path);
            }
        }
        keys
    }

    /// The reader's errors as `db` has them now.
    fn errors(&self, db: &LarosDb) -> Vec<Shown> {
        let file = db.laros_file(&fp(self.reader.0)).expect("a Laros file");
        shown(db, &front_end_diagnostics(db, file))
    }

    /// The error that says `message` at the one `name` of the reader.
    fn error(&self, message: impl Into<Message>, name: &str) -> Shown {
        let (path, src) = self.reader;
        Shown {
            at: (String::from(path), Some(nth_range(src, name, 0))),
            text: Some(String::from(name)),
            ..Shown::saying(message)
        }
    }

    /// [`error`](Self::error), where the name that's meant is `near`, which the edit writes.
    fn error_near(&self, message: impl Into<Message>, name: &str, near: &str) -> Shown {
        let at = nth_range(self.reader.1, name, 0);
        Shown {
            edit: Some((vec![format!("replace {at:?} with {near}")], false)),
            ..self.error(message, name)
        }
    }

    /// The reader's errors are `before`, then `after` once the edit is made, and `before` again
    /// once it's undone. Between the first two exactly `ran` runs.
    #[track_caller]
    fn assert_errors(&self, before: &[Shown], after: &[Shown], ran: Ran<'_>) {
        let mut db = self.before();
        assert_eq!(self.errors(&db), before, "before the edit");
        forget_executed_queries(&db);

        db.set_file(fp(self.other), self.to);
        let file = db.laros_file(&fp(self.reader.0)).expect("a Laros file");
        let found = front_end_diagnostics(&db, file);
        assert_eq!(executed_queries(&db, &self.keys(&db)), queries(ran));
        assert_eq!(shown(&db, &found), after, "after the edit");

        match self.from {
            Some(text) => {
                db.set_file(fp(self.other), text);
            }
            None => assert!(db.remove_file(&fp(self.other))),
        }
        assert_eq!(self.errors(&db), before, "the edit undone");
    }
}

const SERVER: &str = "lib/a.server.lr";
const READER: &str = "lib/a.lr";
const OTHER: &str = "lib/b.lr";

/// A function of a database file that isn't there, and the file added. What the modules hold
/// changes, so the one body that names `db` is resolved again, and nothing is resolved in `g`.
#[test]
fn a_missing_database_file_is_no_error_once_the_file_is_added() {
    let edited = Edited {
        reader: (
            SERVER,
            "function void f() { db.users.find() }\nfunction void g() { }\n",
        ),
        other: "db/users.lr",
        from: None,
        to: "@reads\nfunction number find() { return 1 }\n",
    };
    let missing = edited.error(F043::NoFiles { name: "users" }, "users");
    edited.assert_errors(
        &[missing],
        &[],
        &[
            // The list of files is another one, so each path looked up in it is again.
            (SERVER, &["file_at"]),
            (CONFIG, &["file_at"]),
            ("db/", &["files_in"]),
            ("", &["content_files", "env_names", "project_modules"]),
            ("db/users.lr", &["file_at"]),
            ("db/users.lr", REPARSE),
            ("f", &["body_resolution"]),
            (SERVER, &["front_end_diagnostics"]),
        ],
    );
}

/// `db` still holds `users`, and the functions of `users` change.
#[test]
fn a_function_a_database_file_lacks_is_no_error_once_it_declares_it() {
    let edited = Edited {
        reader: (
            SERVER,
            "function void f() { db.users.find() }\nfunction void g() { }\n",
        ),
        other: "db/users.lr",
        from: Some("@reads\nfunction number other() { return 1 }\n"),
        to: "@reads\nfunction number find() { return 1 }\n",
    };
    let missing = edited.error(
        F028::OtherNames {
            file: "db/users.lr",
            name: "find",
            names: NoteId::Names.with(["other"]),
        },
        "find",
    );
    edited.assert_errors(
        &[missing],
        &[],
        &[
            ("db/users.lr", REPARSE),
            ("", &["project_modules"]),
            ("f", &["body_resolution"]),
            (SERVER, &["front_end_diagnostics"]),
        ],
    );
}

/// The import itself is the same: `b` names the file, whatever the file shares.
#[test]
fn a_name_a_file_brought_in_whole_lacks_is_no_error_once_it_declares_it() {
    let edited = Edited {
        reader: (
            READER,
            concat!(
                "import * as b from \"./b\"\n",
                "function void f() { b.find() }\n",
                "function void g() { }\n",
            ),
        ),
        other: OTHER,
        from: Some("function void other() { }\n"),
        to: "function void find() { }\n",
    };
    let missing = edited.error(
        F028::OtherNames {
            file: "lib/b.lr",
            name: "find",
            names: NoteId::Names.with(["other"]),
        },
        "find",
    );
    edited.assert_errors(
        &[missing],
        &[],
        &[
            (OTHER, &["file_exports"]),
            (OTHER, REPARSE),
            (READER, &["file_scope_with_errors", "front_end_diagnostics"]),
            ("f", &["body_resolution"]),
        ],
    );
}

#[test]
fn a_name_env_lacks_is_no_error_once_the_config_declares_it() {
    let edited = Edited {
        reader: (
            SERVER,
            "function void f() { log.info(env.KEY) }\nfunction void g() { }\n",
        ),
        other: CONFIG,
        from: Some("config { env { string OTHER } }\n"),
        to: "config { env { string OTHER; string KEY } }\n",
    };
    let unknown = F046::Unknown {
        name: "KEY",
        line: "@masked string KEY",
    };
    let missing = edited.error(unknown, "KEY");
    edited.assert_errors(
        &[missing],
        &[],
        &[
            (CONFIG, REPARSE),
            ("", &["env_names", "project_modules"]),
            ("f", &["body_resolution"]),
            (SERVER, &["front_end_diagnostics"]),
        ],
    );
}

/// "The cases of a union your file declares or imports are yours too" (Modules → Replaced
/// JavaScript built-ins, rule 2), so `Date` is the union's case as soon as it has one. What the
/// file shares is the same union, so the import and the file's scope never hear of it.
#[test]
fn a_replaced_javascript_name_is_no_error_once_an_imported_union_has_a_case_of_it() {
    let edited = Edited {
        reader: (
            READER,
            concat!(
                "import { U } from \"./b\"\n",
                "function U f() { return Date }\n",
                "function void g() { }\n",
            ),
        ),
        other: OTHER,
        from: Some("union U = Fine | Slow\n"),
        to: "union U = Fine | Date\n",
    };
    let replaced = edited.error(row_says("Date", Place::Name), "Date");
    edited.assert_errors(
        &[replaced],
        &[],
        &[
            (OTHER, REPARSE),
            (OTHER, &["file_exports"]),
            ("U", &["union_cases"]),
            (READER, &["own_cases", "front_end_diagnostics"]),
            ("f", &["body_resolution"]),
        ],
    );
}

/// The same through `signature_resolution`: the error of a type a signature writes, which says
/// what the file has by that name, and of a default.
#[test]
fn an_error_of_a_signature_follows_what_a_file_brought_in_whole_declares() {
    let edited = Edited {
        reader: (
            READER,
            concat!(
                "import * as b from \"./b\"\n",
                "function void f(b.Todo t, number n = b.least()) { }\n",
                "function void g() { }\n",
            ),
        ),
        other: OTHER,
        from: Some("function void other() { }\n"),
        to: "record Todo { string id }\nfunction number least() { return 1 }\n",
    };
    edited.assert_errors(
        &[
            edited.error(
                F028::OtherNames {
                    file: "lib/b.lr",
                    name: "Todo",
                    names: NoteId::Names.with(["other"]),
                },
                "Todo",
            ),
            edited.error(
                F028::OtherNames {
                    file: "lib/b.lr",
                    name: "least",
                    names: NoteId::Names.with(["other"]),
                },
                "least",
            ),
        ],
        &[Shown {
            edit: Some((
                vec![
                    String::from("before 0..24 with import { Todo } from \"./b\"\n"),
                    String::from("replace 41..47 with Todo"),
                ],
                true,
            )),
            ..edited.error(
                F034::BehindAnImport {
                    name: "Todo",
                    path: "./b",
                },
                "b.Todo",
            )
        }],
        &[
            (OTHER, &["file_exports"]),
            (OTHER, REPARSE),
            (READER, &["file_scope_with_errors", "front_end_diagnostics"]),
            ("f", &["signature_resolution"]),
        ],
    );
}

/// The two resolutions name the same things, `db.users` and a function it lacks. Only what the
/// error advises is new.
#[test]
fn an_error_offers_the_nearest_name_of_now() {
    let edited = Edited {
        reader: (SERVER, "function void f() { db.users.find() }\n"),
        other: "db/users.lr",
        from: Some("@reads\nfunction number other() { return 1 }\n"),
        to: "@reads\nfunction number fund() { return 1 }\n",
    };
    let (file, name) = ("db/users.lr", "find");
    let (names, near) = (NoteId::Names.with(["other"]), "fund");
    edited.assert_errors(
        &[edited.error(F028::OtherNames { file, name, names }, name)],
        &[edited.error_near(F028::Near { file, name, near }, name, near)],
        &[
            ("db/users.lr", REPARSE),
            // What else the file declares, to say so of a name that's no function.
            ("db/users.lr", &["file_exports"]),
            ("", &["project_modules"]),
            ("f", &["body_resolution"]),
            (SERVER, &["front_end_diagnostics"]),
        ],
    );
}

/// The errors a resolution holds for bare keys beside a quoted one are part of its answer too:
/// type checking reads them. The nearest name in scope is another one, so what reads `f`'s
/// resolution runs again, as `body_kinds` does.
#[test]
fn a_held_error_of_a_bare_key_that_changed_runs_what_reads_the_resolution() {
    let before = concat!(
        "function void f() { g({ colr: 2, \"function\": 3 }) }\n",
        "function void g(Map<string, number> all) { }\n",
        "number color = 1\n",
    );
    let after = before.replace("color", "colrs");
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(READER), before);

    let read = |db: &LarosDb| {
        let file = db.laros_file(&fp(READER)).expect("a Laros file");
        let f = ItemId::new(db, file_items(db, file).items[0].key.clone());
        body_kinds(db, f);
        let resolution = body_resolution(db, f);
        assert_eq!(resolution.diagnostics, vec![]);
        resolution
            .key_errors
            .iter()
            .map(|(_, error)| error.clone())
            .collect::<Vec<_>>()
    };
    let held = |src: &str, near: &str| Shown {
        at: (String::from(READER), Some(nth_range(src, "colr", 0))),
        text: Some(String::from("colr")),
        edit: Some((
            vec![format!(
                "replace {:?} with {near}",
                nth_range(src, "colr", 0)
            )],
            false,
        )),
        ..Shown::saying(F007::Near { name: "colr", near })
    };
    assert_eq!(shown(&db, &read(&db)), [held(before, "color")]);
    forget_executed_queries(&db);

    db.set_file(fp(READER), after.as_str());
    let found = read(&db);
    assert_eq!(
        executed_queries(&db, &Keys::files(&db, &[READER]).items(&db, READER)),
        queries(&[
            (READER, REPARSE),
            (
                READER,
                &[
                    "file_item_source_map",
                    "file_scope_with_errors",
                    "file_scope"
                ]
            ),
            (READER, &["names_to_offer"]),
            ("f", &["lowered_body_pair", "body_resolution", "body_kinds"]),
        ])
    );
    assert_eq!(shown(&db, &found), [held(&after, "colrs")]);
}

/// "A new file in `db/`" runs "`project_modules()`, and the resolution of each body that names
/// `db`", and what comes out equal is "those resolutions, unless a name they use changed". So the
/// errors aren't collected again, and the one that was there stands.
#[test]
fn a_resolution_that_comes_out_equal_collects_no_errors_again() {
    let edited = Edited {
        reader: (
            SERVER,
            concat!(
                "function void f(number n = db.users.find()) { db.users.find(); db.users.nope() }\n",
                "function void g() { }\n",
            ),
        ),
        other: "db/orders.lr",
        from: None,
        to: "@reads\nfunction number count() { return 1 }\n",
    };
    let users = (
        "db/users.lr",
        "@reads\nfunction number find() { return 1 }\n",
    );
    let mut db = edited.before();
    db.set_file(fp(users.0), users.1);
    let missing = [edited.error(
        F028::OtherNames {
            file: "db/users.lr",
            name: "nope",
            names: NoteId::Names.with(["find"]),
        },
        "nope",
    )];
    assert_eq!(edited.errors(&db), missing);
    forget_executed_queries(&db);

    db.set_file(fp(edited.other), edited.to);
    let file = db.laros_file(&fp(SERVER)).expect("a Laros file");
    let found = front_end_diagnostics(&db, file);
    let keys = Keys::files(&db, &[SERVER, users.0, edited.other, CONFIG])
        .folder(&db, "db")
        .items(&db, SERVER);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            // The list of files is another one, so each path looked up in it is again.
            (SERVER, &["file_at"]),
            (users.0, &["file_at"]),
            (CONFIG, &["file_at"]),
            ("db/", &["files_in"]),
            ("", &["content_files", "env_names", "project_modules"]),
            (edited.other, &["file_at"]),
            (edited.other, REPARSE),
            ("f", &["body_resolution", "signature_resolution"]),
        ])
    );
    assert_eq!(shown(&db, &found), missing);
}

/// The file with `Date` in it has its one error before and after the edit of the union's file
/// to `to`, and no body is resolved again: beside what reads the edited file, only `ran` runs.
#[track_caller]
fn assert_no_new_case(to: &str, ran: Ran<'_>) {
    let edited = Edited {
        reader: (
            READER,
            "import { U } from \"./b\"\nfunction U f() { return Date }\n",
        ),
        other: OTHER,
        from: Some("union U = Fine | Slow\nrecord R { string id }\n"),
        to,
    };
    let replaced = [edited.error(row_says("Date", Place::Name), "Date")];
    let edit: [(&str, &[&str]); 2] = [(OTHER, REPARSE), (OTHER, &["file_exports"])];
    edited.assert_errors(&replaced, &replaced, &[&edit[..], ran].concat());
}

/// The union's cases are read apart from the rest of its file, and come out equal.
#[test]
fn an_edit_of_another_declaration_beside_an_imported_union_resolves_no_body_again() {
    assert_no_new_case(
        "union U = Fine | Slow\nrecord R { string id; number n }\n",
        &[("U", &["union_cases"])],
    );
}

/// The cases a file's unions have are kept in no order.
#[test]
fn the_cases_of_an_imported_union_in_another_order_resolve_no_body_again() {
    assert_no_new_case(
        "union U = Slow | Fine\nrecord R { string id }\n",
        &[("U", &["union_cases"]), (READER, &["own_cases"])],
    );
}
