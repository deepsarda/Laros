//! A string's `@{` hole "ends at its line" (Compiler → 10. The front end → The parser →
//! Recovery, rule 3), so what's still open in it there, a value, a call, a tag or an `if`, is the
//! one mistake: one error, at the `@{`, and the next line reads as usual.

use laros_diagnostics::{
    NoteId,
    messages::{S021, S022, S046, S065, S094},
};

use super::{assert_the_first_is_shown, behind_the_token_before, mistakes};
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// The error at the `nth` `@{` of `input`, a hole with no `}` on its line.
fn not_closed(input: &str, nth: usize) -> Diag {
    diag(S046 {}, at(input, "@{", nth), "@{")
}

/// The error at the `nth` `@{` of `input`, a hole that lacks only its `}`. The quick fix makes it text.
pub(crate) fn left_open(input: &str, nth: usize) -> Diag {
    let hole = at(input, "@{", nth);
    let before = hole.start..hole.start;
    diag(S021::Value {}, hole, "@{").not_safe_over(before, "\\")
}

macro_rules! one_error_at_the_hole {
    ($($name:ident: $input:literal, hole $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(Entry::Body, input, &[not_closed(input, $nth)]);
        }
    )*};
}

one_error_at_the_hole! {
    a_hole_open_after_an_operator: "s = \"@{a +\nt = 2\n", hole 0;
    a_hole_open_inside_a_calls_arguments: "s = \"@{f(a,\nt = 2\n", hole 0;
    a_hole_open_inside_an_element: "s = \"@{<b>x\nt = 2\n", hole 0;
    // The lines below are the string's text again.
    a_hole_open_at_its_line_in_a_multi_line_string:
        "s = \"\"\"\n  @{a +\n  b}\n  \"\"\"\nt = 2\n", hole 0;
}

/// The quote at the line's end is the string's own, so nothing runs over the line and only the `}` is
/// missing. An `if` there has no `else`, which is no error beside the hole's.
#[test]
fn a_hole_whose_line_ends_with_the_strings_quote_is_never_closed() {
    for input in [
        "s = \"@{if (c) \"x\"\nt = 2\n",
        "s = \"hi @{a + \"b\"\nt = 2\n",
    ] {
        assert_errors(Entry::Body, input, &[left_open(input, 0)]);
    }
    // Here the `}` stands on the line below.
    let input = "s = \"hi @{a + \"b\"\n}\"\nt = 2\n";
    assert_errors(Entry::Body, input, &[not_closed(input, 0)]);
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
        let statements = [
            "s = \"sum @{a\n}\"\n",
            "s = \"sum @{a\n  } items\"\n",
            "s = \"sum @{a +\n  b} and @{c}\"\n",
            "s = \"sum @{f(a,\n  \"b\",\n  c)}\"\n",
            "s = \"sum @{run(() => {\n  a()\n  b()\n})}\"\n",
            "s = \"sum @{f({\n  a: 1,\n  b: \"x\"\n})} done\"\n",
            "s = \"sum @{a + <!-- one -->\n  b}\"\n",
        ];
        // Each alone too: a line further down that ends like it could be what closes its hole.
        for statement in statements {
            let input = format!("{statement}t = 2\n");
            assert_errors(Entry::Body, &input, &[not_closed(&input, 0)]);
        }
        let input = &(statements.concat() + "t = 2\n");
        let checked = assert_errors(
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
        assert_errors(
            Entry::File,
            input,
            // The third is the insertion around the last string.
            &[0, 1, 3].map(|nth| not_closed(input, nth)),
        );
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
                S065::Value {
                    sign: "+",
                    what: NoteId::MissingValue,
                },
                behind_the_token_before(input, "*", 0),
                "",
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
    assert_errors(
        Entry::File,
        input,
        &[not_closed(input, 0), not_closed(input, 1)],
    );
}

/// With its hole closed on its line, the `if` is a value like any other.
#[test]
fn an_if_with_no_else_in_a_closed_hole_is_the_ifs_error() {
    let input = "s = \"@{if (c) \"x\"}\"\nt = 2\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(S094::If {}, at(input, "if", 0), "if")],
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
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        ),
        diag(
            S065::Value {
                sign: "*",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, "/", 0),
            "",
        )
        .with_its_edit(Entry::Body, input),
        diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 0),
            ")",
        )
        .not_safe(""),
    ];
    let shown = [errors[0].clone(), errors[2].clone()];
    let checked = assert_parse("junk_below_an_open_hole", Entry::Body, input, &shown);
    assert_eq!(mistakes(&checked), errors);
}
