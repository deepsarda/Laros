//! The table of words from other languages (`docs/errors.md`, What a row holds): what holds for every
//! row, how each one prints, and what `laros explain` says of a word.
//!
//! The rows are read from the table itself, so a new one is tested with all others. What name lookup does
//! with them, and whether what they say to write is Laros, is tested in `laros-db`.

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Anchor, Change, Diagnostic, Edit, Place};
use laros_diagnostics::{
    NoSource,
    words::{RowId, WordRow, all},
};

mod explain;
mod printed;
mod rules;
mod sentences;

/// The error of `row` for `word`, at the start of a file.
fn error_of(row: RowId, word: &str) -> Diagnostic {
    let end = u32::try_from(word.len()).expect("a short word");
    let at = Anchor::Syntax {
        file: FilePath::new("lib/a.lr").expect("a valid path"),
        range: TextRange::new(0.into(), end.into()),
    };
    Diagnostic::of_word(row, word, at)
}

/// What the error of `row` for `word` says is wrong, without a period, and what to do: a line for each
/// thing that the reader could have meant.
fn said(row: RowId, word: &str) -> (String, Vec<String>) {
    let error = error_of(row, word);
    let help = error.message.help(&NoSource);
    (
        error.message.text(&NoSource),
        help.split('\n').map(str::to_owned).collect(),
    )
}

/// The quick fix of an error: what it writes, which has to go in the place that the error marks, and
/// whether it's surely what the reader meant.
#[track_caller]
fn quick_fix(error: &Diagnostic) -> Option<(String, bool)> {
    let Edit { changes, safe } = error.edit.as_ref()?;
    let [
        Change::Text {
            at,
            place: Place::Replace,
            text,
        },
    ] = &changes[..]
    else {
        panic!("the quick fix doesn't replace one place: {error:?}");
    };
    assert_eq!(at, &error.anchor, "the quick fix is somewhere else");
    Some((text.to_string(), *safe))
}

/// What stands in backticks in `text`.
fn in_backticks(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

/// Fails with every row that `broken` finds something wrong with.
#[track_caller]
fn assert_of_every_row(broken: impl Fn(RowId, &'static WordRow) -> Vec<String>) {
    let wrong: Vec<String> = all()
        .flat_map(|(id, row)| {
            let name = format!("{}: {}", row.place.name(), row.words.join(", "));
            broken(id, row)
                .into_iter()
                .map(move |what| format!("{name}: {what}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
