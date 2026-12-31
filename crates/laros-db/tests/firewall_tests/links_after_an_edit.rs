//! What an edit does to the links that the app's code writes, and to the check of where each one leads. The links come
//! out equal while "no `Link` literal the item writes changed" (Compiler → 9. Incremental builds and the 50 ms target →
//! The whole query graph), and "a link: `link_sites` changes, so `link_checks(item)` runs, and nothing else
//! route-related" (14. Keys and the route graph).

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::messages::F066;
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::{Keys, executed_queries, forget_executed_queries, fp, queries};

const HOME: &str = "routes/page.lr";
const TEAS: &str = "routes/teas/page.lr";
const NAV: &str = "ui/nav.component.lr";
/// A component that isn't there at first.
const LOGO: &str = "ui/logo.component.lr";

const PROJECT: [(&str, &str); 3] = [
    (HOME, "page Home() {\n  <a href=\"/teas\">Our teas</a>\n}\n"),
    (TEAS, "page Teas() {\n  <h1>Our teas</h1>\n}\n"),
    (NAV, "component Nav() {\n  <a href=\"/\">Home</a>\n}\n"),
];

/// A query, and what it was asked about.
type Ran = (String, String);
/// A file, and what an error in it says.
type Told = (String, String);

const ERRORS: (&str, &[&str]) = ("", &["project_and_route_diagnostics"]);

fn errors(db: &LarosDb) -> Vec<Told> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        (
            error.file.expect("an error in a file").to_string(),
            error.message,
        )
    });
    each.collect()
}

/// Does `edit` in [`PROJECT`]. Gives the queries over links that ran again, with that of the project's errors, and the
/// errors.
fn after(edit: impl FnOnce(&mut LarosDb)) -> (Vec<Ran>, Vec<Told>) {
    let mut db = LarosDb::with_event_logging();
    for (path, text) in PROJECT {
        db.set_file(fp(path), text);
    }
    assert_eq!(errors(&db), []);
    let files = [HOME, TEAS, NAV];
    let mut keys = files
        .iter()
        .fold(Keys::files(&db, &files), |keys, path| keys.items(&db, path));
    forget_executed_queries(&db);
    edit(&mut db);
    let found = errors(&db);
    if db.laros_file(&fp(LOGO)).is_some() {
        keys = keys.items(&db, LOGO);
    }
    let mut ran = executed_queries(&db, &keys);
    ran.retain(|(query, _)| {
        ["link_sites", "link_checks", "project_and_route_diagnostics"].contains(&query.as_str())
    });
    (ran, found)
}

/// Writes `to` for `from` in the file `path`.
fn write(db: &mut LarosDb, path: &str, from: &str, to: &str) {
    let file = db.source_file(&fp(path)).expect("a file of the project");
    let text = file.text(db).to_string();
    assert_eq!(text.matches(from).count(), 1, "`{from}` in {path}");
    db.set_file(fp(path), text.replace(from, to));
}

#[test]
fn an_edit_that_changes_no_link_reads_the_links_of_its_own_body_and_checks_none() {
    let edits = [
        ("Our teas", "All our teas"),
        ("</a>", "</a>\n  <p>Come in</p>"),
    ];
    for (from, to) in edits {
        let (ran, errors) = after(|db| write(db, HOME, from, to));
        assert_eq!(ran, queries(&[("Home", &["link_sites"])]), "`{to}`");
        assert_eq!(errors, []);
    }
    // One above it doesn't even do that.
    let (ran, errors) = after(|db| {
        write(
            db,
            HOME,
            "page",
            "<!-- What everybody sees first. -->\n\npage",
        )
    });
    assert_eq!((ran, errors), (vec![], vec![]));
}

#[test]
fn a_link_that_changes_is_checked_and_no_other() {
    let (ran, errors) = after(|db| write(db, HOME, "/teas", "/tea"));
    assert_eq!(
        ran,
        queries(&[("Home", &["link_sites", "link_checks"]), ERRORS])
    );
    let message = Message::from(F066::Near {
        address: "/tea",
        near: "/teas",
    });
    assert_eq!(errors, [(HOME.to_owned(), message.text(&NoSource))]);

    // Another one that leads somewhere has no error either, so nothing is put together again.
    let (ran, errors) = after(|db| write(db, HOME, "/teas", "/"));
    assert_eq!(ran, queries(&[("Home", &["link_sites", "link_checks"])]));
    assert_eq!(errors, []);
}

#[test]
fn a_component_that_comes_checks_no_link_but_its_own() {
    let (ran, errors) = after(|db| {
        db.set_file(fp(LOGO), "component Logo() {\n  <b>Tea</b>\n}\n");
    });
    assert_eq!(
        ran,
        queries(&[("Logo", &["link_sites", "link_checks"]), ERRORS])
    );
    assert_eq!(errors, []);
}

/// A page that goes changes the routes, so each declaration with a link asks again where it leads. None is read again.
#[test]
fn a_page_that_goes_checks_every_link_again() {
    let (ran, errors) = after(|db| {
        db.remove_file(&fp(TEAS));
    });
    assert_eq!(
        ran,
        queries(&[
            ("Home", &["link_checks"]),
            ("Nav", &["link_checks"]),
            ERRORS
        ])
    );
    let file = "routes/teas/page.lr";
    let message = Message::from(F066::Page {
        address: "/teas",
        file,
    });
    assert_eq!(errors, [(HOME.to_owned(), message.text(&NoSource))]);
}
