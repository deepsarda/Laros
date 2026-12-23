//! Whole-file edge inputs (empty, a lone BOM, BOM with CRLF line ends, a BOM past the start
//! inside a string, a comment and markup text) and the snippet entry points the other tests use.

use crate::{Entry, assert_parse};

#[test]
fn an_empty_file_is_an_empty_source_file() {
    let checked = assert_parse("empty_file", Entry::File, "", &[]);
    assert_eq!(checked.parse.dump_tree(), "SOURCE_FILE@0..0\n");
}

#[test]
fn a_lone_bom_is_one_trivia_token() {
    let checked = assert_parse("bom_only_file", Entry::File, "\u{feff}", &[]);
    assert_eq!(
        checked.parse.dump_tree(),
        "SOURCE_FILE@0..3\n  BOM@0..3 \"\\u{feff}\"\n"
    );
}

#[test]
fn a_bom_and_crlf_line_ends_stay_in_the_tree_as_trivia() {
    let input = "\u{feff}function void f() {\r\n  return\r\n}\r\n";
    assert_parse("bom_and_crlf_file", Entry::File, input, &[]);
}

/// Only a byte-order mark at the very start of a file is trivia (Language specification →
/// Lexical structure → Source text). Past it, "strings, comments and the text of markup may
/// hold any Unicode character", so a U+FEFF inside a string is a character of its text, inside
/// a comment a character of the comment, and inside markup text a character of the text: no
/// error, and no token of its own.
#[test]
fn a_bom_inside_a_string_a_comment_or_markup_text_is_an_ordinary_character() {
    assert_parse(
        "bom_inside_a_string_and_a_comment",
        Entry::Body,
        "string s = \"a\u{feff}b\" <!-- c\u{feff}d -->\n",
        &[],
    );
    assert_parse(
        "bom_inside_markup_text",
        Entry::Content,
        "<p>a\u{feff}b</p>\n",
        &[],
    );
}

#[test]
fn the_content_snippet_entry_parses_markup_with_an_insertion() {
    assert_parse(
        "content_snippet_entry",
        Entry::Content,
        "<p>Hello @{name}</p>",
        &[],
    );
}

#[test]
fn the_config_snippet_entry_parses_entries_and_an_env_block() {
    assert_parse(
        "config_snippet_entry",
        Entry::Config,
        "target: Node()\nenv { public string appUrl = \"http://localhost:3000\" }\n",
        &[],
    );
}
