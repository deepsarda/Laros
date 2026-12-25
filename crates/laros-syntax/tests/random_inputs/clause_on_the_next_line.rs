//! A declaration as other languages write it, whose `extends`, `implements`, `where` or `:` stands on
//! the line below its name, inside something that nothing closes: what somebody has while still typing.
//! The line break ends what was left open, and the parser had read ahead to the clause below. It once
//! went on to that clause, past the end, and stood still there for good.

use laros_diagnostics::{Message, NoSource, NoteId, messages::S021};
use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_input;
use crate::invariants::{errors_of, shown};
use crate::printed::Printer;

const WORDS: [&str; 6] = ["enum", "class", "struct", "protocol", "trait", "interface"];

const CLAUSES: [&str; 4] = ["extends A", "implements A", "where T: A", ": A"];

/// The open hole is the one mistake to mend first, so its error is the only one that's shown, and
/// neither the declaration nor the clause below shows one.
///
/// The exact errors of a hole in code, as in `component C() {⏎  @{class S⏎  extends A⏎}`, are still to
/// come, since two of today's are wrong. The clause has one of its own, which calls it text in the
/// wrong place. And the `@{` has two, to close it and to leave it out, where leaving it out mends both.
/// Until then the test below holds that form to every other property.
#[test]
fn a_declaration_in_an_open_hole_of_markup_has_the_holes_error_alone() {
    let places = [
        ("body", "x = <p a=@{", "\n"),
        ("content", "<p>@{", "\n</p>\n"),
    ];
    for (entry, before, after) in places {
        let hole = before.len() - 2..before.len();
        let says = Message::from(S021 {
            open: "@{",
            close: NoteId::CloseHole,
        });
        let expected = [(
            says.code(),
            hole,
            says.text(&NoSource),
            says.help(&NoSource),
        )];
        for word in WORDS {
            for clause in CLAUSES {
                let text = format!("{before}{word} S\n  {clause}{after}");
                assert_passes(&Input::one(entry, text.as_str()), check_input);

                let (parsed, errors) = errors_of(entry, &text);
                let printer = Printer::new(&parsed, &text);
                let errors: Vec<_> = shown(&errors, &text)
                    .iter()
                    .map(|error| {
                        let range = error.anchor.direct_range();
                        let range = range.expect("a syntax error is anchored at text").into();
                        (
                            error.code(),
                            range,
                            printer.message(error),
                            printer.fix(error),
                        )
                    })
                    .collect();
                assert_eq!(errors, expected, "{text:?}");
            }
        }
    }
}

/// The same declarations, some with a type parameter or a body, wherever else one may stand, with
/// what's around them closed and open.
#[test]
fn a_declaration_with_its_clause_on_the_next_line_keeps_every_property_wherever_it_stands() {
    let places = [
        ("file", "", "\n"),
        ("file", "component C() {\n  ", "\n}\n"),
        ("file", "component C() {\n  ", ""),
        ("file", "component C() {\n  @{", "\n}\n"),
        ("file", "component C() {\n  <p>@{", ""),
        ("body", "", "\n"),
        ("body", "if (a) {\n  ", ""),
        ("body", "f(", "\n"),
        ("body", "x = [", "\n"),
        ("body", "match (a) {\n  1 => { ", ""),
        ("body", "match (a) {\n  b if ", "\n"),
        ("body", "<A b=@{", ""),
        ("content", "<p>@{", "}</p>"),
        ("content", "<p>@{", ""),
        ("content", "<p>", "</p>"),
        ("match arms", "b if ", "\n"),
    ];
    for (entry, before, after) in places {
        for word in WORDS {
            let mut files = Vec::new();
            for clause in CLAUSES {
                for parameters in ["", "<T>"] {
                    for body in ["", " {\n  b\n}"] {
                        let text = format!("{before}{word} S{parameters}\n{clause}{body}{after}");
                        files.push((entry.to_owned(), text));
                    }
                }
            }
            assert_passes(&Input { files }, check_input);
        }
    }
}

/// The texts that random runs found, whole or cut down.
#[test]
fn a_clause_on_the_next_line_never_stops_the_parser() {
    for (entry, text) in [
        ("body", "@{enum S\nwhere T:"),
        ("file", "component{enum S\nwhere T:"),
        ("body", "(){enum e<\nwhere T:"),
        ("body", "()=>{enum C\n:h"),
        ("body", "<A b=@{enum Shape<T>\nwhere\n    T: Iterat"),
        ("content", "@{enum h<\nwhere T:"),
        ("content", "@{class R\nextends r{}"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}
