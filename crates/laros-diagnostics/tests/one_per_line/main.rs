//! Which errors of a file people see: "A line shows one error", and one place chooses which it is
//! (`docs/errors.md`, One error for a line).
//!
//! The examples write each error that was found as its code and the whole text, with `«»` around the part
//! it's about, or `«»` alone where something is missing. What an error says plays no part in the choice, so
//! these have no words and are never printed. Only that a word has a row in the table counts, so its
//! error is made from the row.

mod every_choice;
mod words_that_give_way;

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{
    Anchor, Diagnostic, LineMap, Message,
    messages::{F007, F020, F034, F059, S020, S021, S159},
    one_per_line,
    words::{self, Place},
};

fn file() -> FilePath {
    FilePath::new("lib/a.lr").expect("a valid path")
}

/// The codes of the errors here, in place of the compiler's own `Code`: a test can't name one that has no
/// message in [`Self::message`].
#[derive(Clone, Copy)]
enum Code {
    F007,
    F020,
    F034,
    F059,
    S020,
    S021,
    S159,
}

impl Code {
    fn message(self) -> Message {
        match self {
            Self::F007 => F007::Unknown { name: "" }.into(),
            Self::F020 => F020 {
                found: "",
                right: "",
                kind: "",
            }
            .into(),
            Self::F034 => F034::Unknown { name: "" }.into(),
            Self::F059 => F059 {
                what: "",
                example: "",
            }
            .into(),
            Self::S020 => S020 {
                expected: "",
                found: "",
                fix: "",
            }
            .into(),
            Self::S021 => S021 {
                open: "",
                close: "",
            }
            .into(),
            Self::S159 => S159 { word: "", fix: "" }.into(),
        }
    }
}

fn error(code: Code, anchor: Anchor) -> Diagnostic {
    Diagnostic::new(code.message(), anchor)
}

fn anchor(start: usize, end: usize) -> Anchor {
    let offset = |at: usize| u32::try_from(at).expect("a short text").into();
    Anchor::Syntax {
        file: file(),
        range: TextRange::new(offset(start), offset(end)),
    }
}

fn error_at(code: Code, start: usize, end: usize) -> Diagnostic {
    error(code, anchor(start, end))
}

fn repeating(error: Diagnostic) -> Diagnostic {
    Diagnostic {
        repeats: true,
        ..error
    }
}

/// The `«»` of `marked`, what stands in it, and the text without it.
fn read_mark(marked: &str) -> (Anchor, &str, String) {
    let (before, rest) = marked.split_once('«').expect("a `«`");
    let (inside, after) = rest.split_once('»').expect("a `»`");
    let anchor = anchor(before.len(), before.len() + inside.len());
    (anchor, inside, [before, inside, after].concat())
}

/// The error `code` at the `«»` of `marked`, and the text without them.
fn read((code, marked): (Code, &str)) -> (Diagnostic, String) {
    let (anchor, _, text) = read_mark(marked);
    (error(code, anchor), text)
}

fn choose(found: Vec<Diagnostic>, text: &str) -> Vec<Diagnostic> {
    one_per_line(
        found,
        |error| error.anchor.direct_range(),
        &LineMap::new(text),
    )
}

/// The error of the table's row for the word at the `«»` of `marked`, and the text without them.
#[track_caller]
fn read_word(place: Place, marked: &str) -> (Diagnostic, String) {
    let (anchor, word, text) = read_mark(marked);
    let row = words::row(word, place).unwrap_or_else(|| panic!("no row for `{word}`"));
    (Diagnostic::of_word(row, word, anchor), text)
}

/// Asserts that of the errors `found` in one text, those of `shown` are shown, in that order, whichever
/// was found first.
#[track_caller]
fn assert_shown(found: &[(Code, &str)], shown: &[(Code, &str)]) {
    let read_all = |errors: &[(Code, &str)]| errors.iter().copied().map(read).collect();
    assert_shown_of(read_all(found), read_all(shown));
}

/// [`assert_shown`], for errors that are made already, each with its text.
#[track_caller]
fn assert_shown_of(found: Vec<(Diagnostic, String)>, shown: Vec<(Diagnostic, String)>) {
    let (mut found, texts): (Vec<Diagnostic>, Vec<String>) = found.into_iter().unzip();
    let (shown, of_shown): (Vec<Diagnostic>, Vec<String>) = shown.into_iter().unzip();
    let text = &texts[0];
    assert!(texts.iter().chain(&of_shown).all(|other| other == text));
    for _ in 0..found.len() {
        assert_eq!(choose(found.clone(), text), shown, "{text}");
        found.reverse();
        assert_eq!(choose(found.clone(), text), shown, "{text}");
        found.reverse();
        found.rotate_left(1);
    }
}

