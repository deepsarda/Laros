//! Holes left open on their line, as while one is being written, with a bracket at the start of the
//! line below. "A string or a hole ends at its line" (Compiler → 10. The front end → The parser →
//! Recovery → 3. Lines): the parser looks ahead in a hole for where a value, a type or a list of
//! parameters ends, and has to stop there too. So the hole and the line below read, each of them, as
//! they do without the other.

use std::ops::Range;
use std::panic::catch_unwind;

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

/// Code left open in a hole. The parser looks ahead from each: for a value's end, a type's, a list's.
pub(super) const CODE: &[&str] = &[
    "",
    "a",
    "f b=",
    "r e=</",
    "a = ",
    "a := ",
    "a += ",
    "string a = ",
    "List<string> a = ",
    "{ a } = ",
    "[a] = ",
    "let a = ",
    "let a: T",
    "let a: T = ",
    "let a: A | ",
    "let a: Map<A, ",
    "let a: (b: T) => ",
    "let { a } = ",
    "const a = ",
    "const { a",
    "const a = 1, b = 2",
    "var a = 1, b = ",
    "() => ",
    "a => ",
    "(a, b) => ",
    "(a): ",
    "(a): T => ",
    "(a",
    "f b =>",
    "a ? ",
    "a ? b",
    "a ? b : ",
    "a ? b : c ? ",
    "a ?? ",
    "a + ",
    "a < ",
    "a.",
    "!",
    "f(",
    "f<T",
    "a[",
    "[a]",
    "{ a: ",
    "{ a: 1, b",
    "Point ",
    "Todo x",
    "todo Todo x",
    "last todo Todo x",
    "todo List<Todo> x",
    "todo Todo x = ",
    "List<T>",
    "if",
    "if a ",
    "if (a",
    "for ",
    "for (a of ",
    "match",
    "function f(",
    "async ",
    "await ",
    "return ",
    "a as ",
    "...",
];

/// The line below: each bracket, closed there and left open, first on its line and further on.
pub(super) const BELOW: &[&str] = &[
    "{ below: 1 }",
    "[below]",
    "(below)",
    "{ below: 1",
    "[below",
    "(below",
    "below(1)",
    "string below = \"\"{",
];

/// The line below that starts with a close. Whether that's an error of its own is another matter:
/// the mistake above may have lost what it closes.
const CLOSES_BELOW: &[&str] = &["} below", "] below", ") below"];

/// What stands in some lines of a text: every node and token, and every error that starts there, all
/// with their places counted from the start of those lines.
pub(super) type Lines = (Vec<String>, Vec<Diag>);

pub(super) fn read_in(checked: &Checked, lines: &Range<usize>) -> Lines {
    let from_there = |at: &Range<usize>| at.start - lines.start..at.end - lines.start;
    let elements = checked
        .root()
        .descendants_with_tokens()
        .skip(1) // the file's own node
        .filter_map(|element| {
            let at = Range::<usize>::from(element.text_range());
            if at.start < lines.start || lines.end < at.end {
                return None;
            }
            let written = element.as_token().map(|token| token.text().to_owned());
            Some(format!(
                "{:?}@{:?} {written:?}",
                element.kind(),
                from_there(&at)
            ))
        })
        .collect();
    let mut diags = checked.diags.clone();
    diags.retain(|diag| lines.contains(&diag.at.start) || diag.at.start == lines.end);
    for diag in &mut diags {
        diag.at = from_there(&diag.at);
        diag.over = diag.over.as_ref().map(from_there);
    }
    (elements, diags)
}

/// Reads the statement `line`, whose hole has each piece of [`CODE`] for its `§`, above each line of
/// [`BELOW`] and [`CLOSES_BELOW`]. Both have to read as they do apart.
#[track_caller]
fn assert_apart(line: &str) {
    assert_each_apart(line, CODE, BELOW, CLOSES_BELOW);
}

