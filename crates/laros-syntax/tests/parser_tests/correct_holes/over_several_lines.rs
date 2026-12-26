//! A `"""` string in a hole of a one-line string or of a quoted value. The hole has to be closed on its line,
//! so each of these has at least one error, whether the hole's `}` stands on a line below or nowhere. Where
//! code may go on over several lines, the same code has none.
//!
//! "The last quote on its line ends the text" (Language specification → Lexical structure → Literals →
//! Strings, rule 5): so a hole left open behind a `""` leaves a `"""` string on the lines below it alone.

use super::left_open::assert_an_error;
use super::{PLAIN, in_quoted_values, in_strings};
use crate::{Entry, check};

/// A hole's code, with `§` for the string.
const CODES: [&str; 20] = [
    "§",
    "b ?? §",
    "b == §",
    "f(§)",
    "f(b, §)",
    "f(b, c: §)",
    "f(g(§))",
    "[§]",
    "[b, §]",
    "f([b, §])",
    "(b ?? §)",
    "if (b) c else §",
    // Any code may stand behind the string, with a `}` in it that isn't the hole's.
    "f(§, c)",
    "f(§, \"c\")",
    "f(§, \"} c\")",
    "f(§, { a: 1 })",
    "f({ a: § })",
    "[Todo { text: § }, c]",
    "§.trim()",
    "f(§.trim() + c)",
];

/// Strings of several lines, whose text has quotes, braces, tags and holes of its own.
const LINES: [&str; 6] = [
    "\"\"\"\n  k\n  \"\"\"",
    "\"\"\"\nk\n\"\"\"",
    "\"\"\"\n  \"\"\"",
    "\"\"\"\n  \"k\" } it's (\n\n  @{b} <i>\n  \"\"\"",
    "\"\"\"\n  k @{f(\"l\")}\n    }\"\n  \"\"\"",
    // "Only spaces and tabs may come after the first, or before the second."
    "\"\"\" \t\n\tk\n\t\"\"\"",
];

/// Blanks that may stand before the hole's `}`.
const BLANKS: [&str; 2] = ["", " "];

/// Each hole's code: every string in each of `CODES`.
fn codes() -> impl Iterator<Item = String> {
    CODES
        .iter()
        .flat_map(|code| LINES.map(|lines| code.replace('§', lines)))
}

/// Asserts that a hole of each code has an error in the `§` of `text`, before each text of `behind`. A plain
/// name in the hole has none.
fn assert_each_has_an_error((entry, text): (Entry, &str), behind: &[&str], new_line: &str) {
    for behind in behind {
        let with = |hole: &str| {
            let hole = format!("@{{{hole}}}{behind}");
            text.replace('§', &hole).replace('\n', new_line)
        };
        let plain = with(PLAIN);
        assert_eq!(check(entry, &plain).diags, [], "{plain:?}");
        for code in codes() {
            for blank in BLANKS {
                assert_an_error(entry, &with(&format!("{code}{blank}")));
            }
        }
    }
}

#[test]
fn the_code_has_no_error_where_it_may_go_on_over_several_lines() {
    for new_line in ["\n", "\r\n"] {
        for code in codes() {
            let code = code.replace('\n', new_line);
            // Each asserts it.
            in_quoted_values::read_in_text(&code);
            in_strings::read_in_parentheses(&code);
        }
    }
}

#[test]
fn a_hole_with_a_string_of_several_lines_has_an_error_in_a_string() {
    for text in [
        "x = \"§\"\ny = \"a\"\n",
        "x = \"j §\"\ny = \"a\"\n",
        "x = \"@{f(\"a\")} §\"; y = \"a\"\n",
        "g(\"§\", \"b\")\ny = \"a\"\n",
    ] {
        assert_each_has_an_error((Entry::Body, text), &in_strings::BEHIND, "\n");
    }
    let text = "x = \"§\"\ny = \"a\"\n";
    assert_each_has_an_error((Entry::Body, text), &["", " k", "@{c}"], "\r\n");
}

#[test]
fn a_hole_with_a_string_of_several_lines_has_an_error_in_a_quoted_value() {
    for text in [
        "<p title=\"§\n<i>below</i>\n",
        "<p lang=\"g\" title=\"j @{a} §\n<i id=\"h\">below</i>\n",
    ] {
        assert_each_has_an_error((Entry::Content, text), &in_quoted_values::BEHIND, "\n");
    }
    let text = "<p title=\"§\n<i>below</i>\n";
    let behind = ["\">w</p>", " k\"\n  id=\"d\"\n>w</p>"];
    assert_each_has_an_error((Entry::Content, text), &behind, "\r\n");
}

/// Code that ends in an empty string, so that the quote of the text around it is the third.
const EMPTY_AT_THE_END: [&str; 3] = ["\"\"", "b ?? \"\"", "b == \"\""];

