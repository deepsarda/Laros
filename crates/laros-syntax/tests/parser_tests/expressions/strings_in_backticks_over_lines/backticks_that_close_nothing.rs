//! "A backtick that nothing closes ends at its line, and so does one after which the next backtick
//! opens a string of its own." So the code below one keeps its strings, each with its own error.

use laros_diagnostics::Code;

use super::{on_one_line, over_lines};
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, at, diag};

/// The error of `string`, which starts at byte `start` and ends at its line's end.
pub(super) fn never_closed(start: usize, string: &str) -> Diag {
    diag(
        Code::S043,
        start..start + string.len(),
        string,
        &format!("strings use double quotes, and {string} uses backticks"),
        "Write it between double quotes, closed where the string ends, or between `\"\"\"` if its text has several lines.",
    )
}

/// Asserts that below `string a = ` with a backtick left open, `below` is read as `meant`, and that its
/// strings `closed` have their own errors.
#[track_caller]
fn assert_keeps(below: &str, meant: &str, closed: &[&str]) {
    for (open, whole) in [
        ("`oops", "\"oops\""),
        ("`", "\"\""),
        ("`a ${id} b", "\"a\""),
    ] {
        for line_end in ["\n", "\r\n"] {
            let lines = |first: &str, below: &str| {
                format!("string a = {first}\n{below}").replace('\n', line_end)
            };
            let broken = lines(open, below);
            let mut expected = vec![never_closed("string a = ".len(), open)];
            for string in closed {
                let string = string.replace('\n', line_end);
                let start = at(&broken, &string, 0).start;
                expected.push(if string.contains('\n') {
                    over_lines(start, &string, "")
                } else {
                    on_one_line(start, &string)
                });
            }
            assert_reads_as(Entry::Body, &broken, &lines(whole, meant), &[], &expected);
        }
    }
}

#[test]
fn a_backtick_that_nothing_closes_ends_at_its_line() {
    let input = "string a = `oops";
    let expected = [never_closed("string a = ".len(), "`oops")];
    assert_reads_as(Entry::File, input, "string a = \"oops\"", &[], &expected);
    assert_keeps("", "", &[]);
    assert_keeps("log.info(a)\n", "log.info(a)\n", &[]);
    assert_keeps("string b = \"x\"\n", "string b = \"x\"\n", &[]);
}

#[test]
fn a_string_on_one_line_below_keeps_its_own_error() {
    assert_keeps(
        "string b = `world`\n",
        "string b = \"world\"\n",
        &["`world`"],
    );
    assert_keeps(
        "log.info(`world`, a)\n",
        "log.info(\"world\", a)\n",
        &["`world`"],
    );
    assert_keeps("return `world`\n", "return \"world\"\n", &["`world`"]);
    assert_keeps(
        "string b = `one`\nstring c = `two`\n",
        "string b = \"one\"\nstring c = \"two\"\n",
        &["`one`", "`two`"],
    );
}

/// The text of a short string, like `, `, looks like code that goes on behind a closed one.
#[test]
fn a_string_below_that_holds_only_a_sign_keeps_its_own_error() {
    for sign in [", ", ",", ") ", ".", ": "] {
        assert_keeps(
            &format!("string b = c.join(`{sign}`)\n"),
            &format!("string b = c.join(\"{sign}\")\n"),
            &[&format!("`{sign}`")],
        );
    }
}

#[test]
fn a_string_over_several_lines_below_keeps_its_own_error() {
    for string in ["`one\n  two`", "`\n  one\n  two\n`"] {
        assert_keeps(
            &format!("string b = {string}\nlog.info(b)\n"),
            "string b = \"x\"\nlog.info(b)\n",
            &[string],
        );
    }
}

#[test]
fn a_tagged_string_below_keeps_its_own_error() {
    for string in ["`select 1`", "`select 1\n  from b`", "`\n  select 1\n`"] {
        assert_keeps(
            &format!("List<Row> b = db.query(sql{string})\nlog.info(b)\n"),
            "List<Row> b = db.query(sql\"x\")\nlog.info(b)\n",
            &[string],
        );
    }
}

/// Every second one of them would close the one before it, if only the order counted.
#[test]
fn two_backticks_left_open_are_two_errors() {
    let input = "string a = `oops\nstring b = `again\nstring c = \"x\"\n";
    let expected = [
        never_closed(at(input, "`oops", 0).start, "`oops"),
        never_closed(at(input, "`again", 0).start, "`again"),
    ];
    let meant = "string a = \"oops\"\nstring b = \"again\"\nstring c = \"x\"\n";
    assert_reads_as(Entry::File, input, meant, &[], &expected);
}
