//! A design token's value (Language specification → Declarations → Other declarations, rule 5): "a
//! string, whose text is the CSS value, or a number with or without a CSS unit, like `4px`,
//! `1.5rem` or `700`". Any other CSS is one error over the value, whose fix writes it as a string,
//! and the entries around it stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// `S119` over `written`, with `right` to write in its place.
fn no_value(input: &str, written: &str, nth: usize, right: &str) -> Diag {
    diag(
        Code::S119,
        at(input, written, nth),
        written,
        &format!(
            "`{written}` isn't a token's value, which is a string, or a number with or without a \
             CSS unit"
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
