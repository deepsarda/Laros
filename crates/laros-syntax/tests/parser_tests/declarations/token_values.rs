//! A design token's value (Language specification → Declarations → Other declarations, rule 5): "a
//! string, whose text is the CSS value, or a number with or without a CSS unit, like `4px`,
//! `1.5rem` or `700`". Any other CSS is one error over the value, whose fix writes it as a string,
//! and the entries around it stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::table_rows::strings_in;
use crate::{Diag, Entry, assert_parse, at, diag};

/// `S119` over `written`, with `right` to write in its place. A message shows a tab by its number.
fn no_value(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        Code::S119,
        at(input, written, nth),
        written,
        &format!(
            "`{}` isn't a token's value, which is a string, or a number with or without a CSS unit",
            written.replace('\t', "U+0009")
        ),
        &format!("Write `{right}`."),
    )
}

#[test]
fn css_that_is_no_string_and_no_number_is_one_error_that_writes_it_as_a_string() {
    let input = concat!(
        "tokens {\n",
        "  color {\n",
        "    ink: #1a1a1a\n",
        "    paper: white\n",
        "    line: rgb(0, 0, 0)\n",
        "    pad: 4px 8px\n",
        "    neg: -4px\n",
        "  }\n",
        "  ok {\n",
        "    a: \"#1a1a1a\"\n",
        "    b: 4px\n",
        "    c: 1.5rem\n",
        "    d: 700\n",
        "    e: 50%\n",
        "    f: \"0 1px 2px black\"\n",
        "  }\n",
        "}\n",
        "theme Dark { color { ink: #fff; paper: \"x\" } }\n",
    );
    let checked = assert_parse(
        "token_values_that_are_css",
        Entry::File,
        input,
        &[
            no_value(input, "#1a1a1a", 0, "\"#1a1a1a\""),
            no_value(input, "white", 0, "\"white\""),
            no_value(input, "rgb(0, 0, 0)", 0, "\"rgb(0, 0, 0)\""),
            no_value(input, "4px 8px", 0, "\"4px 8px\""),
            no_value(input, "-4px", 0, "\"-4px\""),
            no_value(input, "#fff", 0, "\"#fff\""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 13);
}

/// Quotes inside the CSS are part of the value, and the fix escapes them.
#[test]
fn css_with_quotes_in_it_is_one_error_that_escapes_them() {
    let input = concat!(
        "tokens { image { hero: url(\"a.png\"); line: 1px solid \"red\"; ok: 4px } }\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "token_values_that_are_css_with_quotes",
        Entry::File,
        input,
        &[
            no_value(input, "url(\"a.png\")", 0, "\"url(\\\"a.png\\\")\""),
            no_value(input, "1px solid \"red\"", 0, "\"1px solid \\\"red\\\"\""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 3);
}

/// `css_number = decimal_lit [ css_unit ]` is one token, so its unit touches it.
#[test]
fn a_unit_apart_from_its_number_is_one_error_that_joins_them() {
    let input = "tokens { space { gap: 4 px; ok: 4px } }\n";
    assert_parse(
        "token_value_with_its_unit_apart",
        Entry::File,
        input,
        &[no_value(input, "4 px", 0, "4px")],
    );
}

/// CSS's units: of a length by a font, by the window and by a container, of a length on paper, of a
/// share, of an angle and of a time.
const UNITS: [&str; 40] = [
    "%", "px", "rem", "em", "ch", "ex", "lh", "rlh", "cap", "ic", "vw", "vh", "vi", "vb", "vmin",
    "vmax", "svw", "svh", "lvw", "lvh", "dvw", "dvh", "cqw", "cqh", "cqi", "cqb", "cqmin", "cqmax",
    "cm", "mm", "in", "pt", "pc", "fr", "deg", "rad", "grad", "turn", "s", "ms",
];

const PLACES: [(Entry, &str); 3] = [
    (
        Entry::File,
        "tokens { space { gap: §; ok: 4px } }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "tokens {\n  space {\n    gap: §\n    ok: 4px\n  }\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "theme Dark { space { ok: 4px; gap: § } }\nrecord Below { string s }\n",
    ),
];

/// What's wrong with `written` as a token's value, if anything, where the advice is to write `right`.
fn differs_from(place: (Entry, &str), written: &str, right: &str) -> Option<String> {
    differs(place, written, right, |start| {
        let mut error = no_value(written, written, 0, right);
        error.at = start..start + written.len();
        error
    })
}

#[test]
fn every_unit_of_css_apart_from_its_number_is_joined_to_it() {
    let numbers = [
        ("4 ", "4"),
        ("1.5\t", "1.5"),
        ("700   ", "700"),
        ("1_000 ", "1_000"),
        // The number is written right too.
        (".5 ", "0.5"),
        ("1__0 ", "1_0"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for unit in UNITS {
            for (written, number) in numbers {
                let (written, right) = (format!("{written}{unit}"), format!("{number}{unit}"));
                wrong.extend(differs_from(place, &written, &right));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * UNITS.len() * numbers.len());
}

#[test]
fn every_unit_that_the_parser_joins_is_one_of_css() {
    let source = include_str!("../../../src/parser/decls/css_number.rs");
    assert_eq!(strings_in(source, "is_css_unit"), UNITS);
}

/// `margin: 0 auto` and `line-height: 4 solid` are two values, however short the second is.
#[test]
fn a_word_that_is_no_unit_after_a_number_is_css_that_is_written_as_a_string() {
    let mut wrong = Vec::new();
    let values = [
        "0 auto",
        "4 solid",
        "1 a",
        "2 pxx",
        "2 p",
        "2 PX",
        "4 px solid",
        "4 px 8",
        "4 % 8",
    ];
    for place in PLACES {
        for written in values {
            wrong.extend(differs_from(place, written, &format!("\"{written}\"")));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// The `(` left open is part of the one mistake: the value ends at its line, or at the `;` or the
/// `}` after it, and the entries after it are read as usual.
#[test]
fn css_with_its_parenthesis_left_open_is_one_error_that_ends_with_its_entry() {
    for (name, input, written, right) in [
        (
            "token_value_left_open_at_its_line",
            concat!(
                "tokens {\n",
                "  color {\n",
                "    a: rgb(0, 0, 0\n",
                "    b: \"y\"\n",
                "  }\n",
                "  space { c: 4px }\n",
                "}\n",
            ),
            "rgb(0, 0, 0",
            "\"rgb(0, 0, 0)\"",
        ),
        (
            "token_value_left_open_before_a_semicolon",
            "tokens { color { a: rgb(0, 0, 0; b: \"y\" }; space { c: 4px } }\n",
            "rgb(0, 0, 0",
            "\"rgb(0, 0, 0)\"",
        ),
        (
            "token_value_left_open_before_the_brace",
            "theme Dark { color { a: rgb(1, 2, 3 }; space { b: \"y\"; c: 4px } }\n",
            "rgb(1, 2, 3",
            "\"rgb(1, 2, 3)\"",
        ),
    ] {
        let expected = no_value(input, written, 0, right);
        let checked = assert_parse(name, Entry::File, input, &[expected]);
        assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 3, "{input}");
        assert_eq!(checked.count(SyntaxKind::TOKEN_GROUP), 2, "{input}");
    }
}

#[test]
fn a_token_with_no_value_is_one_error_at_what_follows_it() {
    let input = concat!(
        "tokens { color { a: ; b: \"y\" } }\n",
        "tokens { color {\n",
        "  c:\n",
        "  d: \"y\"\n",
        "} }\n",
    );
    let missing = |range: std::ops::Range<usize>, found: &str| {
        diag(
            Code::S020,
            range,
            found,
            &format!("expected a design token value, found `{found}`"),
            "Add a design token value here.",
        )
    };
    let checked = assert_parse(
        "tokens_with_no_value",
        Entry::File,
        input,
        &[
            missing(at(input, ";", 0), ";"),
            missing(
                at(input, "\n  d", 0).end - 1..at(input, "\n  d", 0).end,
                "d",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TOKEN_ENTRY), 4);
}
