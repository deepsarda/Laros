//! A `session` in a file that takes none (`F057`). "The name is the record type that the session's sealed
//! cookie holds" (Language specification → Declarations → Other declarations), so it's the type's name and
//! not the session's: the type often stands in the same file, and is right there. The advice speaks of the
//! session, whatever it holds.

use laros_base::ItemKind;
use laros_diagnostics::messages::S112;
use laros_hir::FileKind;

use super::File;
use super::errors::not_taken;
use crate::{Expected, assert_errors, assert_no_errors, error};

/// `F057`, at the word of a session in a file of the kind `file`.
fn misplaced_session(file: FileKind) -> Expected {
    not_taken(
        &File::of(file),
        ItemKind::Session,
        "session",
        "session.server.lr",
    )
}

const USER: &str = "record User { string id }\n";
const IMPORT_OF_USER: &str = "import { User } from \"~/lib/user\"\n";
const PAGE: &str = "page Account() { <h1>Account</h1> }\n";

/// Whatever the session holds, and wherever its type is declared.
#[test]
fn the_advice_for_a_misplaced_session_never_takes_its_type_for_its_name() {
    let of = |ty: &str| format!("@maxAge(30d, renew: 1d)\n«session» {ty}\n");
    let visit = "record Visit { string id }\n";
    for (kind, path, text) in [
        // Its type is in the same file, above it or below.
        (
            FileKind::Ordinary,
            "lib/a.lr",
            [visit, &of("Visit")].concat(),
        ),
        (
            FileKind::Ordinary,
            "lib/a.lr",
            [&of("Visit"), visit].concat(),
        ),
        (
            FileKind::Component,
            "lib/a.component.lr",
            [visit, &of("Visit")].concat(),
        ),
        (
            FileKind::Database,
            "db/visits.lr",
            [visit, &of("Visit")].concat(),
        ),
        // It's imported.
        (
            FileKind::Ordinary,
            "lib/a.lr",
            [IMPORT_OF_USER, &of("User")].concat(),
        ),
        (
            FileKind::Page,
            "routes/account/page.lr",
            [IMPORT_OF_USER, PAGE, &of("User")].concat(),
        ),
    ] {
        println!("{path}:\n{text}");
        assert_errors(
            &[("lib/user.lr", USER), (path, text.as_str())],
            &[misplaced_session(kind)],
        );
    }
}

/// A session takes only a type's name, and what's wrong with how a line is written comes first there. With
/// the type on the line below, both show, and the advice for the session still doesn't speak of a list.
#[test]
fn the_advice_for_a_misplaced_session_is_the_same_where_its_type_has_arguments() {
    let only_a_name = || {
        error(S112 {
            found: "<User>",
            name: "List",
        })
    };
    for (kind, path, page) in [
        (FileKind::Ordinary, "lib/a.lr", ""),
        (FileKind::Page, "routes/account/page.lr", PAGE),
    ] {
        for (session, expected) in [
            ("session List«<User>»", vec![only_a_name()]),
            (
                "«session»\n  List«<User>»",
                vec![misplaced_session(kind), only_a_name()],
            ),
        ] {
            let text = format!("{IMPORT_OF_USER}{page}@maxAge(30d, renew: 1d)\n{session}\n");
            println!("{path}:\n{text}");
            assert_errors(&[("lib/user.lr", USER), (path, &text)], &expected);
        }
    }
}

/// Each way out that the advice names leaves a project with no error.
#[test]
fn a_session_moved_as_its_advice_says_has_no_error() {
    let session = "@maxAge(30d, renew: 1d)\nsession User\n";
    let marked = session.replace("session", "«session»");
    let greeting = "function string greeting(User user) { return user.id }\n";
    let alone = [IMPORT_OF_USER, session].concat();

    // "If there's more in it, move the session to a file of its own." It then needs the import.
    assert_errors(
        &[("lib/user.lr", &[USER, &marked, greeting].concat())],
        &[misplaced_session(FileKind::Ordinary)],
    );
    assert_no_errors(&[
        ("lib/user.lr", &[USER, greeting].concat()),
        ("lib/session.server.lr", &alone),
    ]);

    // "If this file is only for the session, call it `session.server.lr`."
    let user = ("lib/user.lr", USER);
    assert_errors(
        &[user, ("lib/visit.lr", &[IMPORT_OF_USER, &marked].concat())],
        &[misplaced_session(FileKind::Ordinary)],
    );
    assert_no_errors(&[user, ("lib/session.server.lr", &alone)]);

    // A page's file keeps its name, and the new file may stand beside it.
    let page = "routes/account/page.lr";
    assert_errors(
        &[user, (page, &[IMPORT_OF_USER, &marked, PAGE].concat())],
        &[misplaced_session(FileKind::Page)],
    );
    assert_no_errors(&[
        user,
        (page, PAGE),
        ("routes/account/session.server.lr", &alone),
    ]);
}
