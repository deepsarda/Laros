//! What printing a diagnostic reads of its file: the lines, for its place, and the tokens, for the
//! code it quotes. Both are the size of the file, so each is made only for a file with something
//! to print, once however much is printed, and again only when that file's text changes (Compiler →
//! 10. The front end → Queries, and what an edit rebuilds; Compiler → 12. Diagnostics).

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{
    Arg, CommandKind, Message, NoSource, NoteId,
    messages::{F007, S007, S055},
};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries};

const CLEAN: &str = "function number ok() { return 1 }\n";

/// An open string (`S007`), whose message quotes nothing, and an unknown name (`F007`), which its
/// message prints as the name it is.
const QUOTES_NOTHING: &str = concat!(
    "function void f() {\n",
    "  log.info(\"abc)\n",
    "  log.info(nope)\n",
    "}\n",
);

/// JavaScript's `++` and `--` (`S055`), each quoted as it's written.
const QUOTES_CODE: &str = concat!(
    "function void g() {\n",
    "  number a = 1\n",
    "  a++\n",
    "  a--\n",
    "}\n",
);

/// A diagnostic as printed: its code, its line and column, its message and its fix.
type Printed = (&'static str, (u32, u32), String, String);

/// An error that says `message`.
fn error(message: impl Into<Message>, place: (u32, u32)) -> Printed {
    let message = message.into();
    (
        message.code().as_str(),
        place,
        message.text(&NoSource),
        message.help(&NoSource),
    )
}

fn printed(db: &LarosDb) -> Vec<Printed> {
    placed_diagnostics(db, CommandKind::Check)
        .iter()
        .map(|d| {
            let at = d.range.expect("a place in the file");
            (
                d.code.as_str(),
                (at.line, at.column),
                d.message.clone(),
                d.fix.clone(),
            )
        })
        .collect()
}

/// The runs of the two queries that only printing asks for, with the file each ran for.
fn read_to_print(db: &LarosDb, keys: &Keys) -> Vec<(String, String)> {
    executed_queries(db, keys)
        .into_iter()
        .filter(|(name, _)| matches!(name.as_str(), "line_map" | "token_list"))
        .collect()
}

/// The errors of [`QUOTES_NOTHING`], with `above` lines written over it.
fn errors_that_quote_nothing(above: u32) -> Vec<Printed> {
    vec![
        error(S007 {}, (above + 2, 12)),
        error(F007::Unknown { name: "nope" }, (above + 3, 12)),
    ]
}

/// The errors of [`QUOTES_CODE`], with `above` lines written over it.
fn errors_that_quote_code(above: u32) -> Vec<Printed> {
    let count = |line, written: &str, what: Arg, sign: &str| {
        error(
            S055 {
                sign: written,
                what,
                fix: NoteId::WriteTheCode.with([format!("a {sign} 1")]),
            },
            (above + line, 4),
        )
    };
    vec![
        count(3, "++", Arg::from(NoteId::Increment), "+="),
        count(4, "--", Arg::from(NoteId::Decrement), "-="),
    ]
}

#[test]
fn a_project_with_no_error_lists_no_files_lines_or_tokens() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("lib/a.lr"), CLEAN);
    db.set_file(fp("lib/b.lr"), CLEAN);
    let keys = Keys::files(&db, &["lib/a.lr", "lib/b.lr"]);
    forget_executed_queries(&db);

    assert_eq!(printed(&db), []);
    let ran = executed_queries(&db, &keys);
    let has_run = |name: &str, file: &str| ran.contains(&(name.to_owned(), file.to_owned()));
    // Each file was read through to its errors.
    assert!(has_run("parse", "lib/a.lr") && has_run("parse", "lib/b.lr"));
    assert!(
        !ran.iter()
            .any(|(name, _)| name == "line_map" || name == "token_list")
    );
}

#[test]
fn each_file_with_an_error_is_read_once_for_all_it_prints_and_no_other_is() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("lib/clean.lr"), CLEAN);
    db.set_file(fp("lib/code.lr"), QUOTES_CODE);
    db.set_file(fp("lib/nothing.lr"), QUOTES_NOTHING);
    let keys = Keys::files(&db, &["lib/clean.lr", "lib/code.lr", "lib/nothing.lr"]);
    forget_executed_queries(&db);

    let all = [errors_that_quote_code(0), errors_that_quote_nothing(0)].concat();
    assert_eq!(printed(&db), all);
    assert_eq!(
        read_to_print(&db, &keys),
        queries(&[
            ("lib/code.lr", &["line_map", "token_list"]),
            ("lib/nothing.lr", &["line_map"]),
        ])
    );

    // Printed again, with nothing changed, they're read for nothing more.
    assert_eq!(printed(&db), all);
    assert_eq!(executed_queries(&db, &keys), []);
}

#[test]
fn an_edit_in_another_file_reads_neither_again() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("lib/clean.lr"), CLEAN);
    db.set_file(fp("lib/code.lr"), QUOTES_CODE);
    db.set_file(fp("lib/nothing.lr"), QUOTES_NOTHING);
    let all = [errors_that_quote_code(0), errors_that_quote_nothing(0)].concat();
    assert_eq!(printed(&db), all);
    let keys = Keys::files(&db, &["lib/clean.lr", "lib/code.lr", "lib/nothing.lr"])
        .items(&db, "lib/clean.lr");
    forget_executed_queries(&db);

    db.set_file(fp("lib/clean.lr"), format!("<!-- one -->\n{CLEAN}"));
    assert_eq!(printed(&db), all);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("lib/clean.lr", REPARSE),
            ("lib/clean.lr", &["validate", "file_item_source_map"]),
            (
                "ok",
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

/// The file at `path` holds `src`, whose errors are `errors` with that many lines above them.
/// After a comment is written above them, the queries that printing asked for are `expected`.
fn assert_a_comment_above_reads(
    src: &str,
    errors: impl Fn(u32) -> Vec<Printed>,
    expected: &[&str],
) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp("lib/a.lr"), src);
    db.set_file(fp("lib/b.lr"), src);
    assert_eq!(printed(&db), [errors(0), errors(0)].concat());
    let keys = Keys::files(&db, &["lib/a.lr", "lib/b.lr"]);
    forget_executed_queries(&db);

    db.set_file(fp("lib/a.lr"), format!("<!-- one\n     two -->\n{src}"));
    assert_eq!(printed(&db), [errors(2), errors(0)].concat());
    assert_eq!(
        read_to_print(&db, &keys),
        queries(&[("lib/a.lr", expected)])
    );
}

#[test]
fn a_comment_above_errors_that_quote_no_code_reads_the_lines_alone() {
    assert_a_comment_above_reads(QUOTES_NOTHING, errors_that_quote_nothing, &["line_map"]);
}

#[test]
fn a_comment_above_errors_that_quote_code_reads_the_lines_and_the_tokens_once() {
    assert_a_comment_above_reads(
        QUOTES_CODE,
        errors_that_quote_code,
        &["line_map", "token_list"],
    );
}
