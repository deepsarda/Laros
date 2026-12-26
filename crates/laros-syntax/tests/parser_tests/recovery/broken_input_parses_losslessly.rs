//! Inputs that once panicked the parser, or that it once never finished. Each parses to a lossless
//! tree whose every token and diagnostic range sits on a character boundary ([`crate::check`]
//! asserts both), with exactly the errors the recovery rules give (Compiler → 10. The front end →
//! The parser → Recovery): one for each thing really broken, and none that follows from another.

use laros_diagnostics::{
    NoteId,
    messages::{S004, S021, S043, S046, S072, S117},
};

use super::open_strings_in_brackets::left_open;
use super::{mistakes, one_for_each_line};
use crate::{Diag, Entry, at, behind, check, diag};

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
                diag(S021::Brace {}, at(input, "{", 0), "{"),
                diag(
                    S021::Bracket {
                        open: "(",
                        close: ")"
                    },
                    at(input, "(", 1),
                    "("
                ),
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

/// `S072` at `written`, a statement that a file's top level can't hold.
fn to_do(input: &str, written: &str) -> Diag {
    diag(S072::ToDo {}, at(input, written, 0), written)
}

/// `S072` at `written`, which no component or function can hold either.
fn unfinished(input: &str, written: &str) -> Diag {
    diag(S072::Unfinished {}, at(input, written, 0), written)
}

/// A `{` at the very end of the file, after code or after text a string swallowed: once a string
/// ended with its line, looking for the block it opened never got past the end.
#[test]
fn a_brace_that_ends_the_file_is_part_of_its_lines_one_error() {
    type AtTheTop = fn(&str, &str) -> Diag;
    const TO_DO: AtTheTop = to_do;
    const UNFINISHED: AtTheTop = unfinished;
    for (input, broken) in [
        ("after(500ms) {\n", vec![(TO_DO, "after(500ms) {")]),
        ("x `run(() => {\n", vec![(TO_DO, "x `run(() => {")]),
        ("x `if (a) {\n", vec![(TO_DO, "x `if (a) {")]),
        ("if (a == \"abc) {\n", vec![(TO_DO, "if (")]),
        ("match (s) { 1 => {\n", vec![(TO_DO, "match (s) {")]),
        // A message of the compiler, pasted into a file.
        (
            "error: Laros has no `setTimeout`.\n       Use `after(500ms) {\n",
            vec![
                (UNFINISHED, "error: Laros has no `setTimeout`."),
                (TO_DO, "Use `after(500ms) {"),
            ],
        ),
    ] {
        let expected: Vec<Diag> = broken
            .iter()
            .map(|&(error, written)| error(input, written))
            .collect();
        assert_eq!(check(Entry::File, input).diags, expected, "{input}");
    }
    // The string is a mistake on a line of its own.
    let input = "match (s) {\n \"abc => {\n";
    let expected = [to_do(input, "match (s) {"), left_open(input, 0)];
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
            to_do(input, "c {"),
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
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")"
                },
                at(input, "(", 1),
                "("
            )
            .safe_over(behind(input, "(", 1), ")"),
            diag(
                S021::BracketSomeLinesAbove {
                    open: "{",
                    close: "}",
                    line: 6
                },
                at(input, "{", 1),
                "{"
            ),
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
        diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )
        .safe_over(behind(input, "{", 0), ")"),
        diag(
            S021::Bracket {
                open: "{",
                close: "}",
            },
            at(input, "{", 0),
            "{",
        )
        .safe_over(behind(input, "{", 0), "}"),
        left_open(input, 0),
        diag(S117 {}, at(input, "import", 0), "import"),
    ];
    let checked = check(Entry::File, input);
    assert_eq!(mistakes(&checked), errors);
    // The two brackets are on one line, which shows the first.
    assert_eq!(checked.diags, one_for_each_line(input, errors.to_vec()));
}
