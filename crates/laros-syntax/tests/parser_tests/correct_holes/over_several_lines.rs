//! A hole of a one-line string or a quoted value with a `"""` string in it: "**A `"""` at the end of a line
//! opens a string there only where that string is closed inside the hole**: the next `"""` in the file
//! starts its line, and that line goes on to the hole's own `}`, as in `""".trim()}`. That's a hole over
//! several lines, one error at its `@{` or `@{`, and its text and everything after it read as usual"
//! (Language specification → Lexical structure → Literals → Strings, rule 5). Otherwise the last of the
//! three quotes ends the text around the hole, which was left open.

use laros_diagnostics::Code;

use super::left_open::{never_closed, wrong_with};
use super::{PLAIN, in_quoted_values, in_strings, inside};
use crate::around::{around, assert_none};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `opener` that starts at `start`.
fn over_lines(start: usize, opener: &str) -> Diag {
    diag(
        Code::S046,
        start..start + opener.len(),
        opener,
        &format!("this `{opener}` isn't closed on its line"),
        "Put the expression on one line, or compute it into a constant first.",
    )
}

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

/// Each hole's code: every string in each of `CODES`, before each of `BLANKS`.
fn codes() -> Vec<(String, &'static str)> {
    CODES
        .iter()
        .flat_map(|code| LINES.map(|lines| code.replace('§', lines)))
        .flat_map(|code| BLANKS.map(|blank| (code.clone(), blank)))
        .collect()
}

/// What a hole stands in.
#[derive(Clone, Copy)]
enum Around {
    String,
    QuotedValue,
}

