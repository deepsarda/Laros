//! A string's `@{` hole "ends at its line" (Compiler → 10. The front end → The parser →
//! Recovery, rule 3), so what's still open in it there, a value, a call, a tag, an `if` or
//! another hole, is the one mistake: one error, at the `@{`, and the next line reads as usual.

use laros_diagnostics::Code;

use super::{assert_the_first_is_shown, behind_the_token_before, mistakes};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `nth` `@{` of `input`, a hole with no `}` on its line.
fn not_closed(input: &str, nth: usize) -> Diag {
    diag(
        Code::S046,
        at(input, "@{", nth),
        "@{",
        "this `@{` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    )
}

macro_rules! one_error_at_the_hole {
    ($($name:ident: $input:literal, hole $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(stringify!($name), Entry::Body, input, &[not_closed(input, $nth)]);
        }
    )*};
}

one_error_at_the_hole! {
    a_hole_open_after_an_operator: "s = \"@{a +\nt = 2\n", hole 0;
    a_hole_open_inside_a_calls_arguments: "s = \"@{f(a,\nt = 2\n", hole 0;
    a_hole_open_inside_an_element: "s = \"@{<b>x\nt = 2\n", hole 0;
    // Its `if` has no `else`, and it's the hole that never ended: no error for the `else`.
    a_hole_open_after_an_ifs_value: "s = \"@{if (c) \"x\"\nt = 2\n", hole 0;
    // The inner hole breaks off, and the call, the strings and the outer hole around it end at the same
    // line with it, which shows the outer one.
    a_hole_open_inside_another_hole: "s = \"@{f(\"@{(b\nt = 2\n", hole 0;
    // The lines below are the string's text again.
    a_hole_open_at_its_line_in_a_multi_line_string:
        "s = \"\"\"\n  @{a +\n  b}\n  \"\"\"\nt = 2\n", hole 0;
}

/// "A `@{` closed on a later line, with the string's own quote after its `}` on that line, takes
/// the lines between with it: `"sum @{a +` above `b}"` is the one error at the `@{`, and the
/// statement goes on after the quote."
mod closed_on_a_later_line {
    use super::*;

    one_error_at_the_hole! {
        a_hole_closed_on_the_next_line_with_its_strings_quote:
            "s = \"sum @{a +\nb}\" + c\nt = 2\n", hole 0;
        a_hole_over_four_lines_that_holds_a_match:
            "s = \"@{match (a) {\n  1 => \"x\"\n  _ => \"y\"\n}}\"\nt = 2\n", hole 0;
    }

    /// Whatever the hole holds between, a call, a lambda's block, a map or a comment, and
    /// whatever text or whole hole stands before the string's quote. The statement below each is
    /// its own.
    #[test]
    fn what_the_hole_and_the_string_hold_makes_no_second_error() {
        let input = concat!(
            "s = \"sum @{a\n}\"\n",
            "s = \"sum @{a\n  } items\"\n",
            "s = \"sum @{a +\n  b} and @{c}\"\n",
            "s = \"sum @{f(a,\n  \"b\",\n  c)}\"\n",
            "s = \"sum @{run(() => {\n  a()\n  b()\n})}\"\n",
            "s = \"sum @{f({\n  a: 1,\n  b: \"x\"\n})} done\"\n",
            "s = \"sum @{a + <!-- one -->\n  b}\"\n",
            "t = 2\n",
        );
        let checked = assert_parse(
            "holes_closed_on_a_later_line",
            Entry::Body,
            input,
            &[0, 1, 2, 4, 5, 6, 7].map(|nth| not_closed(input, nth)),
        );
        let statements: Vec<_> = checked.root().children().map(|node| node.kind()).collect();
        assert_eq!(statements, [laros_syntax::SyntaxKind::ASSIGN_STMT; 8]);
    }

