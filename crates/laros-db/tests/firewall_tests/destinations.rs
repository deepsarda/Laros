//! What runs `destination_names` again, the query behind an outside service's tag, `@writes(stripe)`, and what stops
//! there: "each destination is a tag with no parameters" (API reference → 8. Data), and only its name is one. So
//! an edit of anything else in the config file resolves no declaration again.

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::messages::F007;

use crate::{
    CONFIG, Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range,
    queries, shown,
};

const SERVER: &str = "lib/a.server.lr";

/// A function for each way that a tag is found or isn't, and one without a tag.
const SERVER_SRC: &str = concat!(
    "tag Orders\n",
    "@writes(resend) function void listed() { }\n",
    "@writes(mail) function void added() { }\n",
    "@writes(push) function void built_in() { }\n",
    "@writes(Orders) function void own() { }\n",
    "@writes(Ordrs) function void misspelled() { }\n",
    "function void plain() { }\n",
);

const CONFIG_SRC: &str = concat!(
    "config {\n",
    "  navigation { keptPages: 3 }\n",
    "  destinations {\n",
    "    resend: Destination { url: \"https://api.resend.com\" }\n",
    "  }\n",
    "}\n",
);

/// The errors of `SERVER`.
fn errors(db: &LarosDb) -> Vec<Shown> {
    let file = db.laros_file(&fp(SERVER)).expect("a Laros file");
    shown(db, &front_end_diagnostics(db, file))
}

/// `message`, at the one `name` of `SERVER`.
fn at_name(name: &str, message: Shown) -> Shown {
    Shown {
        at: (String::from(SERVER), Some(nth_range(SERVER_SRC, name, 0))),
        text: Some(String::from(name)),
        ..message
    }
}

fn no_mail() -> Shown {
    at_name("mail", Shown::saying(F007::Destination { name: "mail" }))
}

fn misspelled() -> Shown {
    let (name, near) = ("Ordrs", "Orders");
    let at = nth_range(SERVER_SRC, name, 0);
    Shown {
        edit: Some((vec![format!("replace {at:?} with {near}")], false)),
        ..at_name(name, Shown::saying(F007::Near { name, near }))
    }
}

/// The project with its errors read once, and the names of its files and declarations.
fn read_once() -> (LarosDb, Keys) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(CONFIG), CONFIG_SRC);
    db.set_file(fp(SERVER), SERVER_SRC);
    assert_eq!(errors(&db), [no_mail(), misspelled()]);
    let keys = Keys::files(&db, &[CONFIG, SERVER]).items(&db, SERVER);
    forget_executed_queries(&db);
    (db, keys)
}

#[test]
fn an_edit_of_a_destinations_url_or_of_another_setting_resolves_nothing_again() {
    for (what, from, to) in [
        ("a url", "api.resend.com", "eu.resend.com"),
        ("another setting", "keptPages: 3", "keptPages: 10"),
    ] {
        let (mut db, keys) = read_once();
        let edited = CONFIG_SRC.replace(from, to);
        assert_ne!(edited, CONFIG_SRC, "{what}");
        db.set_file(fp(CONFIG), edited);
        assert_eq!(errors(&db), [no_mail(), misspelled()], "{what}");
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[(CONFIG, REPARSE), ("", &["destination_names"])]),
            "{what}"
        );
    }
}

/// `own`'s tag is in the file, and `plain` has none, so neither hears of it.
#[test]
fn a_destination_added_resolves_again_only_what_names_a_lowercase_tag_or_one_not_in_the_file() {
    let (mut db, keys) = read_once();
    let mail = "  destinations {\n    mail: Destination { url: \"https://api.mail.example\" }\n";
    let edited = CONFIG_SRC.replace("  destinations {\n", mail);
    assert_ne!(edited, CONFIG_SRC);
    db.set_file(fp(CONFIG), edited);
    assert_eq!(errors(&db), [misspelled()]);
    let again: &[&str] = &["signature_resolution"];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (CONFIG, REPARSE),
            ("", &["destination_names"]),
            ("listed", again),
            ("added", again),
            ("built_in", again),
            ("misspelled", again),
            (SERVER, &["front_end_diagnostics"]),
        ])
    );
    db.set_file(fp(CONFIG), CONFIG_SRC);
    assert_eq!(errors(&db), [no_mail(), misspelled()], "removed again");
}