/// Reads the statement `line`, whose hole has each of `codes` for its `§`, above each line of `below`
/// and `closes`. Each `line` has to read as it does with nothing below it, and so nothing of the line
/// below can be in an error's words either. Each line of `below` has to read as it does below a call.
#[track_caller]
pub(super) fn assert_each_apart(line: &str, codes: &[&str], below: &[&str], closes: &[&str]) {
    let alone_below = |text: &str| {
        let input = format!("f()\n{text}");
        read_in(&check(Entry::Body, &input), &("f()\n".len()..input.len()))
    };
    let below = below.iter().map(|text| (*text, Some(alone_below(text))));
    let closes = closes.iter().map(|text| (*text, None));
    let lines: Vec<(&str, Option<Lines>)> = below.chain(closes).collect();
    let mut wrong = Vec::new();
    for code in codes {
        let line = line.replace('§', code);
        let hole = read_in(&check(Entry::Body, &line), &(0..line.len()));
        for (text, below) in &lines {
            let input = format!("{line}\n{text}");
            let Ok(checked) = catch_unwind(|| check(Entry::Body, &input)) else {
                wrong.push(format!("{input:?}\n  panics"));
                continue;
            };
            let read = [
                ("hole", read_in(&checked, &(0..line.len())), Some(&hole)),
                (
                    "line below",
                    read_in(&checked, &(line.len() + 1..input.len())),
                    below.as_ref(),
                ),
            ];
            for (what, together, alone) in read {
                if let Some(alone) = alone.filter(|alone| together != **alone) {
                    wrong.push(format!(
                        "{input:?}\n  the {what}: {:?}\n  alone: {:?}",
                        together.1, alone.1
                    ));
                }
            }
        }
    }
    assert_none(&wrong, codes.len() * lines.len());
}

#[test]
fn a_hole_open_in_a_text_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p>@{§</p>");
}

#[test]
fn a_hole_open_after_other_text_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p>text @{§ text</p>");
}

#[test]
fn a_hole_open_in_a_quoted_value_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p title=\"@{§\">text</p>");
}

#[test]
fn a_hole_open_after_text_in_a_quoted_value_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p title=\"text @{§ text\">text</p>");
}

#[test]
fn a_hole_open_in_a_style_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p style=\"color: @{§\">text</p>");
}

#[test]
fn a_hole_open_in_an_unquoted_value_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <p title=@{§>text</p>");
}

#[test]
fn a_hole_open_in_a_prop_reads_apart_from_the_bracket_below() {
    assert_apart("string s = <Card title=@{§>text</Card>");
}

#[test]
fn a_hole_open_in_a_string_reads_apart_from_the_bracket_below() {
    assert_apart("string s = \"${§\"");
}

#[test]
fn a_hole_open_after_text_in_a_string_reads_apart_from_the_bracket_below() {
    assert_apart("string s = \"text ${§ text\"");
}

/// The error for the `nth` `@{` of `input`, which nothing closes.
fn never_closed(input: &str, nth: usize) -> Diag {
    diag(
        Code::S021,
        at(input, "@{", nth),
        "@{",
        "this `@{` is never closed",
        "Close it with `}` where its code ends.",
    )
}

/// The error for the `quote` that opens a string in a hole, where the value around it should close.
fn open_string(quote: Range<usize>) -> Diag {
    diag(
        Code::S007,
        quote,
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    )
}

#[test]
fn a_brace_far_into_the_line_below_an_open_hole_is_that_lines_own() {
    let input = "number x = <a href=@{f b=\"\">c</a>\nstring s = \"\"{";
    assert_parse(
        "hole_open_above_a_string_and_a_brace",
        Entry::File,
        input,
        &[
            never_closed(input, 0),
            diag(
                Code::S072,
                at(input, "{", 1),
                "{",
                "a file's top level holds declarations and setup statements, so `{` can't stand here",
                "Move it into the component or function that uses it.",
            ),
        ],
    );
}

/// `Todo x` declares a constant, and `todo` is a word too many before it.
#[test]
fn a_call_below_three_names_in_an_open_hole_is_that_lines_own() {
    let input = "component C() {\n  <p>@{todo Todo x</p>\n  (b)\n}\n";
    assert_parse(
        "hole_open_after_three_names_above_parentheses",
        Entry::File,
        input,
        &[never_closed(input, 0)],
    );
}

#[test]
fn a_brace_below_an_open_hole_with_a_closing_tag_cut_short_is_that_lines_own() {
    let input = "s=<i d=@{r e=</\n{";
    assert_parse(
        "hole_open_with_a_closing_tag_cut_short_above_a_brace",
        Entry::Body,
        input,
        &[
            never_closed(input, 0),
            diag(
                Code::S122,
                at(input, "</", 0),
                "</",
                "</> doesn't match the <i> it closes",
                "Write </i>.",
            ),
            diag(
                Code::S021,
                at(input, "{", 1),
                "{",
                "this `{` is never closed",
                "Close it with `}`.",
            ),
        ],
    );
}