    /// The arguments after the string, the call's `)` and the markup around it go on.
    #[test]
    fn what_stands_around_the_string_goes_on_after_its_quote() {
        let input = concat!(
            "component C() {\n",
            "  f(sql\"select @{a +\n    b}\")\n",
            "  f(a: \"x @{b +\n    c}\", d: 2)\n",
            "  <p>@{\"a @{b +\n    c}\"}</p>\n",
            "  <b>x</b>\n",
            "}\n",
        );
        assert_parse(
            "text_around_holes_closed_on_a_later_line",
            Entry::File,
            input,
            // The third is the insertion around the last string.
            &[0, 1, 3].map(|nth| not_closed(input, nth)),
        );
    }

    /// The inner string's quote stands after the inner hole's `}`, so what's around it goes on.
    #[test]
    fn a_hole_inside_another_closed_on_the_next_line_is_one_error() {
        for input in [
            "s = \"a @{\"b @{c +\nd}\"}\"\nt = 2\n",
            "s = \"a @{f(\"b @{c +\nd}\")} e\"\nt = 2\n",
        ] {
            let checked = crate::check(Entry::Body, input);
            assert_eq!(checked.diags, [not_closed(input, 1)], "{input}");
        }
    }
}

/// The hole and the value missing in it are two mistakes of one line, and the lines the hole takes add
/// none.
#[test]
fn a_hole_closed_on_a_later_line_is_shown_before_the_value_missing_in_it() {
    let input = "s = \"sum @{a + * 2\n  b}\"\nt = 2\n";
    assert_the_first_is_shown(
        "missing_value_in_a_hole_closed_on_a_later_line",
        Entry::Body,
        input,
        &[
            not_closed(input, 0),
            diag(
                Code::S065,
                behind_the_token_before(input, "*", 0),
                "",
                "a value is missing after `+`",
                "Write the value, or remove the `+`.",
            ),
        ],
    );
}

/// With no quote after a `}` on a later line, the string ended with its own line, and so did
/// what its line opened: the hole.
#[test]
fn a_hole_that_no_later_line_closes_ends_with_its_line() {
    let input = concat!(
        "function void f() {\n",
        "  if (a) {\n",
        "    log.info(\"a @{b)\n",
        "  } else { log.info(\"c\") }\n",
        "  log.info(\"d @{e)\n",
        "  g()\n",
        "}\n",
    );
    assert_parse(
        "holes_no_later_line_closes",
        Entry::File,
        input,
        &[not_closed(input, 0), not_closed(input, 1)],
    );
}

/// With its hole closed on its line, the `if` is a value like any other.
#[test]
fn an_if_with_no_else_in_a_closed_hole_is_the_ifs_error() {
    let input = "s = \"@{if (c) \"x\"}\"\nt = 2\n";
    assert_parse(
        "an_if_with_no_else_in_a_hole",
        Entry::Body,
        input,
        &[diag(
            Code::S094,
            at(input, "if", 0),
            "if",
            "this `if` is a value, so it needs an `else`",
            "Add the `else`, like: else \"\".",
        )],
    );
}

/// A line that starts with an operator goes on with the statement above it, here after its broken
/// string, so what's wrong on it is its own: a run of operators, and a `)` that closes nothing, which
/// the first hides.
#[test]
fn junk_on_the_line_below_an_open_hole_is_that_lines_own_error() {
    let input = "s = \"@{if (a\n* / b)\nt = 2\n";
    let errors = [
        not_closed(input, 0),
        diag(
            Code::S021,
            at(input, "(", 0),
            "(",
            "this `(` is never closed",
            "Close it with `)`.",
        ),
        diag(
            Code::S065,
            behind_the_token_before(input, "/", 0),
            "",
            "a value is missing after `*`",
            "Write the value, or remove the `*`.",
        ),
        diag(
            Code::S022,
            at(input, ")", 0),
            ")",
            "this `)` closes nothing: no `(` is open here",
            "Remove it, or add the `(` it was meant to close.",
        ),
    ];
    let shown = [errors[0].clone(), errors[2].clone()];
    let checked = assert_parse("junk_below_an_open_hole", Entry::Body, input, &shown);
    assert_eq!(mistakes(&checked), errors);
}
