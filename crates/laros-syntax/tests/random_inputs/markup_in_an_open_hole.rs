//! A hole that's left open in a string or in a quoted attribute, with the beginning of some markup in it,
//! as while somebody is still writing. The code in a hole ends with its line, or before the quote of the
//! text around it (Lexical structure → Strings, rule 5). The markup in it is read up to there too, so
//! nothing may look for the rest of a tag behind that end: `f("${</g:"` once ended the program with a
//! panic. Not random at all: each beginning, in each kind of text, with each end behind it.

use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::check_input;
use crate::invariants::errors_in_place;

/// The entry, what stands before the hole, the quote that ends the text around it, and what's below the
/// hole's line: the rest of that text, where it goes on over lines, and correct code.
const PLACES: [(&str, &str, &str, &str); 8] = [
    ("body", "f(\"", "\"", "\nnumber n = 1\n"),
    ("file", "string s = \"a ", "\"", "\nnumber n = 1\n"),
    (
        "file",
        "string s = \"\"\"\n  a ",
        "\"",
        "\n  b\n  \"\"\"\nnumber n = 1\n",
    ),
    ("body", "f('", "'", "\nnumber n = 1\n"),
    ("body", "f(`", "`", "\nnumber n = 1\n"),
    ("body", "f\"", "\"", "\nnumber n = 1\n"),
    ("content", "<p title=\"", "\"", "\n<b>a</b>\n"),
    (
        "file",
        "component C() {\n  <p title=\"a ",
        "\"",
        "\n}\nnumber n = 1\n",
    ),
];

/// The sign of a hole, and the one that JavaScript has.
const SIGNS: [&str; 2] = ["@{", "${"];

/// Beginnings of markup, each cut off somewhere else, and strings in the hole with a hole of their own.
const MARKUP: [&str; 56] = [
    "<",
    "</",
    "</g",
    "</g:",
    "</g+",
    "</g a",
    "</g a=",
    "</g //",
    "</g /*",
    "<!--",
    "<!",
    "<>",
    "<g",
    "<g:",
    "<g/",
    "<g a",
    "<g a=",
    "<g a=\"",
    "<g a='",
    "<g a=@{",
    "<g a={",
    "<g a=1",
    "<g a:",
    "<g //",
    "<g /*",
    "<g a //",
    "<g a=1 /*",
    "<g>",
    "<g>a",
    "<g></",
    "<g></g",
    "<g></g:",
    "<g></g+",
    "<g>@",
    "<g>@{",
    "<g>@if",
    "<g>@if (",
    "<g>@if (a)",
    "<g>@if (a) {",
    "<g>@if (a) { }",
    "<g>@if (a) { } else",
    "<g>@if (a) { } @els",
    "<g>@for (",
    "<g>@match (a) {",
    "@if",
    "@if (",
    "@if (a) { } else",
    "@",
    "{",
    "{ <g",
    "\"a @{b",
    "\"a @{</g:",
    "\"a @{\"b @{<g ",
    "\"\"\"a @{b",
    "'a ${</g:",
    "<g a=\"b @{</g:",
];

/// What ends the hole: the file, its line, or the quote of the text around it, each also behind a blank.
/// `"` stands for that quote. Behind the last one goes code that could end a tag.
const ENDS: [&str; 8] = ["", " ", "\n", " \n", "\r\n", "\"", " \"", "\"b>c)"];

#[test]
fn markup_that_breaks_off_in_an_open_hole_is_read_no_further_than_the_hole() {
    let mut inputs = Vec::new();
    for (entry, before, quote, below) in PLACES {
        for sign in SIGNS {
            for markup in MARKUP {
                let ends = ENDS.map(|end| end.replace('"', quote));
                let texts = ends.iter().flat_map(|end| {
                    let whole = format!("{before}{sign}{markup}{end}");
                    // The line end behind the hole is the one above the correct code.
                    let line = whole.strip_suffix('\n').unwrap_or(&whole);
                    let and_below = format!("{line}{below}");
                    [whole, and_below]
                });
                // One case holds every end: a thread for one alone costs more than its check.
                let files = texts.map(|text| (entry.to_owned(), text)).collect();
                inputs.push(Input { files });
            }
        }
    }
    Fuzz::new("markup in an open hole", 0).run_each(inputs, check);
}

/// Every property of [`check_input`], and that no error starts below the hole's line, where the code is
/// correct.
fn check(input: &Input) -> Result<Exercised, Failure> {
    let exercised = check_input(input)?;
    for (entry, text) in &input.files {
        let Some(end) = end_of_the_line_above_correct_code(text) else {
            continue;
        };
        let errors = errors_in_place(entry, text);
        if let Some((code, message, at)) = errors.iter().find(|(.., at)| at.start > end) {
            let signature = format!("{code:?} below the hole's line");
            let detail = format!("{message:?} at {at:?}, of {errors:?}");
            return Err(Failure::new("the line below is correct", signature, detail));
        }
    }
    Ok(exercised)
}

/// Where the line of the hole in `text` ends, if one of [`PLACES`] has its correct code below it.
fn end_of_the_line_above_correct_code(text: &str) -> Option<usize> {
    let mut places = PLACES.iter();
    places.find_map(|(_, before, _, below)| {
        let line = text.strip_prefix(before)?.strip_suffix(below)?;
        Some(before.len() + line.len())
    })
}
