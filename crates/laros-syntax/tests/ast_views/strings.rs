//! A string's value (Language specification → Lexical structure → Literals → Strings): escapes decoded, `@{}` holes in order, a
//! `"""` string laid out by its six rules, with the spec's two worked values, and a tagged
//! string's text. Text pieces are never next to each other.

use laros_diagnostics::Code;
use laros_syntax::ast::{AstNode, StringExpr, StringPart, StringValue, TaggedStringExpr};

use crate::{all, at, clean_body, errors, parse_body_snippet, parse_file, text};

/// A value as text, each hole written `{expr}`.
fn render(value: &StringValue) -> String {
    value
        .parts
        .iter()
        .map(|part| match part {
            StringPart::Text(text) => text.clone(),
            StringPart::Hole(hole) => format!("{{{}}}", text(&hole.expr().expect("a value"))),
        })
        .collect()
}

/// The parts of a value, each `T:` text or `H:` a hole's expression.
fn parts(value: &StringValue) -> Vec<String> {
    value
        .parts
        .iter()
        .map(|part| match part {
            StringPart::Text(text) => format!("T:{text}"),
            StringPart::Hole(hole) => format!("H:{}", text(&hole.expr().expect("a value"))),
        })
        .collect()
}

/// The value of the outermost string of `x = <string>`, parsed as a body with no error.
fn value_of(string: &str) -> StringValue {
    let src = format!("x = {string}\n");
    let parse = clean_body(&src);
    let first = all::<StringExpr>(&parse)
        .into_iter()
        .next()
        .expect("a string");
    first.value()
}

#[test]
fn a_plain_string_is_its_text() {
    let value = value_of("\"Saved\"");
    assert_eq!(parts(&value), ["T:Saved"]);
    assert_eq!(
        (value.has_holes(), value.plain_text()),
        (false, String::from("Saved"))
    );
    assert_eq!(value.errors, []);
}

#[test]
fn an_empty_string_has_no_parts() {
    let value = value_of("\"\"");
    assert_eq!(parts(&value), Vec::<String>::new());
    assert_eq!(value.plain_text(), "");
}

