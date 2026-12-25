//! Brackets by the thousand that never close, or close the wrong way: the errors are the ones the
//! rules give and no more (Compiler → 10. The front end → The parser → Recovery), and the parse
//! looks ahead over each bracket once, however many there are.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;
use laros_test_support::fuzz::growth::{Shape, assert_linear};

use super::on_small_stack;
use crate::{Checked, Diag, Entry, check, diag, test_file};

/// `open` many times over at a file's top level, then `close` as often, for the growth check.
const fn brackets(name: &'static str, open: &'static str, close: &'static str) -> Shape {
    Shape {
        name,
        levels: 0,
        before: "",
        open,
        middle: "",
        close,
        after: "",
    }
}

/// The same in a value, where each `(` could open a lambda. A repetition opens `levels` of the
/// nesting levels.
const fn in_a_value(shape: Shape, name: &'static str, levels: usize) -> Shape {
    Shape {
        name,
        levels,
        before: "number a = ",
        ..shape
    }
}

/// Eight times as many brackets take about eight times as long, on any machine. A look ahead that
/// started again at every bracket would make it 64 times or more.
#[test]
fn a_parse_takes_time_in_step_with_how_many_brackets_there_are() {
    let types = brackets("parentheses and angles that could open a type", "(A<(", "");
    let closed = brackets("parentheses closed by square brackets", "(", "]");
    let shapes = [
        types,
        in_a_value(types, "parentheses and angles in a value", 2),
        closed,
        in_a_value(
            closed,
            "parentheses closed by square brackets in a value",
            1,
        ),
        in_a_value(brackets("", "(", ""), "open parentheses in a value", 1),
    ];
    assert_linear("parsing brackets", &shapes, |text| {
        Entry::File.parse(&test_file(), text);
    });
}

/// Parses `input` as a file and hands the parse to `assert`, on a small stack.
fn parsed(input: String, assert: impl FnOnce(&Checked) + Send + 'static) {
    on_small_stack(move || assert(&check(Entry::File, &input)));
}

/// The one error node, and the whole input in it, under the one error at its first bracket.
fn assert_one_run(checked: &Checked, input: &str) {
    assert_eq!(
        checked.diags,
        [diag(
            Code::S072,
            0..1,
            "(",
            "a file's top level holds declarations and setup statements, so `(` can't stand here",
            "Move it into the component or function that uses it.",
        )]
    );
    let nodes: Vec<(SyntaxKind, String)> = checked
        .root()
        .children()
        .map(|node| (node.kind(), node.text().to_string()))
        .collect();
    assert_eq!(nodes, [(SyntaxKind::ERROR, input.to_owned())]);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// "One that's never closed is reported at that bracket", up to the limit: the 1,001st is the
/// nesting error, and the rest of the file is its one error node. On their one line, the first is the
/// error that's shown.
#[test]
fn ten_thousand_open_parens_are_found_each_up_to_the_nesting_limit() {
    let before = "number a = ";
    parsed(format!("{before}{}", "(".repeat(10_000)), move |checked| {
        let mut expected: Vec<Diag> = (0..1_000)
            .map(|nth| before.len() + nth)
            .map(|at| {
                diag(
                    Code::S021,
                    at..at + 1,
                    "(",
                    "this `(` is never closed",
                    "Close it with `)`.",
                )
            })
            .collect();
        let over = before.len() + 1_000;
        expected.push(diag(
            Code::S019,
            over..over + 1,
            "(",
            "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
            "Move part of it into a function or a component of its own.",
        ));
        assert_eq!(checked.diags, expected[..1]);
        assert_eq!(checked.found, expected);
        assert_eq!(checked.count(SyntaxKind::PAREN_EXPR), 1_000);
        let errors: Vec<String> = checked
            .root()
            .descendants()
            .filter(|node| node.kind() == SyntaxKind::ERROR)
            .map(|node| node.text().to_string())
            .collect();
        assert_eq!(errors, ["(".repeat(9_000)]);
    });
}

/// `(A<(` could open a lambda's parameters, a type in parentheses or a comparison: each `(` and
/// each `<` is a look ahead of its own, inside the one before.
#[test]
fn a_thousand_parens_and_angles_that_could_open_a_type_are_one_error() {
    let input = "(A<(".repeat(1_000);
    parsed(input.clone(), move |checked| {
        assert_one_run(checked, &input)
    });
}

#[test]
fn parens_closed_by_as_many_square_brackets_at_the_top_level_are_one_error() {
    let input = format!("{}{}", "(".repeat(10_000), "]".repeat(10_000));
    parsed(input.clone(), move |checked| {
        assert_one_run(checked, &input)
    });
}
