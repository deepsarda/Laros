//! A run of broken text is one error, never one per token (Compiler → 10. The front end → The
//! parser → Recovery, rule 1: "On a token it can't use, it reports one error, then leaves a
//! token of the set to the parent, or wraps tokens in one error node until one fits again").
//! The error is at the first token no production can take there, and the run's tokens are one
//! error node, up to a token of the list's recovery set: `)` and `,` for brackets (rule 2: a
//! bracket's own closer is never swallowed), and `}` or a word that starts a declaration or a
//! statement for a body, whose run also ends at its line (rule 3).

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S065, S067},
};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, assert_parse, assert_tree, at, behind, check, diag};

/// `(a b)`: `b` can't follow `a` inside the brackets, so it's the one error, and the `)` still
/// closes them (rule 2), so the `if`'s block and the value after them read on.
#[test]
fn a_second_value_inside_brackets_is_one_error_and_the_bracket_still_closes() {
    let input = "if (a b) { g(a) }\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["b"])
            },
            at(input, "b", 0),
            "b"
        )]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);

    let input = "number c = (a b)\n";
    let checked = check(Entry::Body, input);
    // The first `b` of the text is in `number`.
    assert_eq!(
        checked.diags,
        [diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["b"])
            },
            at(input, "b", 1),
            "b"
        )]
    );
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
        let expected = [diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["b"]),
            },
            at(input, "b", 0),
            "b",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input:?}");
    }
}

/// With nothing on its left, an operator and all after it on its line are one run.
#[test]
fn an_operator_where_a_value_starts_is_one_error_over_its_line() {
    for input in ["x = && b || c\ny = 2\n", "x = * 2 + 1\ny = 2\n"] {
        let expected = [diag(
            S065::Value {
                sign: "=",
                what: NoteId::MissingValue,
            },
            behind(input, "=", 0),
            "",
        )];
        let checked = assert_errors(Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
    }
}

/// After an operator, a run of operators that can't start a value is one error, right behind the first,
/// with the run to the value after it in one error node, as in the spec's `price +* 2`.
#[test]
fn a_run_of_operators_after_an_operator_is_one_error_behind_it() {
    let input = "x * * * * 2\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [diag(
            S065::Value {
                sign: "*",
                what: NoteId::MissingValue
            },
            behind(input, "*", 0),
            ""
        )
        .not_safe_over(at(input, "* ", 0), "")]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);

    // `??????` is three `??`: the second can't start the first one's right side.
    let input = "x??????\n";
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [diag(
            S065::Value {
                sign: "??",
                what: NoteId::MissingValue
            },
            behind(input, "?", 1),
            ""
        )
        .not_safe_over(at(input, "??", 0), "")]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// `x.` followed by more dots: the member name is missing behind the first `.`, and the dots and the
/// name after them are one run.
#[test]
fn a_run_of_dots_after_a_member_dot_is_one_error() {
    for (name, input) in [
        ("two_dots_before_a_members_name", "x = a..b\ny = 2\n"),
        ("dots_and_blanks_before_a_members_name", "x.. .. ..z\n"),
    ] {
        let checked = assert_tree(name, Entry::Body, input);
        assert_eq!(checked.count(SyntaxKind::ERROR), 1, "{input:?}");
    }
}

/// The dot that ends a line and the one that starts the next are one too many, so the name is missing at
/// that line's end, and so is the second at a line's end: the chain goes on, and so does the next
/// statement.
#[test]
fn a_dot_too_many_at_a_lines_end_is_one_error_and_the_lines_below_stay() {
    for input in ["x = a.b.\n  .c()\n  .d()\ny = 2\n", "x = a.b..\ny = 2\n"] {
        let end = "x = a.b.".len();
        let expected = [diag(
            S020::AfterADot {
                before: NoteId::Quoted.with(["b"]),
            },
            end..end,
            "",
        )
        .not_safe_over(at(input, ".", 1), "")];
        let checked = assert_errors(Entry::Body, input, &expected);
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
            S020::Leftover {
                found: NoteId::This
            },
            at(input, "* foo bar", 0),
            "* foo bar"
        )
        .not_safe("")]
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}

/// Values separated by `,` where one value goes: one error, at the first `,` (the first token no
/// production can take there). The rest of the line is one error node, whatever follows it. Laros has no
/// comma operator, so the error asks for a list, or for lines of their own.
#[test]
fn values_separated_by_commas_where_one_goes_are_one_error_at_the_first_comma() {
    for (line, message) in [
        (
            "x = a, b, c, d\n",
            Message::from(S067::CommaBetweenValues {}),
        ),
        ("x = 1, y = 2, z = 3\n", Message::from(S067::Comma {})),
        (
            "return a, b, c\n",
            Message::from(S067::CommaBetweenValues {}),
        ),
    ] {
        let input = format!("{line}g()\n");
        let checked = check(Entry::Body, &input);
        let expected = [diag(message, at(&input, ",", 0), ",").with_its_edit(Entry::Body, &input)];
        assert_eq!(checked.diags, expected, "{line:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 1, "{line:?}");
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1, "{line:?}");
    }
}
