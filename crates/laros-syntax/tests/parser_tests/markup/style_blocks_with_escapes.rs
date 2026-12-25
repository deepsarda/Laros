//! "The block's contents are CSS, up to the matching `}`", "read by CSS's own rules" (Language
//! specification → Styles → Syntax), and in CSS a `\` takes the character after it into the name or
//! the value it stands in. So an escaped brace opens and closes nothing, and an escaped quote opens
//! no string, which would take the rules after it with it.

use super::left_open;
use crate::{Entry, assert_parse};
use laros_diagnostics::NoteId;

#[test]
fn an_escaped_quote_or_brace_in_a_selector_is_part_of_its_name() {
    let input = concat!(
        "component C() {\n",
        "  <p class=\"content-['x']\">x</p>\n",
        "  style {\n",
        "    .content-\\[\\'x\\'\\]::before {\n",
        "      content: \"x\";\n",
        "    }\n",
        "    .a\\' { color: red }\n",
        "    .b\\\" { color: red }\n",
        "    .c\\{ { color: red }\n",
        "    .d\\} { color: red }\n",
        "    .e\\\\ { color: red }\n",
        "    .md\\:w-1\\/2{ color: red }\n",
        "    p { color: blue }\n",
        "  }\n",
        "}\n",
        "record Below { string s = \"y\" }\n",
    );
    assert_parse("escapes_in_selectors", Entry::File, input, &[]);
}

#[test]
fn an_escaped_quote_or_brace_in_a_value_is_part_of_it() {
    let input = concat!(
        "page P() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a { b: \\}; c: \\{ d }\n",
        "    .e { f: \\\" g; h: \\'i }\n",
        "    .j { k: l\\\\}\n",
        "    @media (m: \\}) { .n { o: p } }\n",
        "  }\n",
        "}\n",
        "record Below { string s = \"y\" }\n",
    );
    assert_parse("escapes_in_values", Entry::File, input, &[]);
}

/// In CSS a `\` escapes any character but a line break, so the `{` below it opens the rule.
#[test]
fn a_backslash_at_a_lines_end_takes_nothing_from_the_line_below() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a\\\n",
        "    { color: red }\n",
        "    .b { c: d\\\n",
        "    }\n",
        "    .e { c: d }\n",
        "  }\n",
        "}\n",
        "record Below { string s }\n",
    );
    assert_parse("backslashes_at_a_lines_end", Entry::File, input, &[]);
}

/// The `\}` closes nothing, so the rule is still open where the block's own `}` stands.
#[test]
fn a_rule_whose_only_brace_is_escaped_is_never_closed() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    .a { b: \\}\n",
        "  }\n",
        "}\n",
        "record Below { string s }\n",
    );
    assert_parse(
        "a_rule_closed_by_an_escaped_brace",
        Entry::File,
        input,
        &[left_open(input, "{", 2, NoteId::CloseBlock)],
    );
}
