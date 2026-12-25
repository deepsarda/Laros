//! Inputs that once panicked the parser, or that it once never finished. Each parses to a lossless
//! tree whose every token and diagnostic range sits on a character boundary ([`crate::check`]
//! asserts both), with exactly the errors the recovery rules give (Compiler → 10. The front end →
//! The parser → Recovery): one for each thing really broken, and none that follows from another.

use laros_diagnostics::{
    Arg, Code, NoteId,
    messages::{S004, S021, S043, S046, S072, S117},
};

use super::open_strings_in_brackets::left_open;
use super::{mistakes, one_for_each_line};
use crate::{Diag, Entry, at, check, diag};

fn never_closed(input: &str, opener: &str, nth: usize, fix: impl Into<Arg>) -> Diag {
    diag(
        S021 {
            open: opener,
            close: fix,
        },
        at(input, opener, nth),
        opener,
    )
}

/// An annotation's `(` left open at the end of its line ends there, with one error at the
/// `(` (rule 3: a broken statement ends at its line), and the function's `{`, open at the end of
/// the file, is really never closed too: one error at each, the inner one first, as with any
/// two braces open at the end of a file. A line break after the last `"` changes nothing: it's
/// trivia at the end of the file.
#[test]
fn an_annotations_call_open_at_the_end_of_the_file_is_its_error_and_the_functions() {
    for input in [
        "function void f() {\n  @deprecated(\"x\"\n",
        "function void f() {\n  @deprecated(\"x\"",
    ] {
        assert_eq!(
            check(Entry::File, input).diags,
            [
                never_closed(input, "{", 0, NoteId::CloseBlock),
                never_closed(input, "(", 1, NoteId::Quoted.with([")"])),
            ],
            "{input:?}"
        );
    }
}

/// A comment never closed after an annotation in a component's body swallows the rest of the
/// file, and its one error is the only one: the annotation's missing declaration and the
/// component's `{` are comment text (Lexical structure → Comments; The lexers → Errors the
/// lexer finds: "A comment never closed": "one error at its `<!--`").
#[test]
fn a_comment_open_after_an_annotation_in_a_component_is_the_only_error() {
    let input = "component C() {\n  @a <!-- note\n";
    assert_eq!(
        check(Entry::File, input).diags,
        [diag(S004 {}, at(input, "<!--", 0), "<!--")]
    );
}

/// `<é3x>`: a letter outside ASCII starts the tag's name, which is still one name, with one
/// error over all of it (The lexers → Errors the lexer finds: "One name, with the error"), on
/// character boundaries. The element is then really left open where the component's `}`
/// closes the block around it, which is its own error at the tag (Markup → Tags, rule 5), as
/// for `<div>hi` there, and the one that the line shows.
#[test]
fn a_tag_name_starting_outside_ascii_is_one_name_on_character_boundaries() {
    let input = "component C() {\n  <é3x>hi\n}";
    let checked = check(Entry::File, input);
    let places = |diags: &[Diag]| -> Vec<_> {
        let places = diags.iter().map(|d| (d.code, d.at.clone()));
        places.collect()
    };
    let expected = [
        (Code::S082, at(input, "<é3x", 0)),
        (Code::S013, at(input, "é3x", 0)),
    ];
    assert_eq!(places(&mistakes(&checked)), expected);
    assert_eq!(places(&checked.diags), expected[..1]);
}

/// For a statement, or a value, that a file's top level can't hold.
const MOVE_IT: NoteId = NoteId::MoveIntoWhatUsesIt;

/// For what no component or function can hold either.
const DECLARE_IT: NoteId = NoteId::RemoveItOrDeclare;

/// Text a file's top level can't hold: `written`, the first line of it or its first word.
fn not_at_the_top(input: &str, (written, fix): (&str, NoteId)) -> Diag {
    diag(
        S072 {
            found: written,
            fix,
        },
        at(input, written, 0),
        written,
    )
}

