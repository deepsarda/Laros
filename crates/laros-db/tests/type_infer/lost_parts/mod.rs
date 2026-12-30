//! Where the parser lost a part of a call, a value, a tag or a declaration, its own error is the only one: what's
//! missing there may be the lost part, so type checking says nothing about it. The types of a body wait until its
//! declaration has no syntax error, and every other declaration is checked as ever.
//!
//! Each kind of part is a row of four columns, and a test goes through each column. Without the other three, a type
//! checker that finds nothing at all would pass as well.

mod heads_that_broke_off;
mod in_calls_and_values;
mod in_declarations;

use laros_db::{DbLocate, ItemId, LarosDb, file_diagnostics, file_items, infer};
use laros_diagnostics::{
    Diagnostic, LineMap, Locate, Message, NoSource,
    messages::{S020, S078, T015},
    one_per_line,
    words::{Place, row},
};

use crate::programs::does_not_fit;
use crate::{RenderedDiag, assert_no_leaked_vars, fp, make_db, render_diags};

/// A program with its errors at the `«…»`, in order.
type Program = (&'static str, Vec<Message>);

struct LostPart {
    /// What the parser loses.
    what: &'static str,
    path: &'static str,
    /// The declarations above each of the programs.
    head: &'static str,
    lost: Vec<Program>,
    there_and_wrong: Vec<Program>,
    /// Nothing in its place. Empty where that has no error.
    left_out: Vec<Program>,
    /// The mistake is in another declaration, which uses this one. Empty for a part of a body, which no other reads.
    lost_beside_another_mistake: Vec<Program>,
}

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "ui/a.component.lr";
const PAGE: &str = "routes/page.lr";

const USER: &str = "record User { string name; number age }\n";

/// The error of the table of words for `word`.
fn word(word: &str, place: Place) -> Message {
    Message::of_word(row(word, place).expect("a row"), word)
}

fn mismatch(expected: &str, found: &str) -> Message {
    does_not_fit(found, expected)
}

fn unknown_field(record: &str, field: &str, fields: &str) -> Message {
    T015::UnknownField {
        record,
        field,
        fields,
    }
    .into()
}

/// A slip in the name of a field: `near` is the right one.
fn near_field(record: &str, field: &str, near: &str) -> Message {
    T015::NearField {
        record,
        field,
        near,
    }
    .into()
}

/// The errors of all stages in the file at `path` with `text`, in the order of their places. One that only says
/// again what the parser said about the same mistake [counts with that one](laros_diagnostics::Diagnostic::repeats).
pub(super) fn errors_of_all_stages(path: &str, text: &str) -> Vec<RenderedDiag> {
    errors_in_the_project(&[(path, text)])
}

/// The same, for all `files` of a project: those of the first one stand first. A binding file and a saved package have
/// none of their own.
pub(super) fn errors_in_the_project(files: &[(&str, &str)]) -> Vec<RenderedDiag> {
    errors_by(files, |_, _, errors| errors)
}

/// Of the [errors of a project](errors_in_the_project) those that people see: a line has one.
pub(super) fn shown_in_the_project(files: &[(&str, &str)]) -> Vec<RenderedDiag> {
    errors_by(files, |db, text, errors| {
        let locate = DbLocate::new(db);
        one_per_line(
            errors,
            |error| locate.range(&error.anchor),
            &LineMap::new(text),
        )
    })
}

fn errors_by(
    files: &[(&str, &str)],
    choose: impl Fn(&LarosDb, &str, Vec<Diagnostic>) -> Vec<Diagnostic>,
) -> Vec<RenderedDiag> {
    let db = make_db(files);
    let mut errors = Vec::new();
    let of_laros = files.iter().filter(|(path, _)| path.ends_with(".lr"));
    for (path, text) in of_laros {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        let mut found = file_diagnostics(&db, file).to_vec();
        found.retain(|error| !error.repeats);
        for item in file_items(&db, file).all_items() {
            let item = ItemId::new(&db, item.key.clone());
            assert_no_leaked_vars(&infer(&db, item));
        }
        let mut found = render_diags(&db, &choose(&db, text, found));
        found.sort_by_key(|error| error.range.as_ref().map(|range| range.start));
        errors.append(&mut found);
    }
    errors
}

/// `marked` without its marks, and `messages` as the errors at them.
#[track_caller]
pub(super) fn unmarked(
    path: &str,
    marked: &str,
    messages: &[Message],
) -> (String, Vec<RenderedDiag>) {
    let mut parts = marked.split('«');
    let mut text = parts.next().unwrap_or_default().to_owned();
    let mut places = Vec::new();
    for part in parts {
        let (inside, behind) = part.split_once('»').expect("the end of a mark");
        places.push((text.len() as u32, inside));
        text += inside;
        text += behind;
    }
    assert_eq!(
        places.len(),
        messages.len(),
        "a mark for each error: {marked}"
    );
    let at = |((start, inside), message): ((u32, &str), &Message)| RenderedDiag {
        code: message.code(),
        file: path.to_owned(),
        range: Some(start..start + inside.len() as u32),
        text: Some(inside.to_owned()),
        message: message.text(&NoSource),
        fix: message.help(&NoSource),
    };
    let errors = places.into_iter().zip(messages).map(at).collect();
    (text, errors)
}

/// Asserts that the programs in one column of the table have the errors beside them, and no other.
#[track_caller]
fn assert_column(column: impl Fn(&LostPart) -> &[Program]) {
    let mut wrong = Vec::new();
    for part in in_calls_and_values::rows()
        .into_iter()
        .chain(in_declarations::rows())
    {
        for (program, messages) in column(&part) {
            let marked = format!("{}{program}", part.head);
            let (text, expected) = unmarked(part.path, &marked, messages);
            let found = errors_of_all_stages(part.path, &text);
            if found != expected {
                wrong.push(format!(
                    "{}:\n{text}  has {found:#?}\n  and not {expected:#?}",
                    part.what
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn a_part_that_the_parser_lost_has_the_parsers_error_alone() {
    assert_column(|part| &part.lost);
}

#[test]
fn a_part_that_is_there_and_wrong_has_a_type_error() {
    assert_column(|part| &part.there_and_wrong);
}

#[test]
fn a_part_that_is_left_out_has_a_type_error() {
    assert_column(|part| &part.left_out);
}

/// Every other field, case or method is read.
#[test]
fn a_mistake_beside_a_declaration_with_a_lost_part_keeps_its_type_error() {
    assert_column(|part| &part.lost_beside_another_mistake);
}

/// Of a syntax error and a wrong type in one declaration, people see the syntax error first. The same mistake in the
/// next declaration has its error beside it.
#[test]
fn the_types_of_a_body_wait_until_its_declaration_has_no_syntax_error() {
    let rows = [
        (
            LR,
            "\
function number add(number a, number b) { return a + b }
function number f(List<number> n) {
  number one = add(\"one\", 1)
  return add(«...»n, one)
}
function number g() { return add(«\"two\"», 1) }
",
            word("...", Place::Call),
        ),
        (
            COMPONENT,
            "\
component Card(string title, number size) { <p>@{title} @{size}</p> }
component Lost(string title) {
  <Card title=\"a\" size=@{\"big\"} />
  <Card «{title}» size=@{1} />
}
component Next() { <Card title=\"a\" size=@{«\"big\"»} /> }
",
            S078 {}.into(),
        ),
        // `close` isn't passed yet either.
        (
            COMPONENT,
            "\
component Sheet(number size, void close()) { <button on:click=@{close}>@{size}</button> }
component Lost() { <Sheet size=@{\"big\"} on:«» /> }
component Next() { <Sheet size=@{«\"big\"»} on:close=@{() => log.info(\"shut\")} /> }
",
            S020::Name {
                kind: "on:",
                example: "on:click=@{save}",
            }
            .into(),
        ),
        (
            COMPONENT,
            "\
component Card(number size) { <p>@{size}</p> }
component Lost() { <div class:«»><Card size=@{\"big\"} /></div> }
component Next(boolean on) { <div class:on=@{on}><Card size=@{«\"big\"»} /></div> }
",
            S020::Name {
                kind: "class:",
                example: "class:open=@{isOpen}",
            }
            .into(),
        ),
    ];
    for (path, marked, lost) in rows {
        let (text, expected) = unmarked(path, marked, &[lost, mismatch("number", "string")]);
        assert_eq!(errors_of_all_stages(path, &text), expected, "{text}");
    }
}
