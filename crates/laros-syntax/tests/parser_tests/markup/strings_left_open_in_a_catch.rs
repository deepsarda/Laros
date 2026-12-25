//! A `"` in a `@catch`'s parentheses that no other one closes: "a string or a hole ends at its
//! line, and a broken statement resumes at the next line that can start one", and "what a broken
//! string swallowed ends at that line too, with no error of its own, since the string's error is the
//! one: … a start tag, its element when no closing tag for it stands on a later line, and each
//! bracket opened on that line" (Compiler → 10. The front end → The parser → Recovery, rule 3).

use laros_diagnostics::Code;

use super::left_open;
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error of a string that no quote closes on its line.
fn open_string(input: &str) -> Diag {
    diag(
        Code::S007,
        at(input, "\"", 0),
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    )
}

/// The error of a string's hole that its line cuts off.
fn open_hole(input: &str) -> Diag {
    diag(
        Code::S046,
        at(input, "@{", 0),
        "@{",
        "this `@{` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    )
}

/// The error at the first `<Boundary` of `input`, which nothing closes.
fn boundary_left_open(input: &str) -> Diag {
    diag(
        Code::S082,
        at(input, "<Boundary", 0),
        "<Boundary",
        "<Boundary> is never closed",
        "Close it with `</Boundary>`.",
    )
}

const RECORD: &str = "record R { string s }\n";

/// A component whose only line ends in a `@catch(` and `written`, above a record.
fn in_a_catch(written: &str) -> String {
    format!("component A() {{\n  <Boundary>@catch({written}\n}}\n{RECORD}")
}

macro_rules! one_open_string {
    ($($(#[$note:meta])* $name:ident: $input:expr;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(stringify!($name), Entry::File, input, &[open_string(input)]);
        }
    )*};
}

one_open_string! {
    a_quote_after_a_catchs_parenthesis: concat!(
        "component A() {\n",
        "  <Boundary>@catch(\"\n",
        "}\n",
        "record R { string s }\n",
    );
    a_quote_after_a_catchs_parenthesis_with_a_blank_before_it: concat!(
        "component A() {\n",
        "  <Boundary>@catch (\"\n",
        "}\n",
        "record R { string s }\n",
    );
    a_quote_after_the_parenthesis_of_a_catch_below_children: concat!(
        "component A() {\n",
        "  <Boundary><p>a</p>@catch(\"\n",
        "}\n",
        "record R { string s }\n",
    );
    /// The string takes the rest of its line, the closing tag included.
    a_quote_for_a_catchs_names_with_its_block_on_the_line: concat!(
        "component A() {\n",
        "  <Boundary>@catch(\") { <p>b</p> }</Boundary>\n",
        "}\n",
        "record R { string s }\n",
    );
    a_quote_for_a_catchs_second_name: concat!(
        "component A() {\n",
        "  <Boundary>@catch (err, \") { <p>b</p> }</Boundary>\n",
        "}\n",
        "record R { string s }\n",
    );
    /// A closing tag on a later line closes the boundary, and what follows it is whole.
    a_quote_for_a_catchs_names_in_a_boundary_over_lines: concat!(
        "component A() {\n",
        "  <Boundary>\n",
        "    <p>a</p>\n",
        "    @catch (\") { <p>b</p> }\n",
        "  </Boundary>\n",
        "  <p>c</p>\n",
        "}\n",
        "record R { string s }\n",
    );
}

/// Here the line ends with the file. The string is still the one error, and comes before the hole in it.
/// Each bracket and element opened on its line ends there with none of its own.
#[test]
fn a_string_left_open_in_a_catch_at_the_end_of_the_file_is_one_error() {
    let quote = "component A() { <Boundary>@catch(\"";
    let second_name = "component A() { <Boundary>@catch (err, \"";
    let quote_and_hole = "component A() { <Boundary>@catch(\"@{";
    for (name, input, errors) in [
        ("the_first", quote, vec![open_string(quote)]),
        ("the_second", second_name, vec![open_string(second_name)]),
        (
            "the_first_with_a_hole",
            quote_and_hole,
            vec![open_string(quote_and_hole), open_hole(quote_and_hole)],
        ),
    ] {
        assert_the_first_is_shown(
            &format!("a_quote_for_a_catchs_names_at_the_files_end_{name}"),
            Entry::File,
            input,
            &errors,
        );
    }
}

/// Its line cuts off both, and shows the first of them.
#[test]
fn a_string_with_a_hole_left_open_in_a_catch_is_one_error_at_the_string() {
    let input = in_a_catch("\"@{");
    assert_the_first_is_shown(
        "a_quote_and_a_hole_after_a_catchs_parenthesis",
        Entry::File,
        &input,
        &[open_string(&input), open_hole(&input)],
    );
}

/// Quotes that Laros's strings don't have, open or closed, take the rest of the line as `"` does.
/// Text in backticks may have had several lines, so its advice names `"""` too.
#[test]
fn a_backtick_or_a_single_quote_in_a_catch_is_one_error() {
    let or_lines = ", or between `\"\"\"` if its text has several lines";
    for (name, written, uses, or_lines) in [
        (
            "a_backtick_after_a_catchs_parenthesis",
            "`",
            "backticks",
            or_lines,
        ),
        (
            "a_single_quote_after_a_catchs_parenthesis",
            "'",
            "single ones",
            "",
        ),
        (
            "a_backtick_for_a_catchs_names_with_its_block_on_the_line",
            "`) { <p>b</p> }</Boundary>",
            "backticks",
            or_lines,
        ),
    ] {
        let input = in_a_catch(written);
        let error = diag(
            Code::S043,
            at(&input, written, 0),
            written,
            &format!("strings use double quotes, and {written} uses {uses}"),
            &format!("Write it between double quotes, closed where the string ends{or_lines}."),
        );
        assert_parse(name, Entry::File, &input, &[error]);
    }
}

/// A character that can't stand after a name is its own one error, and the fallback stays.
#[test]
fn a_stray_character_after_a_catchs_names_is_one_error_and_its_block_stays() {
    let cannot_stand = |input: &str, written: &str| {
        diag(
            Code::S002,
            at(input, written, 0),
            written,
            &format!("`{written}` can't stand in code"),
            "Remove this character.",
        )
    };
    let ends_a_comment = |input: &str, written: &str| {
        diag(
            Code::S005,
            at(input, written, 0),
            written,
            "--> ends a comment, and no comment is open here",
            "Remove it, or add the <!-- it was meant to close.",
        )
    };
    for (name, names, written) in [
        ("a_dollar_sign_after_a_catchs_names", "(err, ctx$)", "$"),
        ("a_hash_after_a_catchs_first_name", "(err#, ctx)", "#"),
        (
            "a_comments_end_after_a_catchs_names",
            "(err, ctx-->)",
            "-->",
        ),
    ] {
        let input = format!(
            "component A() {{\n  <Boundary>@catch {names} {{ <p>b</p> }}</Boundary>\n}}\n{RECORD}"
        );
        let error = if written == "-->" {
            ends_a_comment(&input, written)
        } else {
            cannot_stand(&input, written)
        };
        assert_parse(name, Entry::File, &input, &[error]);
    }
}

/// With no string on its line, the boundary and the parenthesis are what's left open: nothing
/// swallowed their closers. Both are on one line, which shows the first.
#[test]
fn a_catch_cut_off_in_its_names_leaves_its_parenthesis_and_its_boundary_open() {
    for (name, names) in [
        ("a_catch_cut_off_after_its_parenthesis", ""),
        ("a_catch_cut_off_after_its_first_name", "e"),
    ] {
        let input = in_a_catch(names);
        let expected = [boundary_left_open(&input), left_open(&input, "(", 1, "`)`")];
        assert_the_first_is_shown(name, Entry::File, &input, &expected);
    }
}

/// A boundary that opened on an earlier line isn't what the string swallowed: nothing closes it, as
/// with any element around an open string.
#[test]
fn a_boundary_of_an_earlier_line_that_nothing_closes_is_an_error_beside_the_string() {
    let input = concat!(
        "component A() {\n",
        "  <Boundary>\n",
        "    <p>a</p>\n",
        "    @catch(\"\n",
        "}\n",
        "record R { string s }\n",
    );
    assert_parse(
        "a_boundary_of_an_earlier_line_that_nothing_closes",
        Entry::File,
        input,
        &[boundary_left_open(input), open_string(input)],
    );
}

/// "Anywhere else, code included, it's one error at the `@`" (Markup → @catch, rule 1): what its
/// parentheses hold goes with it.
#[test]
fn a_quote_in_a_misplaced_catch_is_the_misplaced_catchs_one_error() {
    let input = concat!(
        "component A() {\n",
        "  <div>@catch(\"\n",
        "}\n",
        "record R { string s }\n",
    );
    assert_parse(
        "a_quote_in_a_misplaced_catch",
        Entry::File,
        input,
        &[diag(
            Code::S128,
            at(input, "@catch", 0),
            "@catch",
            "@catch stands only inside a <Boundary>, as its last child",
            "Move it to the end of a <Boundary>, or remove it.",
        )],
    );
}
