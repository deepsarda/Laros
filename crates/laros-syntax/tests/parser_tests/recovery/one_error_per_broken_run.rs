//! A run of broken text is one error, never one per token (Compiler → 10. The front end → The
//! parser → Recovery, rule 1: "On a token it can't use, it reports one error, then leaves a
//! token of the set to the parent, or wraps tokens in one error node until one fits again").
//! The error is at the first token no production can take there, and the run's tokens are one
//! error node, up to a token of the list's recovery set: `)` and `,` for brackets (rule 2: a
//! bracket's own closer is never swallowed), and `}` or a word that starts a declaration or a
//! statement for a body, whose run also ends at its line (rule 3).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, check, diag};

fn expected_found(input: &str, found: &str, nth: usize, expected: &str) -> Diag {
    diag(
        Code::S020,
        behind_the_token_before(input, found, nth),
        "",
        &format!("expected {expected}, found `{found}`"),
        &format!("Add {expected} here."),
    )
}

fn value_missing_after(input: &str, found: &str, nth: usize, operator: &str) -> Diag {
    diag(
        Code::S065,
        behind_the_token_before(input, found, nth),
        "",
        &format!("a value is missing after `{operator}`"),
        &format!("Write the value, or remove the `{operator}`."),
    )
}

/// `(a b)`: `b` can't follow `a` inside the brackets, so it's the one error, and the `)` still
/// closes them (rule 2), so the `if`'s block and the value after them read on.
#[test]
fn a_second_value_inside_brackets_is_one_error_and_the_bracket_still_closes() {
    let input = "if (a b) { g(a) }\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [expected_found(input, "b", 0, "`)`")]);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);

    let input = "number c = (a b)\n";
    let checked = check(Entry::Body, input);
    // The first `b` of the text is in `number`.
    assert_eq!(checked.diags, [expected_found(input, "b", 1, "`)`")]);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// The run goes on over the line that starts with an operator, up to the bracket's own `)`.
#[test]
fn a_second_value_inside_brackets_over_lines_is_one_error_up_to_their_close() {
    for (name, input) in [
        (
            "second_value_in_a_condition_over_lines",
            "if (a b\n  && c) { d() }\ny = 2\n",
        ),
        (
            "second_value_in_parentheses_over_lines",
            "x = (a b\n  + c)\ny = 2\n",
        ),
    ] {
        let expected = [expected_found(input, "b", 0, "`)`")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input:?}");
    }
}

/// With nothing on its left, an operator and all after it on its line are one run.
#[test]
fn an_operator_where_a_value_starts_is_one_error_over_its_line() {
    for (name, input, operator) in [
        (
            "and_with_nothing_on_its_left",
            "x = && b || c\ny = 2\n",
            "&&",
        ),
        (
            "times_with_nothing_on_its_left",
            "x = * 2 + 1\ny = 2\n",
            "*",
        ),
    ] {
        let expected = [value_missing_after(input, operator, 0, "=")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
    }
}

/// After an operator, a run of operators that can't start a value is one error, right behind the first,
/// with the run to the value after it in one error node, as in the spec's `price +* 2`.
#[test]
fn a_run_of_operators_after_an_operator_is_one_error_behind_it() {
    let input = "x * * * * 2\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [value_missing_after(input, "*", 1, "*")]);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);

    // `??????` is three `??`: the second can't start the first one's right side.
    let input = "x??????\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [value_missing_after(input, "??", 1, "??")]);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// Laros has no `>>` or `<<`, so two apart from each other are no operator either: a value goes
/// between them.
#[test]
fn two_comparisons_in_a_row_are_one_error_behind_the_first() {
    for (name, input, operator) in [
        ("two_greater_thans_apart", "x = a > > b\ny = 2\n", ">"),
        ("two_less_thans_apart", "x = a < < b\ny = 2\n", "<"),
    ] {
        let expected = [value_missing_after(input, operator, 1, operator)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
    }
}

/// `x.` followed by more dots: the member name is missing behind the first `.`, and the dots and the
/// name after them are one run.
#[test]
fn a_run_of_dots_after_a_member_dot_is_one_error() {
    for (name, input) in [
        ("two_dots_before_a_members_name", "x = a..b\ny = 2\n"),
        ("dots_and_blanks_before_a_members_name", "x.. .. ..z\n"),
    ] {
        let expected = [expected_found(input, ".", 1, "a member name")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ERROR), 1, "{input:?}");
    }
}

/// The dot that ends a line and the one that starts the next are one too many, so the name is missing at
/// that line's end, and so is the second at a line's end: the chain goes on, and so does the next
/// statement.
#[test]
fn a_dot_too_many_at_a_lines_end_is_one_error_and_the_lines_below_stay() {
    for (name, input, found) in [
        (
            "dot_at_the_end_and_at_the_start_of_a_chains_lines",
            "x = a.b.\n  .c()\n  .d()\ny = 2\n",
            "a line break",
        ),
        ("two_dots_at_a_lines_end", "x = a.b..\ny = 2\n", "`.`"),
    ] {
        let end = "x = a.b.".len();
        let expected = [diag(
            Code::S020,
            end..end,
            "",
            &format!("expected a member name, found {found}"),
            "Add a member name here.",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
    }
}

/// A body's junk run stops only at `}`, at a word that starts a declaration or a statement, or
/// at its line's end: `foo` and `bar` are names, not such words, so `* foo bar` is one run and
/// one error over all of it.
#[test]
fn a_junk_run_in_a_body_takes_the_names_after_it_to_the_lines_end() {
    let input = "* foo bar\ng()\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [diag(
            Code::S077,
            at(input, "* foo bar", 0),
            "* foo bar",
            "`* foo bar` can't start a statement",
            "Remove it, or complete the statement it belongs to.",
        )]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}

/// Values separated by `,` where one value goes: one error, from the first `,` (the first token
/// no production can take there) over the rest of the line, which is one error node, whatever
/// follows it, as a junk run's error covers the run. Laros has no comma operator, so the error
/// says so.
#[test]
fn values_separated_by_commas_where_one_goes_are_one_error_at_the_first_comma() {
    for line in [
        "x = a, b, c, d\n",
        "x = 1, y = 2, z = 3\n",
        "return a, b, c\n",
    ] {
        let input = format!("{line}g()\n");
        let checked = check(Entry::Body, &input);
        let run = &line[line.find(',').expect("a comma")..line.len() - 1];
        assert_eq!(
            checked.diags,
            [diag(
                Code::S098,
                at(&input, run, 0),
                run,
                "a `,` can't join two statements or two values: Laros has no comma operator",
                "Write each statement on a line of its own, without the `,`.",
            )],
            "{line:?}"
        );
        assert_eq!(checked.count(SyntaxKind::ERROR), 1, "{line:?}");
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1, "{line:?}");
    }
}