/// What's wrong with a hole of each code in the `§` of `text`, before each text of `behind`, if anything.
/// The hole has one error, its code reads as it does alone, and what stands around it as it does around a
/// plain name.
fn wrong_in(
    (entry, text): (Entry, &str),
    around_it: Around,
    behind: &[&str],
    new_line: &str,
) -> Vec<String> {
    let opener = "@{";
    let start = text.find('§').expect("a place for the hole");
    let codes: Vec<_> = codes()
        .into_iter()
        .map(|(code, blank)| {
            let code = code.replace('\n', new_line);
            // A hole of a quoted value holds what an insertion in a page's text does.
            let alone = match around_it {
                Around::QuotedValue => in_quoted_values::read_in_text(&code),
                Around::String => in_strings::read_in_parentheses(&code),
            };
            (code, blank, alone)
        })
        .collect();
    let mut wrong = Vec::new();
    for behind in behind {
        let behind = behind.replace('\n', new_line);
        let with = |hole: &str| text.replace('§', &format!("{hole}{behind}"));
        let plain = format!("{opener}{PLAIN}}}");
        let whole = check(entry, &with(&plain));
        assert_eq!(whole.diags, [], "{behind:?} in {text:?}");
        let whole = around(&whole.root(), &(start..start + plain.len()));
        for (code, blank, alone) in &codes {
            let hole = format!("{opener}{code}{blank}}}");
            let input = with(&hole);
            let checked = check(entry, &input);
            let root = checked.root();
            let range = start..start + hole.len();
            let code_start = start + opener.len();
            let read = match around_it {
                Around::QuotedValue => inside(&root, &range),
                Around::String => inside(&root, &(code_start..code_start + code.len())),
            };
            let same = read == *alone && around(&root, &range) == whole;
            if checked.diags != [over_lines(start, opener)] || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    wrong
}

#[test]
fn a_hole_with_a_closed_string_of_several_lines_is_one_error_in_a_string() {
    let places = [
        "x = \"§\"\ny = \"a\"\n",
        "x = \"j §\"\ny = \"a\"\n",
        "x = \"@{f(\"a\")} §\"; y = \"a\"\n",
        "g(\"§\", \"b\")\ny = \"a\"\n",
    ];
    let wrong: Vec<_> = places
        .iter()
        .flat_map(|text| {
            wrong_in(
                (Entry::Body, text),
                Around::String,
                &in_strings::BEHIND,
                "\n",
            )
        })
        .collect();
    let all = places.len() * in_strings::BEHIND.len() * codes().len();
    assert_none(&wrong, all);
}

#[test]
fn a_hole_with_a_closed_string_of_several_lines_is_one_error_in_a_quoted_value() {
    let places = [
        "<p title=\"§\n<i>below</i>\n",
        "<p lang=\"g\" title=\"j @{a} §\n<i id=\"h\">below</i>\n",
    ];
    let wrong: Vec<_> = places
        .iter()
        .flat_map(|text| {
            wrong_in(
                (Entry::Content, text),
                Around::QuotedValue,
                &in_quoted_values::BEHIND,
                "\n",
            )
        })
        .collect();
    let all = places.len() * in_quoted_values::BEHIND.len() * codes().len();
    assert_none(&wrong, all);
}

#[test]
fn a_hole_with_a_closed_string_of_several_lines_is_one_error_with_windows_line_ends() {
    let behind = ["", " k", "@{c}"];
    let text = "x = \"§\"\r\ny = \"a\"\r\n";
    let mut wrong = wrong_in((Entry::Body, text), Around::String, &behind, "\r\n");
    let in_value = ["\">w</p>", " k\"\n  id=\"d\"\n>w</p>"];
    let text = "<p title=\"§\r\n<i>below</i>\r\n";
    wrong.extend(wrong_in(
        (Entry::Content, text),
        Around::QuotedValue,
        &in_value,
        "\r\n",
    ));
    assert_none(&wrong, (behind.len() + in_value.len()) * codes().len());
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
fn a_hole_left_open_above_a_whole_string_of_several_lines_is_one_error_and_leaves_it_alone() {
    let mut wrong = Vec::new();
    for (entry, before, opener, below) in [
        (Entry::Body, "x = \"", "@{", &BELOW_A_STRING[..]),
        (Entry::Content, "<p title=\"", "@{", &BELOW_A_VALUE[..]),
    ] {
        for behind in below {
            for code in EMPTY_AT_THE_END {
                let closed = format!("{before}{opener}{code}}}{behind}");
                assert_eq!(check(entry, &closed).diags, [], "{closed:?}");
                wrong.extend(wrong_with(entry, before, (opener, code), behind));
            }
        }
    }
    let all = (BELOW_A_STRING.len() + BELOW_A_VALUE.len()) * EMPTY_AT_THE_END.len();
    assert_none(&wrong, all);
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

/// The last of the three quotes ends the text around the hole then. So the lines below it read as they do
/// below a closed text, with the errors that they have there.
#[test]
fn a_string_of_several_lines_without_the_holes_own_brace_behind_it_isnt_one_of_the_hole() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "x = \"", "@{", "\"\ny = \"a\"\n"),
        (Entry::Content, "<p title=\"", "@{", "\">w</p>\n"),
    ];
    let behind = ["", " k", " §c}"];
    for (entry, before, opener, end) in places {
        for (code, rest) in WITHOUT_ITS_BRACE {
            for behind in behind {
                let behind = behind.replace('§', opener);
                let below = format!("\"\n  k\n  \"\"\"{rest}{behind}{end}");
                let open = format!("{opener}{code}\"\"");
                // As long as the hole left open.
                let name = "b".repeat(code.len() + 1);
                let closed = format!("{opener}{name}}}");
                let hole = before.len()..before.len() + open.len();
                let closed = check(entry, &format!("{before}{closed}{below}"));
                let is_below = |diag: &Diag| diag.at.start > hole.end;
                assert!(closed.diags.iter().all(is_below), "{:?}", closed.diags);
                let mut expected = vec![never_closed(hole.start, opener)];
                expected.extend(closed.diags.iter().cloned());
                let input = format!("{before}{open}{below}");
                let checked = check(entry, &input);
                let same = around(&checked.root(), &hole) == around(&closed.root(), &hole);
                if checked.diags != expected || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}\n  not {expected:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(
        &wrong,
        places.len() * WITHOUT_ITS_BRACE.len() * behind.len(),
    );
}

/// Each hole has its own error, whichever of them is left open.
#[test]
fn a_hole_over_several_lines_beside_another_is_an_error_of_its_own() {
    let several = |input: &str, nth| over_lines(at(input, "@{", nth).start, "@{");
    let two = "x = \"@{b ?? \"\"\"\n  k\n  \"\"\"} @{c ?? \"\"\"\n  l\n  \"\"\"}\"\ny = \"a\"\n";
    assert_eq!(
        check(Entry::Body, two).diags,
        [several(two, 0), several(two, 1)]
    );
    let first_open = "x = \"@{b ?? \"\"\"\ny = \"@{c ?? \"\"\"\n  k\n  \"\"\"}\"\nz = \"a\"\n";
    assert_eq!(
        check(Entry::Body, first_open).diags,
        [
            never_closed(at(first_open, "@{", 0).start, "@{"),
            several(first_open, 1)
        ]
    );
    // The three quotes of the second don't start their line.
    let one_too_many = "x = \"@{b ?? \"\"\"\ny = \"@{c ?? \"\"\"}\"\nz = \"a\"\n";
    assert_eq!(
        check(Entry::Body, one_too_many).diags,
        [
            never_closed(at(one_too_many, "@{", 0).start, "@{"),
            several(one_too_many, 1)
        ]
    );
}

#[test]
fn the_tree_of_holes_over_several_lines() {
    let input = concat!(
        "x = \"j @{b ?? \"\"\"\n  k @{c}\n  \"\"\"} l\"\n",
        "<p title=\"@{f([\"\"\"\n  k\n  \"\"\"])}\">w</p>\n",
        "y = \"a\"\n",
    );
    assert_parse(
        "holes_over_several_lines",
        Entry::Body,
        input,
        &[
            over_lines(at(input, "@{b", 0).start, "@{"),
            over_lines(at(input, "@{f", 0).start, "@{"),
        ],
    );
}
