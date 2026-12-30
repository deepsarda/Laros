//! An edit that corrects the first letter of a declaration's name, or makes it wrong, renames the
//! declaration, so what else runs is what a rename runs: "`file_exports`, and the scope of each
//! file that imports it" (Compiler → 10. The front end → Queries, and what an edit rebuilds). The
//! files that use its other names come out equal there, and nothing of theirs is resolved again.
//! Both spellings are the one declaration's, so a use of either is no error while the first letter
//! is wrong (Language specification → Lexical structure → Names, rule 7), and only the right one
//! is after that.

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::messages::F028;

use crate::{
    CONFIG, Keys, REPARSE, SCOPE, Shown, executed_queries, forget_executed_queries, fp, nth_range,
    queries, shown,
};

type Ran<'a> = &'a [(&'a str, &'a [&'a str])];

/// The file `declaring`, whose text is `wrong` with the first letter wrong and `right` with it
/// right, and the files that read it, which never change.
struct Project<'a> {
    declaring: &'a str,
    wrong: &'a str,
    right: &'a str,
    readers: &'a [(&'a str, &'a str)],
}

impl Project<'_> {
    /// The errors of each reader, in order.
    fn errors(&self, db: &LarosDb) -> Vec<Shown> {
        let files = self.readers.iter().map(|(path, _)| fp(path));
        files
            .flat_map(|path| {
                let file = db.laros_file(&path).expect("a Laros file");
                shown(db, &front_end_diagnostics(db, file))
            })
            .collect()
    }

    fn keys(&self, db: &LarosDb) -> Keys {
        let readers = self.readers.iter().map(|&(path, _)| path);
        let paths: Vec<&str> = readers.chain([self.declaring]).collect();
        let every: Vec<&str> = paths.iter().copied().chain([CONFIG]).collect();
        let keys = Keys::files(db, &every).folder(db, "db");
        paths.iter().fold(keys, |keys, path| keys.items(db, path))
    }

    /// The readers have the errors `with_wrong` while the first letter is wrong and `with_right`
    /// once it's right. Correcting it runs `corrected`, and making it wrong `broken`.
    #[track_caller]
    fn assert_edits(
        &self,
        with_wrong: &[Shown],
        with_right: &[Shown],
        [corrected, broken]: [Ran<'_>; 2],
    ) {
        let mut db = LarosDb::with_event_logging();
        for &(path, src) in self.readers {
            db.set_file(fp(path), src);
        }
        db.set_file(fp(self.declaring), self.wrong);
        assert_eq!(self.errors(&db), with_wrong, "before the edits");
        for (text, errors, ran) in [
            (self.right, with_right, corrected),
            (self.wrong, with_wrong, broken),
        ] {
            forget_executed_queries(&db);
            db.set_file(fp(self.declaring), text);
            let found = self.errors(&db);
            let executed = executed_queries(&db, &self.keys(&db));
            assert_eq!(executed, queries(ran), "{text}");
            assert_eq!(found, errors, "{text}");
        }
    }
}

const DECLARING: &str = "lib/b.lr";

#[test]
fn a_changed_first_letter_resolves_only_what_uses_that_name_of_the_file_again() {
    const OLD: &str = "import { Total } from \"./b\"\nfunction number p() { return Total() }\n";
    let project = Project {
        declaring: DECLARING,
        wrong: concat!(
            "function number Total() { return 1 }\n",
            "function number count() { return 1 }\n",
        ),
        right: concat!(
            "function number total() { return 1 }\n",
            "function number count() { return 1 }\n",
        ),
        readers: &[
            (
                "lib/by_name.lr",
                "import { total } from \"./b\"\nfunction number f() { return total() }\n",
            ),
            (
                "lib/through_star.lr",
                concat!(
                    "import * as b from \"./b\"\n",
                    "function number g() { return b.total() }\n",
                    "function number h() { return 1 }\n",
                ),
            ),
            (
                "lib/another_name.lr",
                "import { count } from \"./b\"\nfunction number k() { return count() }\n",
            ),
            ("lib/old_name.lr", OLD),
        ],
    };
    let renamed = Shown {
        at: (
            String::from("lib/old_name.lr"),
            Some(nth_range(OLD, "Total", 0)),
        ),
        text: Some(String::from("Total")),
        edit: Some((
            vec![format!(
                "replace {:?} with total",
                nth_range(OLD, "Total", 0)
            )],
            false,
        )),
        ..Shown::saying(F028::Near {
            name: "Total",
            file: "lib/b.lr",
            near: "total",
        })
    };
    let ran: Ran<'_> = &[
        (DECLARING, REPARSE),
        (DECLARING, &["file_exports"]),
        ("lib/by_name.lr", SCOPE),
        ("lib/by_name.lr", &["front_end_diagnostics"]),
        ("f", &["body_resolution", "signature_resolution"]),
        // The import is of the whole file, whatever it shares.
        (
            "lib/through_star.lr",
            &["file_scope_with_errors", "front_end_diagnostics"],
        ),
        ("g", &["body_resolution"]),
        // `count` is there as before.
        ("lib/another_name.lr", &["file_scope_with_errors"]),
        ("lib/old_name.lr", SCOPE),
        ("lib/old_name.lr", &["front_end_diagnostics"]),
        ("p", &["body_resolution", "signature_resolution"]),
    ];
    project.assert_edits(&[], &[renamed], [ran, ran]);
}

/// A database file's functions are reached through `db`, so each body that names `db` is resolved
/// again. One that uses another file of `db/` comes out equal, so its file's errors aren't
/// collected again.
#[test]
fn a_changed_first_letter_in_a_database_file_resolves_only_what_names_db_again() {
    let project = Project {
        declaring: "db/b.lr",
        wrong: "@reads()\nfunction number Total() { return 1 }\n",
        right: "@reads()\nfunction number total() { return 1 }\n",
        readers: &[
            (
                "lib/uses.server.lr",
                concat!(
                    "function number f() { return db.b.total() }\n",
                    "function number g() { return 1 }\n",
                ),
            ),
            (
                "lib/others.server.lr",
                "function number h() { return db.c.all() }\n",
            ),
            ("db/c.lr", "@reads()\nfunction number all() { return 1 }\n"),
        ],
    };
    let corrected: Ran<'_> = &[
        ("db/b.lr", REPARSE),
        ("", &["project_modules"]),
        ("f", &["body_resolution"]),
        ("lib/uses.server.lr", &["front_end_diagnostics"]),
        ("h", &["body_resolution"]),
    ];
    // `total` is none of its functions then, so `f` asks what else the file declares.
    let broken = [corrected, &[("db/b.lr", &["file_exports"])]].concat();
    project.assert_edits(&[], &[], [corrected, &broken]);
}
