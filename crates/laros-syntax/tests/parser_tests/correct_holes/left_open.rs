//! The same holes with only their `}` missing: "the one error is at the `${` or the `@{`, and what follows
//! the quote reads as usual" (Language specification → Lexical structure → Literals → Strings, rule 5).
//! A `""` right before that quote doesn't make a `"""` with it: a quote starts a string "unless it's the
//! last on its line: then it ends the text, as in `title="@{b ?? """>`". "A hole that holds an element isn't
//! guessed at", so those aren't here.

use laros_diagnostics::Code;

use super::in_quoted_values::CONSTANTS;
use super::{VALUES, in_quoted_values, in_strings};
use crate::around::{around, assert_none};
use crate::{Diag, Entry, at, check, diag};

/// The error at the `opener` that starts at `start`.
pub(super) fn never_closed(start: usize, opener: &str) -> Diag {
    diag(
        Code::S021,
        start..start + opener.len(),
        opener,
        &format!("this `{opener}` is never closed"),
        "Close it with `}` where its code ends.",
    )
}

/// Where the quote around the hole stands in `behind`: the first one that no other hole holds.
fn quote_in(behind: &str) -> usize {
    let mut in_hole = false;
    for (at, sign) in behind.char_indices() {
        match sign {
            '{' => in_hole = true,
            '}' => in_hole = false,
            '"' if !in_hole => return at,
            _ => {}
        }
    }
    panic!("no quote in {behind:?}");
}

/// What's wrong with the text `before`, `hole` and `behind`, whose hole has no `}`, if anything. The tree
/// from the quote on is the one of the text with the hole closed.
pub(super) fn wrong_with(
    entry: Entry,
    before: &str,
    (opener, code): (&str, &str),
    behind: &str,
) -> Option<String> {
    let start = before.len();
    let input = format!("{before}{opener}{code}{behind}");
    let checked = check(entry, &input);
    let open_end = start + opener.len() + code.len() + quote_in(behind);
    let closed = check(entry, &format!("{before}{opener}{code}}}{behind}"));
    let same = around(&checked.root(), &(start..open_end))
        == around(&closed.root(), &(start..open_end + 1));
    (checked.diags != [never_closed(start, opener)] || !same)
        .then(|| format!("{input:?}, same tree: {same}\n  {:?}", checked.diags))
}

#[test]
fn a_hole_in_a_quoted_value_with_only_its_brace_missing_is_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for behind in in_quoted_values::BEHIND {
        for constants in CONSTANTS {
            for value in VALUES {
                let code = format!("{constants}{value}");
                let behind = format!("{behind}\n<i>below</i>\n");
                all += 1;
                let hole = ("@{", code.as_str());
                wrong.extend(wrong_with(Entry::Content, "<p title=\"", hole, &behind));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_hole_in_a_string_with_only_its_brace_missing_is_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    // The quotes of a `"""` string stand on another line than the hole.
    let on_one_line = in_strings::STRINGS
        .iter()
        .filter(|(open, _)| !open.contains('\n'));
    for (open, close) in on_one_line {
        for behind in in_strings::BEHIND {
            for value in VALUES {
                let before = format!("x = {open}");
                let behind = format!("{behind}{close}\ny = \"a\"\n");
                all += 1;
                wrong.extend(wrong_with(Entry::Body, &before, ("${", value), &behind));
            }
        }
    }
    assert_none(&wrong, all);
}

/// With its `}` there, the hole is closed, and it's the third quote that is one too many.
#[test]
fn a_quote_too_many_in_a_closed_hole_is_an_error_at_the_hole() {
    for (entry, opener, input) in [
        (Entry::Body, "${", "x = \"${b ?? \"\"\"}\"\ny = \"a\"\n"),
        (Entry::Body, "${", "x = \"k ${b == \"\"\"}\"\ny = \"a\"\n"),
        (
            Entry::Content,
            "@{",
            "<p title=\"@{b ?? \"\"\"}\">k</p>\n<i>below</i>\n",
        ),
    ] {
        let expected = diag(
            Code::S046,
            at(input, opener, 0),
            opener,
            &format!("this `{opener}` isn't closed on its line"),
            "Put the expression on one line, or compute it into a constant first.",
        );
        assert_eq!(check(entry, input).diags, [expected], "{input:?}");
    }
}