#[test]
fn each_escape_of_the_table_is_its_character() {
    let value = value_of(r#""a\\b\"c\@d\{e\}f\ng\rh\ti\0j""#);
    assert_eq!(parts(&value), ["T:a\\b\"c@d{e}f\ng\rh\ti\0j"]);
}

#[test]
fn a_unicode_escape_is_its_code_point() {
    let value = value_of(r#""\u{1F600}\u{41}\u{10FFFF}\u{e9}""#);
    assert_eq!(parts(&value), ["T:\u{1F600}A\u{10FFFF}\u{e9}"]);
}

#[test]
fn a_dollar_is_text_unless_a_brace_follows_it() {
    assert_eq!(parts(&value_of(r#""a$b $ c$""#)), ["T:a$b $ c$"]);
    // So are braces behind a `\`.
    assert_eq!(parts(&value_of(r#""$\{x\}""#)), ["T:${x}"]);
}

#[test]
fn holes_stand_between_text_in_order() {
    assert_eq!(
        parts(&value_of("\"Hi @{name}, you have @{count + 1} new\"")),
        ["T:Hi ", "H:name", "T:, you have ", "H:count + 1", "T: new"]
    );
    assert_eq!(parts(&value_of("\"@{a}@{b}\"")), ["H:a", "H:b"]);
    let value = value_of("\"@{a}\"");
    assert_eq!(
        (value.has_holes(), value.plain_text()),
        (true, String::new())
    );
}

#[test]
fn a_string_inside_a_hole_has_its_own_value() {
    let parse = clean_body("x = \"a@{ \"b@{c}\" }d\"\n");
    let values: Vec<Vec<String>> = all::<StringExpr>(&parse)
        .iter()
        .map(|s| parts(&s.value()))
        .collect();
    assert_eq!(
        values,
        [vec!["T:a", "H:\"b@{c}\"", "T:d"], vec!["T:b", "H:c"]]
    );
}

#[test]
fn an_escape_next_to_text_joins_it() {
    // Text pieces are never next to each other.
    assert_eq!(
        parts(&value_of(r#""a\nb@{c}\t""#)),
        ["T:a\nb", "H:c", "T:\t"]
    );
}

#[test]
fn a_multi_line_strings_shared_indentation_is_removed() {
    // The spec's first worked value (Strings → Multi-line strings).
    let value = value_of("\"\"\"\n  Hi @{name},\n\n  Your order has shipped.\n  \"\"\"");
    assert_eq!(
        parts(&value),
        ["T:Hi ", "H:name", "T:,\n\nYour order has shipped."]
    );
    assert_eq!(value.errors, []);
}

#[test]
fn the_closing_line_counts_toward_the_shared_indentation() {
    // The spec's second worked value (Strings → Multi-line strings), rule 2.
    let value = value_of("\"\"\"\n    - milk\n    - eggs\n  \"\"\"");
    assert_eq!(render(&value), "  - milk\n  - eggs");
    assert_eq!(value.errors, []);
}

#[test]
fn a_blank_line_shares_nothing_and_is_empty() {
    // Rule 3: the blank line holds more spaces than the shared two, and fewer.
    let value = value_of("\"\"\"\n  a\n      \n \n  b\n  \"\"\"");
    assert_eq!(render(&value), "a\n\n\nb");
    assert_eq!(value.errors, []);
}

#[test]
fn spaces_at_the_end_of_a_line_stay() {
    // Rule 6.
    let value = value_of("\"\"\"\n  a  \n  b\t\n  \"\"\"");
    assert_eq!(render(&value), "a  \nb\t");
}

#[test]
fn every_line_break_is_a_line_feed_whatever_the_file_uses() {
    // Rule 5, with CRLF line endings (Lexical structure → Source text: `\n` or `\r\n`).
    let src = "x = \"\"\"\r\n  a\r\n\r\n  b\r\n  \"\"\"\r\n";
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), []);
    let [string] = all::<StringExpr>(&parse).try_into().expect("one string");
    assert_eq!(render(&string.value()), "a\n\nb");
}

/// A line break is a line feed, or a carriage return and a line feed (Lexical
/// structure → Statements and line breaks); a string's characters are any but `"`, `\` and a
/// line break (Literals → Strings, its grammar). So a carriage return
/// with no line feed after it is a character of the string, in both kinds: it's an error only
/// outside a string, a comment and markup text (Lexical structure → Source text).
#[test]
fn a_lone_carriage_return_in_a_string_is_a_character_of_it() {
    let src = "x = \"c\rd\"\ny = \"\"\"\n  a\rb\n  \"\"\"\n";
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), []);
    let values: Vec<String> = all::<StringExpr>(&parse)
        .iter()
        .map(|s| render(&s.value()))
        .collect();
    assert_eq!(values, ["c\rd", "a\rb"]);
}

#[test]
fn an_escaped_line_break_is_text_and_breaks_no_line() {
    // `\n` written as an escape is a line feed in the value, but no line of the layout.
    let value = value_of("\"\"\"\n  a\\n  b\n  \"\"\"");
    assert_eq!(render(&value), "a\n  b");
}

#[test]
fn a_hole_at_the_start_of_a_line_keeps_the_indentation_past_the_shared() {
    let value = value_of("\"\"\"\n    @{x}\n  \"\"\"");
    assert_eq!(parts(&value), ["T:  ", "H:x"]);
}

#[test]
fn each_layout_mistake_of_a_multi_line_string_is_one_error() {
    // Rule 1, both ends, and rule 4, whose lines count from the opening's.
    let after =
        "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line";
    let before = "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line";
    let mixed = |line: u32, indent: &str, first: u32, other: &str| {
        format!(
            "line {line} of this string is indented with {indent}, and line {first} with {other}, so they share no indentation"
        )
    };
    let cases = [
        ("\"\"\" a\n  b\n  \"\"\"", after.to_owned()),
        ("\"\"\"a\"\"\"", after.to_owned()),
        ("\"\"\"@{x}\n  b\n  \"\"\"", after.to_owned()),
        ("\"\"\"\n  a\n  b \"\"\"", before.to_owned()),
        ("\"\"\"\n  a\n  @{x}\"\"\"", before.to_owned()),
        ("\"\"\"\n  a\n\tb\n  \"\"\"", mixed(3, "a tab", 2, "spaces")),
        (
            "\"\"\"\n\ta\n\n  b\n\t\"\"\"",
            mixed(4, "spaces", 2, "a tab"),
        ),
        (
            "\"\"\"\n \n  a\n  b\n\t\"\"\"",
            mixed(5, "a tab", 3, "spaces"),
        ),
        (
            "\"\"\"\n  \ta\n   b\n  \"\"\"",
            mixed(3, "spaces", 2, "a tab"),
        ),
        // Only the first line that differs is told.
        (
            "\"\"\"\n  a\n\tb\n\tc\n\"\"\"",
            mixed(3, "a tab", 2, "spaces"),
        ),
    ];
    for (string, message) in cases {
        let messages: Vec<String> = value_of(string)
            .errors
            .into_iter()
            .map(|error| {
                let (code, args) = error.code_and_args();
                code.message(&args)
            })
            .collect();
        assert_eq!(messages, [message], "{string:?}");
    }
    for string in [
        "\"\"\"\n  a\n  b\n  \"\"\"",
        "\"\"\" \t\n  a\n  \"\"\"",
        "\"\"\"\n\"\"\"",
    ] {
        assert_eq!(value_of(string).errors, [], "{string:?}");
    }
}

#[test]
fn a_tagged_strings_value_is_its_strings() {
    let parse = clean_body("x = sql\"select * from posts where id = @{id}\"\n");
    let [tagged] = all::<TaggedStringExpr>(&parse)
        .try_into()
        .expect("one tagged string");
    let [string] = all::<StringExpr>(&parse).try_into().expect("one string");
    assert!(string.syntax().ancestors().any(|a| a == *tagged.syntax()));
    assert_eq!(
        parts(&string.value()),
        ["T:select * from posts where id = ", "H:id"]
    );
}

#[test]
fn a_string_left_open_at_its_line_is_the_text_written() {
    // Strings rule 5: the string ends at its line, with its one error.
    let src = "x = \"abc @{d}\ny = 1\n";
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), [(Code::S007, at(src, "\"", 0))]);
    let [string] = all::<StringExpr>(&parse).try_into().expect("one string");
    assert_eq!(parts(&string.value()), ["T:abc ", "H:d"]);
}

#[test]
fn a_single_quoted_or_backtick_string_is_its_text() {
    // Strings rule 1: refused, and `laros fix` writes "Saved".
    for (quoted, src) in [("'Saved'", "x = 'Saved'\n"), ("`Saved`", "x = `Saved`\n")] {
        let parse = parse_file(&format!("function void f() {{\n  {}}}\n", src));
        assert_eq!(
            errors(&parse)
                .iter()
                .map(|(code, _)| *code)
                .collect::<Vec<_>>(),
            [Code::S006],
            "{quoted}"
        );
        let [string] = all::<StringExpr>(&parse).try_into().expect("one string");
        assert_eq!(parts(&string.value()), ["T:Saved"], "{quoted}");
    }
}

/// Each line break is `\n`, however the file ends its lines: "wherever a line break of the file is
/// part of a text, in a string, in markup or in a comment that documents a declaration, it's `\n`"
/// (Language specification → Lexical structure → Source text).
#[test]
fn a_backtick_string_over_several_lines_is_its_text_with_a_line_feed_for_each_break() {
    for (string, value) in [
        ("`one\n  two`", "T:one\n  two"),
        ("`one\r\n  two`", "T:one\n  two"),
        ("`\r\n\r\n  one\n`", "T:\n\n  one\n"),
    ] {
        let parse = parse_body_snippet(&format!("x = {string}\ny = 1\n"));
        let codes: Vec<Code> = errors(&parse).iter().map(|(code, _)| *code).collect();
        assert_eq!(codes, [Code::S186], "{string:?}");
        let [found] = all::<StringExpr>(&parse).try_into().expect("one string");
        assert_eq!(parts(&found.value()), [value], "{string:?}");
    }
}
