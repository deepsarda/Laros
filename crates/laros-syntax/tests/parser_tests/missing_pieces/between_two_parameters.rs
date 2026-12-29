//! A comma forgotten between two parameters. A record's fields may stand on a line each without one, so
//! parameters are often written that way. Each forgotten comma is one error behind the parameter in front of
//! it, and the parameter behind it is read as if the comma were there: "an error node where the text breaks
//! off, and everything around it intact" (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S021},
};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_errors, at, diag, place_behind};

/// The text of `marked`, where `«»` stands for each forgotten comma, and their errors.
fn without_commas(marked: &str) -> (String, Vec<Diag>) {
    let mut pieces = marked.split("«»");
    let mut text = pieces.next().expect("a piece").to_owned();
    let mut errors = Vec::new();
    for piece in pieces {
        let end = text.len();
        let place = place_behind(&text, end);
        errors.push(diag(S020::Comma { place }, end..end, "").safe(","));
        text.push_str(piece);
    }
    (text, errors)
}

#[test]
fn each_parameter_behind_a_forgotten_comma_is_there_with_one_error_for_the_comma() {
    for marked in [
        "function string f(string a«» string b) { return a + b }\n",
        "component X(\n  string title«»\n  string sub\n) {\n  <p>@{title}@{sub}</p>\n}\n",
        "component X(\n  string title«»\n  number size = 1«»\n  Markup? children = null\n) { <p>a</p> }\n",
        "union Shape =\n  | Rect(\n    number width«»\n    number height\n  )\n  | Circle(number r)\n",
        "interface Shop {\n  function number price(string id«» number count)\n  function void stop()\n}\n",
        "component X(\n  void changed(number v«» string w),\n  string sub\n) { <p>@{sub}</p> }\n",
        "component X(\n  string a«»\n  void done()«»\n  void stop()\n) { <p>@{a}</p> }\n",
        "tag User(string id«» string name)\n",
    ] {
        let (input, errors) = without_commas(marked);
        let meant = marked.replace("«»", ",");
        // Errors on one line show as one, so each forgotten comma here stands on a line of its own.
        assert_reads_as(Entry::File, &input, &meant, &[], &errors);
    }
}

/// What looks like the next parameter may be the code below then, or the next function.
#[test]
fn a_list_of_parameters_with_no_end_is_one_error_at_its_parenthesis_and_no_comma_is_missing() {
    let (open, close) = ("(", ")");
    let line = "3".to_owned();
    let cases: [(&str, Message); 2] = [
        (
            "component X(\n  string title\n  string sub\n{\n  <p>@{title}</p>\n}\n",
            S021::BracketSomeLinesAbove { open, close, line }.into(),
        ),
        (
            "interface Shop {\n  function void a(string id\n  function void b(string id)\n}\n",
            S021::Bracket { open, close }.into(),
        ),
    ];
    for (input, message) in cases {
        let error = diag(message, at(input, "(", 0), "(").with_its_edit(Entry::File, input);
        assert_errors(Entry::File, input, &[error]);
    }
}

/// With no comma, its `( … )` isn't read as a lambda's parameters.
#[test]
fn a_comma_forgotten_in_a_lambda_is_one_error_at_the_first_name() {
    let input = "x = xs.reduce(0, (number a number b) => a + b)\ny = 1\n";
    let found = NoteId::Quoted.with(["a"]);
    let name = at(input, "a number", 0).start;
    let error = diag(S020::Leftover { found }, name..name + 1, "a");
    assert_errors(Entry::Body, input, &[error]);
}
