//! What the errors of these tests say, by the names that the messages have in the table. Most tests need
//! only the word that's filled in.

use laros_diagnostics::messages::{S020, S021, S065};
use laros_diagnostics::{Arg, Message, NoSource, NoteId};

/// Whether the reader may have meant one of several things: the help has a line for each.
pub(super) fn has_several_meanings(message: &Message) -> bool {
    message.help(&NoSource).lines().count() > 1
}

/// Where a sign or a word is missing.
#[derive(Debug, Clone, Copy)]
pub(super) enum Place {
    /// Behind a name, a word or a number.
    After(&'static str),
    AfterThisText,
    /// Behind anything else.
    Here,
}

impl From<Place> for Arg {
    fn from(place: Place) -> Self {
        match place {
            Place::After(word) => NoteId::AfterWord.with([word]),
            Place::AfterThisText => NoteId::AfterThisText.into(),
            Place::Here => NoteId::Here.into(),
        }
    }
}

fn after_the_sign(sign: &str, what: NoteId) -> Message {
    S065::Value { sign, what }.into()
}

pub(super) fn value(sign: &str) -> Message {
    after_the_sign(sign, NoteId::MissingValue)
}

pub(super) fn a_type(sign: &str) -> Message {
    after_the_sign(sign, NoteId::MissingType)
}

pub(super) fn a_case(sign: &str) -> Message {
    after_the_sign(sign, NoteId::MissingCase)
}

pub(super) fn percentage(digits: &str) -> Message {
    S065::Percentage { digits }.into()
}

/// `before` is a name in backquotes, or "this value".
pub(super) fn after_a_dot(before: &str) -> Message {
    S020::AfterADot { before }.into()
}

fn close_of(open: &str) -> &'static str {
    match open {
        "(" => ")",
        "[" => "]",
        "{" => "}",
        other => panic!("{other} is no bracket"),
    }
}

pub(super) fn never_closed(open: &str) -> Message {
    let close = close_of(open);
    S021::Bracket { open, close }.into()
}

/// The same, where the gap is some lines further down, above `line`.
pub(super) fn never_closed_above(open: &str, line: usize) -> Message {
    S021::BracketSomeLinesAbove {
        open,
        close: close_of(open),
        line: line.to_string(),
    }
    .into()
}

pub(super) fn types_never_closed() -> Message {
    S021::Types {}.into()
}

pub(super) fn a_bracket(missing: &str, place: Place) -> Message {
    S020::Bracket { missing, place }.into()
}

pub(super) fn a_comma(place: Place) -> Message {
    S020::Comma { place }.into()
}

pub(super) fn a_comma_or_a_new_line(place: Place) -> Message {
    S020::CommaOrNewLine { place }.into()
}

pub(super) fn a_colon(place: Place) -> Message {
    S020::Colon { place }.into()
}

pub(super) fn an_arrow(place: Place) -> Message {
    S020::Arrow { place }.into()
}

pub(super) fn a_word(word: &str, place: Place) -> Message {
    S020::Word { word, place }.into()
}

/// `wrong` does in another language, or elsewhere in Laros, what `right` does here.
pub(super) fn this_instead(right: &str, wrong: &str) -> Message {
    S020::Instead { right, wrong }.into()
}

pub(super) fn no_name(kind: &str, example: &str) -> Message {
    S020::Name { kind, example }.into()
}

/// The `*` of an import, which stands for everything.
pub(super) fn no_name_for_everything() -> Message {
    S020::NameForEverything {}.into()
}

pub(super) fn only_a_type(kind: &str) -> Message {
    S020::NameAfterAType { kind }.into()
}

pub(super) fn mut_of_a_parameter() -> Message {
    S020::MutInFrontOfAParameter {}.into()
}

pub(super) fn no_path() -> Message {
    S020::Path {}.into()
}

pub(super) fn no_content_path() -> Message {
    S020::ContentPath {}.into()
}

/// `found` is a sign, a word or a number in backquotes, "This text" or "This".
pub(super) fn does_not_fit(found: &str) -> Message {
    S020::Leftover { found }.into()
}

pub(super) fn nothing_to_insert() -> Message {
    S065::ValueInPage {}.into()
}

pub(super) fn no_test(word: &str, example: &str) -> Message {
    S065::Test { word, example }.into()
}

pub(super) fn no_value_to_match() -> Message {
    S065::ValueOfAMatch {}.into()
}

pub(super) fn no_value_of_an_if() -> Message {
    S065::ValueOfAnIf {}.into()
}
