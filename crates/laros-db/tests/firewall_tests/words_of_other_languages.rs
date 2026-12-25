//! An error of the table of words (`docs/errors.md`, What a row holds) names its row and marks a node,
//! so an edit that only moves the code leaves it as it was: the names aren't looked up again (Compiler →
//! 10. The front end → Queries, and what an edit rebuilds), and only its place is another one.

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::{Anchor, Code, Diagnostic};
use laros_diagnostics::{
    NoSource,
    words::{Place, row},
};

use crate::{
    Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/words.lr";

/// A word in a signature's type, two that are called, one behind `dom.` and one whose quick fix makes two
/// changes, each in a function of its own.
const SRC: &str = "\
function void typed(RegExp r) { log.info(r) }
function void called(string s) {
  log.info(JSON.stringify(s))
}
function void swapped() {
  console.log(\"saved\")
}
function void behind() { dom.localStorage.clear() }
function void tagged(string s) { log.info(f\"hi {s}\") }
";

/// The errors of [`SRC`] as they stand in `text`, which is the same but for comments. Each says what the
/// row of its word at `place` says.
fn errors_in(text: &str) -> Vec<Shown> {
    let at = |code, context: &str, place, word: &str, changes: &[(&str, &str)]| {
        let id = row(word, place).unwrap_or_else(|| panic!("`{word}` has no row"));
        let said = Diagnostic::of_word(id, word, Anchor::File(fp(PATH)));
        let within = |part: &str| {
            let start = nth_range(text, context, 0).start + nth_range(context, part, 0).start;
            start..start + part.len() as u32
        };
        let changes: Vec<String> = changes
            .iter()
            .map(|(old, new)| format!("replace {:?} with {new}", within(old)))
            .collect();
        Shown {
            code,
            at: (String::from(PATH), Some(within(word))),
            text: Some(String::from(word)),
            message: said.message.text(&NoSource),
            fix: said.message.help(&NoSource),
            edit: (!changes.is_empty()).then_some((changes, true)),
        }
    };
    vec![
        at(
            Code::F034,
            "typed(RegExp",
            Place::Type,
            "RegExp",
            &[("RegExp", "Regex")],
        ),
        at(
            Code::F008,
            "JSON.stringify(s)",
            Place::Name,
            "JSON.stringify",
            &[("JSON.stringify", "json.stringify")],
        ),
        at(
            Code::F008,
            "console.log(\"saved\")",
            Place::Name,
            "console.log",
            &[("console.log", "log.info")],
        ),
        at(
            Code::F008,
            "dom.localStorage",
            Place::Name,
            "localStorage",
            &[],
        ),
        at(
            Code::F008,
            "f\"hi {s}\"",
            Place::Tag,
            "f",
            &[("f", ""), ("\"hi {s}\"", "\"hi @{s}\"")],
        ),
    ]
}

/// What an edit runs for a declaration that moved, and for one below which nothing did.
const MOVED: &[&str] = &[
    "lowered_body_pair",
    "body",
    "lowered_signature_body_pair",
    "signature_body",
];
const IN_PLACE: &[&str] = &["lowered_body_pair", "lowered_signature_body_pair"];

/// Adds `comment` before `before`, and asserts that the errors are the same ones at their new places,
/// and that for the declarations exactly `ran` runs, so nothing that looks a name up.
#[track_caller]
fn assert_moved_only(comment: &str, before: &str, ran: &[(&str, &[&str])]) {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC).laros(&db).expect("a Laros file");
    let found = front_end_diagnostics(&db, file);
    assert_eq!(shown(&db, &found), errors_in(SRC));
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    let text = SRC.replacen(before, &format!("{comment}{before}"), 1);
    assert_ne!(text, SRC);
    db.set_file(fp(PATH), text.as_str());
    let after = front_end_diagnostics(&db, file);
    let of_the_file: [(&str, &[&str]); 2] = [
        (PATH, REPARSE),
        (PATH, &["validate", "file_item_source_map"]),
    ];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[&of_the_file[..], ran].concat())
    );
    assert_eq!(after, found);
    assert_eq!(shown(&db, &after), errors_in(&text));
}

#[test]
fn a_comment_on_the_line_above_a_replaced_name_looks_no_name_up_again() {
    assert_moved_only(
        "<!-- as text -->\n  ",
        "log.info(JSON.stringify",
        &[
            ("typed", IN_PLACE),
            ("called", IN_PLACE),
            ("called", &["body"]),
            ("swapped", MOVED),
            ("behind", MOVED),
            ("tagged", MOVED),
        ],
    );
}

#[test]
fn a_comment_above_all_replaced_names_looks_no_name_up_again() {
    assert_moved_only(
        "<!-- Words of other languages. -->\n\n",
        "function void typed",
        &[
            ("typed", MOVED),
            ("called", MOVED),
            ("swapped", MOVED),
            ("behind", MOVED),
            ("tagged", MOVED),
        ],
    );
}

/// The other way round: the name is looked up again, in the one body that has it, once the code changes.
#[test]
fn an_edit_of_the_name_itself_looks_up_the_names_of_that_body_alone() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), SRC).laros(&db).expect("a Laros file");
    assert_eq!(
        shown(&db, &front_end_diagnostics(&db, file)),
        errors_in(SRC)
    );
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);
    forget_executed_queries(&db);

    // As long as before, so nothing below it moves.
    let text = SRC.replacen("JSON.stringify", "json.stringify", 1);
    db.set_file(fp(PATH), text.as_str());
    let after = front_end_diagnostics(&db, file);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, &["parse", "validate", "file_items_with_map"]),
            (PATH, &["front_end_diagnostics"]),
            ("typed", IN_PLACE),
            ("called", IN_PLACE),
            ("called", &["body", "body_resolution"]),
            ("swapped", IN_PLACE),
            ("behind", IN_PLACE),
            ("tagged", IN_PLACE),
        ])
    );
    let mut left = errors_in(SRC);
    left.remove(1);
    assert_eq!(shown(&db, &after), left);
}