#[test]
fn a_file_without_errors_shows_none() {
    assert_eq!(choose(Vec::new(), "string s = \"a\"\n"), []);
    assert_eq!(choose(Vec::new(), ""), []);
}

#[test]
fn the_first_error_of_a_line_is_shown_and_each_line_has_its_own() {
    assert_shown(
        &[
            (Code::S159, "f(a «===» b, x++)\ng(y++)\nh(z)\n"),
            (Code::S159, "f(a === b, x«++»)\ng(y++)\nh(z)\n"),
            (Code::S159, "f(a === b, x++)\ng(y«++»)\nh(z)\n"),
            (Code::F007, "f(a === b, x++)\ng(y++)\nh(«z»)\n"),
        ],
        &[
            (Code::S159, "f(a «===» b, x++)\ng(y++)\nh(z)\n"),
            (Code::S159, "f(a === b, x++)\ng(y«++»)\nh(z)\n"),
            (Code::F007, "f(a === b, x++)\ng(y++)\nh(«z»)\n"),
        ],
    );
}

/// The name stands first on its line, and is shown on the next run.
#[test]
fn an_error_in_the_writing_comes_before_a_name_that_nothing_declares() {
    assert_shown(
        &[
            (Code::F007, "f(«nope», a === b)\n"),
            (Code::S159, "f(nope, a «===» b)\n"),
        ],
        &[(Code::S159, "f(nope, a «===» b)\n")],
    );
}

/// "A word that has a row in the tables counts like a syntax error, also where only the name lookup finds
/// it": a value's and a type's.
#[test]
fn a_word_of_another_language_counts_as_an_error_in_the_writing() {
    let lambda = read_word(Place::Name, "f(«lambda» v: v + 1)\n");
    assert_shown_of(
        vec![
            lambda.clone(),
            read((Code::S020, "f(lambda «v»: v + 1)\n")),
            read((Code::F007, "f(lambda v: «v» + 1)\n")),
        ],
        vec![lambda],
    );
    let hash_map = read_word(Place::Type, "f(nope, («HashMap» m) => m)\n");
    assert_shown_of(
        vec![
            read((Code::F007, "f(«nope», (HashMap m) => m)\n")),
            hash_map.clone(),
        ],
        vec![hash_map],
    );
}

/// The code of an error for a word may be that of a name declared nowhere too, which has no row.
#[test]
fn an_unknown_name_with_the_code_of_a_word_counts_as_a_name() {
    let code = Code::F034;
    assert_eq!(code.message().code(), Place::Type.code());
    assert_shown(
        &[
            (Code::F007, "f(«nope», (Nothing m) => m)\n"),
            (code, "f(nope, («Nothing» m) => m)\n"),
        ],
        &[(Code::F007, "f(«nope», (Nothing m) => m)\n")],
    );
    assert_shown(
        &[
            (code, "f((«Nothing» m) => m, a === b)\n"),
            (Code::S159, "f((Nothing m) => m, a «===» b)\n"),
        ],
        &[(Code::S159, "f((Nothing m) => m, a «===» b)\n")],
    );
}

#[test]
fn of_two_errors_that_start_together_the_longer_is_shown() {
    assert_shown(
        &[(Code::S020, "f(«a» b c)\n"), (Code::S021, "f(«a b c)»\n")],
        &[(Code::S021, "f(«a b c)»\n")],
    );
}

/// The name is missing before the `{`, and that the `{` is left open is the later mistake. It still stands
/// for what's inside it on the lines below.
#[test]
fn what_is_missing_is_shown_before_what_follows_it_at_the_same_place() {
    assert_shown(
        &[
            (Code::S020, "class «»{\n  a === b\n"),
            (Code::S021, "class «{\n  a === b\n»"),
            (Code::S159, "class {\n  a «===» b\n"),
        ],
        &[(Code::S020, "class «»{\n  a === b\n")],
    );
}

#[test]
fn an_error_over_several_lines_stands_for_all_errors_inside_it() {
    assert_shown(
        &[
            (Code::S021, "«f(\n  a === b,\n  nope\n»g(x++)\n"),
            (Code::S159, "f(\n  a «===» b,\n  nope\ng(x++)\n"),
            (Code::F007, "f(\n  a === b,\n  «nope»\ng(x++)\n"),
            (Code::S159, "f(\n  a === b,\n  nope\ng(x«++»)\n"),
        ],
        &[
            (Code::S021, "«f(\n  a === b,\n  nope\n»g(x++)\n"),
            (Code::S159, "f(\n  a === b,\n  nope\ng(x«++»)\n"),
        ],
    );
}

