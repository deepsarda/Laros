//! Brackets by the thousand that never close, or close the wrong way: the errors are the ones the
//! rules give and no more (Compiler → 10. The front end → The parser → Recovery), and the parse
//! looks ahead over each bracket once. A look ahead that started again at every bracket would
//! read the longest of these billions of times.

use std::sync::mpsc::channel;
use std::time::Duration;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::on_small_stack;
use crate::{Checked, Diag, Entry, check, diag, test_file};

/// Far more than any of these parses takes, on any machine, and far less than a parse whose time
/// grows with the square of the input.
const DEADLINE: Duration = Duration::from_secs(60);

/// Parses `input` as a file, fails unless that's over by [`DEADLINE`], and hands the whole parse
/// to `assert`.
fn parsed_in_time(input: String, assert: impl FnOnce(&Checked) + Send + 'static) {
    let (done, parsed) = channel();
    let text = input.clone();
    std::thread::spawn(move || {
        Entry::File.parse(&test_file(), &text);
        // The test may have given up by now.
        let _ = done.send(());
    });
    parsed
        .recv_timeout(DEADLINE)
        .unwrap_or_else(|_| panic!("{} bytes didn't parse in {DEADLINE:?}", input.len()));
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
/// nesting error, and the rest of the file is its one error node.
#[test]
fn ten_thousand_open_parens_are_an_error_each_up_to_the_nesting_limit() {
    let before = "number a = ";
    parsed_in_time(format!("{before}{}", "(".repeat(10_000)), move |checked| {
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
        assert_eq!(checked.diags, expected);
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
    parsed_in_time(input.clone(), move |checked| {
        assert_one_run(checked, &input)
    });
}

#[test]
fn parens_closed_by_as_many_square_brackets_at_the_top_level_are_one_error() {
    let input = format!("{}{}", "(".repeat(64_000), "]".repeat(64_000));
    parsed_in_time(input.clone(), move |checked| {
        assert_one_run(checked, &input)
    });
}