#[test]
fn holes_open_in_texts_each_cost_one_error_and_no_line_below() {
    let input = "\
string a = <p>@{f b=</p>
{ below: 1 }
string b = <p>@{let a: T</p>
[below]
string c = <p>@{const a = 1, b = 2</p>
(below)
string d = <p>@{() => </p>
{ below: 1 }
string e = <p>@{a ? b : </p>
[below]
";
    let expected: Vec<Diag> = (0..5).map(|nth| never_closed(input, nth)).collect();
    assert_parse(
        "holes_open_in_texts_above_brackets",
        Entry::Body,
        input,
        &expected,
    );
}

#[test]
fn holes_open_in_unquoted_values_each_cost_one_error_and_no_line_below() {
    let input = "\
string a = <p title=@{f b=>text</p>
{ below: 1 }
string b = <p title=@{let a: T>text</p>
[below]
string c = <p title=@{const a = 1, b = 2>text</p>
(below)
string d = <p title=@{() => >text</p>
{ below: 1 }
string e = <p title=@{a ? b : >text</p>
[below]
";
    let expected: Vec<Diag> = (0..5).map(|nth| never_closed(input, nth)).collect();
    assert_parse(
        "holes_open_in_unquoted_values_above_brackets",
        Entry::Body,
        input,
        &expected,
    );
}

/// The quote cuts the type of `let a: T` off, so its advice has `…` in the type's place.
#[test]
fn holes_open_in_quoted_values_cost_no_line_below() {
    let input = "\
string b = <p title=\"@{let a: T\">text</p>
[below]
string c = <p title=\"@{const a = 1, b = 2\">text</p>
(below)
string d = <p title=\"@{() => \">text</p>
{ below: 1 }
string e = <p title=\"@{a ? b : \">text</p>
[below]
";
    let quote_after = |code: &str| {
        let end = at(input, code, 0).end;
        open_string(end..end + 1)
    };
    let expected = [
        diag(
            Code::S156,
            at(input, "let", 0),
            "let",
            "Laros has no `let`",
            "Write it above the markup with its type, like `mut … a = …`, and use `a` here.",
        ),
        diag(
            Code::S156,
            at(input, "const a = 1, b = 2", 0),
            "const a = 1, b = 2",
            "Laros has no `const`",
            "Write a declaration for each: `number a = 1` and `… b = …`.",
        ),
        quote_after("const a = 1, b = 2"),
        quote_after("() => "),
        diag(
            Code::S059,
            at(input, "?", 0),
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) a else b.",
        ),
        quote_after("a ? b : "),
    ];
    assert_parse(
        "holes_open_in_quoted_values_above_brackets",
        Entry::Body,
        input,
        &expected,
    );
}

#[test]
fn holes_open_in_strings_cost_no_line_below() {
    let input = "\
string a = \"${f b=\"
{ below: 1 }
string b = \"${let a: T\"
[below]
string c = \"${const a = 1, b = 2\"
(below)
string d = \"${() => \"
{ below: 1 }
string e = \"${a ? b : \"
[below]
string g = \"${(a): \"
(below)
";
    let expected_close = |before: &str, found: &str| {
        let start = at(input, before, 0).end;
        diag(
            Code::S020,
            start..start + found.len(),
            found,
            &format!("expected `}}`, found `{found}`"),
            "Add `}` here.",
        )
    };
    let quote_after = |code: &str| {
        let end = at(input, code, 0).end;
        open_string(end..end + 1)
    };
    let expected = [
        expected_close("${f ", "b"),
        expected_close("${let ", "a"),
        expected_close("${const ", "a"),
        quote_after("${() => "),
        diag(
            Code::S059,
            at(input, "?", 0),
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) a else b.",
        ),
        quote_after("${a ? b : "),
        expected_close("${(a)", ":"),
    ];
    assert_parse(
        "holes_open_in_strings_above_brackets",
        Entry::Body,
        input,
        &expected,
    );
}

/// The text of a `"""` string goes on below a hole that's left open, so the bracket there is text.
#[test]
fn a_bracket_below_a_hole_open_in_a_multiline_string_is_text() {
    let input = "\
string a = \"\"\"
    first ${(a):
    { below: 1 }
    second ${f b=
    [below]
    \"\"\"
string b = \"after\"
";
    let expected = |before: &str, found: &str| {
        let start = at(input, before, 0).end;
        diag(
            Code::S020,
            start..start + found.len(),
            found,
            &format!("expected `}}`, found `{found}`"),
            "Add `}` here.",
        )
    };
    assert_parse(
        "holes_open_in_a_multiline_string_above_brackets",
        Entry::Body,
        input,
        &[expected("${(a)", ":"), expected("${f ", "b")],
    );
}