/// The error of an unknown component is at the whole element. What's wrong in there is a mistake of its own,
/// so a page isn't left without its other errors until the component is there.
#[test]
fn an_unknown_component_hides_no_error_on_the_lines_inside_it() {
    let shown = [
        (
            Code::F007,
            "«<Nope>\n  @{a === b} @{nope}\n  @{nope}\n</Nope>»\n",
        ),
        (
            Code::S159,
            "<Nope>\n  @{a «===» b} @{nope}\n  @{nope}\n</Nope>\n",
        ),
        (
            Code::F007,
            "<Nope>\n  @{a === b} @{nope}\n  @{«nope»}\n</Nope>\n",
        ),
    ];
    let behind_another = (
        Code::F007,
        "<Nope>\n  @{a === b} @{«nope»}\n  @{nope}\n</Nope>\n",
    );
    let [component, sign, name] = shown;
    assert_shown(&[component, sign, behind_another, name], &shown);
}

/// `f(` is marked up to its line's end, and what's missing on the next line stands right behind the mark.
#[test]
fn what_is_missing_right_behind_an_error_is_not_inside_it() {
    assert_shown(
        &[(Code::S021, "«f(a\n»)\n"), (Code::S020, "f(a\n«»)\n")],
        &[(Code::S021, "«f(a\n»)\n"), (Code::S020, "f(a\n«»)\n")],
    );
}

/// Only a mistake that's found twice at one place and is of one kind is told apart by the order.
#[test]
fn of_two_errors_with_the_same_text_the_one_found_first_is_shown() {
    let text = "f(a b)\n";
    let (one, other) = (error_at(Code::S020, 4, 5), error_at(Code::S159, 4, 5));
    let both = vec![one.clone(), other.clone()];
    assert_eq!(choose(both, text), std::slice::from_ref(&one));
    let both = vec![other.clone(), one];
    assert_eq!(choose(both, text), [other]);
}

#[test]
fn an_error_that_only_repeats_another_is_shown_where_the_file_has_no_other() {
    let text = "f(a b)\ng(c d)\nh(e)\n";
    let own = error_at(Code::F007, 16, 17);
    let repeats = [
        repeating(error_at(Code::S020, 4, 5)),
        repeating(error_at(Code::S020, 9, 10)),
        repeating(error_at(Code::S159, 11, 12)),
    ];
    let mut all = repeats.to_vec();
    all.push(own.clone());
    assert_eq!(choose(all, text), [own]);
    assert_eq!(choose(repeats.to_vec(), text), repeats[..2]);
}

/// A file in the wrong folder has no line that its error could share.
#[test]
fn every_error_about_no_text_is_shown_before_the_others() {
    let text = "f(a b)\n";
    let of_file = error(Code::F007, Anchor::File(file()));
    let of_project = error(Code::S020, Anchor::Project);
    let (first, second) = (error_at(Code::S020, 2, 3), error_at(Code::S020, 4, 5));
    assert_eq!(
        choose(
            vec![second, of_file.clone(), first.clone(), of_project.clone()],
            text
        ),
        [of_file, of_project, first]
    );
}

/// That a `page.lr` has no page may only follow from another mistake, wherever that is. The error has no line
/// that the other could share, and waits all the same: "Repeats are shown only in a file where nothing else
/// was found".
#[test]
fn an_error_about_the_whole_file_that_may_follow_from_another_waits_for_all_others() {
    let text = "f(a b)\n";
    let waiting = repeating(error(Code::F059, Anchor::File(file())));
    for other in [
        error_at(Code::S020, 2, 3),
        error_at(Code::F007, 4, 5),
        error(Code::F020, Anchor::File(file())),
        error(Code::S020, Anchor::Project),
    ] {
        let both = vec![waiting.clone(), other.clone()];
        assert_eq!(choose(both, text), std::slice::from_ref(&other));
        let both = vec![other.clone(), waiting.clone()];
        assert_eq!(choose(both, text), [other]);
    }
    assert_eq!(
        choose(vec![waiting.clone()], text),
        std::slice::from_ref(&waiting)
    );
    // Neither of two that wait stands for the other.
    let on_a_line = repeating(error_at(Code::S020, 2, 3));
    assert_eq!(
        choose(vec![on_a_line.clone(), waiting.clone()], text),
        [waiting, on_a_line]
    );
}

/// A line ends at `\n` alone, whatever stands before it, and the last one needs no end.
#[test]
fn lines_are_told_apart_by_their_line_feeds() {
    for end in ["\n", "\r\n", " // é 👋\n"] {
        let text = format!("a{end}b");
        let second = text.len() - 1;
        let both = vec![
            error_at(Code::S020, 0, 1),
            error_at(Code::S020, second, second + 1),
        ];
        assert_eq!(choose(both.clone(), &text), both, "{text:?}");
    }
}