/// What stands behind a hole left open at the end of its line, from the quote of its text on. Each `"""`
/// string there is whole, and no `}` behind one is the hole's.
const BELOW_A_STRING: [&str; 16] = [
    "\"",
    "\"\n",
    "\"\ny = \"a\"\n",
    "\"\ny = \"\"\"\n  k\n  \"\"\"\n",
    "\"\ny = \"\"\"\n  k @{b}\n  \"\"\"\nif (a) { f() }\n",
    "\"\ny = f(\"\"\"\n  k\n  \"\"\")\n",
    "\"\ny = [f(b, \"\"\"\n  k\n  \"\"\")]\n",
    // The `}` of a block, a lambda and a record.
    "\"\nif (a) { f(\"\"\"\n  k\n  \"\"\") }\n",
    "\"\nf(() => { g(\"\"\"\n  k\n  \"\"\") })\n",
    "\"\nf(() => {\n  g(\"\"\"\n    k\n    \"\"\")\n})\n",
    "\"\ny = Todo { text: \"\"\"\n  k\n  \"\"\" }\n",
    "\"\ny = [{ \"a\": [\"\"\"\n  k\n  \"\"\"] }]\n",
    // Two of them.
    "\"\ny = \"\"\"\n  k\n  \"\"\"\nif (a) { f(\"\"\"\n  l\n  \"\"\") }\n",
    // The next three quotes don't start their line, though a `}` comes after them.
    "\"\n<!-- \"\"\" } -->\ny = \"a\"\n",
    "\"\ny = c <!-- It ends with \"\"\"} -->\nz = \"a\"\n",
    "\"\n<!--\n  It ends with \"\"\" }\n-->\ny = \"a\"\n",
];

/// The same in markup. An insertion may go on over several lines.
const BELOW_A_VALUE: [&str; 8] = [
    "\"\n>w</p>\n<i>below</i>\n",
    "\"\n  id=\"d\"\n>w</p>\n",
    "\"\n>@{f(b)}</p>\n",
    "\"\n>@{\"\"\"\n  k\n  \"\"\"}</p>\n",
    "\"\n>w</p>\n@{f(\"\"\"\n  k\n  \"\"\")}\n",
    "\"\n  on:click=@{() => { f(\"\"\"\n    k\n    \"\"\") }}\n>w</p>\n",
    "\"\n>w</p>\n<!-- \"\"\" } -->\n",
    // Here the three quotes don't end their line.
    "\">@{\"\"\"\n  k\n  \"\"\"}</p>\n",
];

#[test]
fn a_hole_left_open_above_a_whole_string_of_several_lines_has_an_error_and_a_closed_one_none() {
    for (entry, before, below) in [
        (Entry::Body, "x = \"@{", &BELOW_A_STRING[..]),
        (Entry::Content, "<p title=\"@{", &BELOW_A_VALUE[..]),
    ] {
        for behind in below {
            for code in EMPTY_AT_THE_END {
                let closed = format!("{before}{code}}}{behind}");
                assert_eq!(check(entry, &closed).diags, [], "{closed:?}");
                assert_an_error(entry, &format!("{before}{code}{behind}"));
            }
        }
    }
}

/// A hole's code before and after a `"""` string whose last line lacks the hole's own `}`: each one there
/// belongs to something else.
const WITHOUT_ITS_BRACE: [(&str, &str); 8] = [
    ("", ""),
    ("b ?? ", ""),
    ("f(", ")"),
    ("f({ a: ", " })"),
    ("[Todo { text: ", " }, c]"),
    ("f(() => { g(", ") })"),
    ("f(", ", { a: 1 })"),
    ("f(", ", \"} c\")"),
];

#[test]
fn a_string_of_several_lines_without_the_holes_own_brace_behind_it_has_an_error() {
    for (entry, before, end) in [
        (Entry::Body, "x = \"@{", "\"\ny = \"a\"\n"),
        (Entry::Content, "<p title=\"@{", "\">w</p>\n"),
    ] {
        for (code, rest) in WITHOUT_ITS_BRACE {
            for behind in ["", " k", " @{c}"] {
                let lines = "\"\"\"\n  k\n  \"\"\"";
                assert_an_error(entry, &format!("{before}{code}{lines}{rest}{behind}{end}"));
            }
        }
    }
}

#[test]
fn two_holes_with_a_string_of_several_lines_have_an_error() {
    for input in [
        "x = \"@{b ?? \"\"\"\n  k\n  \"\"\"} @{c ?? \"\"\"\n  l\n  \"\"\"}\"\ny = \"a\"\n",
        "x = \"@{b ?? \"\"\"\ny = \"@{c ?? \"\"\"\n  k\n  \"\"\"}\"\nz = \"a\"\n",
        // The three quotes of the second don't start their line.
        "x = \"@{b ?? \"\"\"\ny = \"@{c ?? \"\"\"}\"\nz = \"a\"\n",
    ] {
        assert_an_error(Entry::Body, input);
    }
}