/// A `{` at the very end of the file, after code or after text a string swallowed: once a string
/// ended with its line, looking for the block it opened never got past the end.
#[test]
fn a_brace_that_ends_the_file_is_part_of_its_lines_one_error() {
    for (input, broken) in [
        ("after(500ms) {\n", vec![("after(500ms) {", MOVE_IT)]),
        ("x `run(() => {\n", vec![("x `run(() => {", MOVE_IT)]),
        ("x `if (a) {\n", vec![("x `if (a) {", MOVE_IT)]),
        ("if (a == \"abc) {\n", vec![("if", MOVE_IT)]),
        ("match (s) { 1 => {\n", vec![("match", MOVE_IT)]),
        // A message of the compiler, pasted into a file.
        (
            "error: Laros has no `setTimeout`.\n       Use `after(500ms) {\n",
            vec![
                ("error: Laros has no `setTimeout`.", DECLARE_IT),
                ("Use `after(500ms) {", MOVE_IT),
            ],
        ),
    ] {
        let expected: Vec<Diag> = broken
            .iter()
            .map(|&line| not_at_the_top(input, line))
            .collect();
        assert_eq!(check(Entry::File, input).diags, expected, "{input}");
    }
    // The string is a mistake on a line of its own.
    let input = "match (s) {\n \"abc => {\n";
    let expected = [
        not_at_the_top(input, ("match", MOVE_IT)),
        left_open(input, 0),
    ];
    assert_eq!(check(Entry::File, input).diags, expected);
}

#[test]
fn a_string_left_open_before_a_brace_that_ends_the_file_is_the_one_error() {
    for input in ["run(\"abc, () => {\n", "function\n \"){\n", "\"){\n"] {
        assert_eq!(
            check(Entry::File, input).diags,
            [left_open(input, 0)],
            "{input}"
        );
    }
    for (input, string) in [
        ("number n = `if (a) 1 else {\n", "`if (a) 1 else {"),
        ("`match (s) { _ => {\n", "`match (s) { _ => {"),
        ("x = f(`{\n", "`{"),
    ] {
        assert_eq!(
            check(Entry::File, input).diags,
            [diag(
                S043 {
                    found: string,
                    words: NoteId::Backticks,
                    or: NoteId::OrBetweenTripleQuotes
                },
                at(input, string, 0),
                string
            )],
            "{input}"
        );
    }
}

/// The hole ends at its line, since no `}` and quote below close it, and the line below it is
/// broken on its own.
#[test]
fn a_hole_left_open_above_a_brace_that_ends_the_file_is_one_error_and_the_brace_another() {
    let input = "\"a @{b +\nc {\n";
    assert_eq!(
        check(Entry::File, input).diags,
        [
            diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{"),
            not_at_the_top(input, ("c {", MOVE_IT)),
        ]
    );
}

/// Each bracket that the lines below never close is an error of its own, and what stands inside
/// it is still read as its list's.
#[test]
fn a_call_left_open_above_a_string_left_open_is_an_error_at_each() {
    let input = "function void f() {\n  g(\n  {\n    a: \"){\n    b: 1\n}\n";
    assert_eq!(
        check(Entry::File, input).diags,
        [
            never_closed(input, "(", 1, NoteId::Quoted.with([")"])),
            never_closed(input, "{", 1, NoteId::Quoted.with(["}"])),
            left_open(input, 0),
        ]
    );
}

/// An `import` starts a file's item wherever a line starts with it, so the brackets above it end
/// there, and the search for what closes them never went back over the string.
#[test]
fn an_import_below_a_string_and_a_call_left_open_is_an_item_of_the_file() {
    let input = "d({\n\"\nimport \"./a.css\"\n";
    let errors = [
        never_closed(input, "(", 0, NoteId::Quoted.with([")"])),
        never_closed(input, "{", 0, NoteId::Quoted.with(["}"])),
        left_open(input, 0),
        diag(S117 {}, at(input, "import", 0), "import"),
    ];
    let checked = check(Entry::File, input);
    assert_eq!(mistakes(&checked), errors);
    // The two brackets are on one line, which shows the first.
    assert_eq!(checked.diags, one_for_each_line(input, errors.to_vec()));
}
