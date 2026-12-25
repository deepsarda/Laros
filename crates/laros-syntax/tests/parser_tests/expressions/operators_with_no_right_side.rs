//! A binary operator with no value after it: "a value is missing after `+`", with the operator that
//! is written there in the message and in the fix (Language specification → How to read this
//! specification → Grammar notation, its four errors). The error stands right behind the operator,
//! whatever follows it.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, check, diag};

/// Every operator between two values (Language specification → Expressions → Precedence, levels 3
/// to 9). `is` has a type on its right.
const OPERATORS: [&str; 14] = [
    "*", "/", "%", "+", "-", "<", "<=", ">", ">=", "==", "!=", "&&", "||", "??",
];

/// Code with an operator where the `§` stands, and no right side.
const PLACES: [(Entry, &str); 7] = [
    (Entry::Body, "x = a §"),
    (Entry::Body, "x = a §\nnumber y = 2\n"),
    (Entry::Body, "x = f(a §)\ny = 2\n"),
    (Entry::Body, "x = [a §, b]\ny = 2\n"),
    (Entry::Body, "if (a §) { b() }\ny = 2\n"),
    (Entry::Body, "x = () => { a § }\ny = 2\n"),
    (Entry::Content, "<p>@{a §}</p>\n"),
];

/// The error right behind `operator`, which ends at byte `end`.
fn no_value(end: usize, operator: &str) -> Diag {
    diag(
        Code::S065,
        end..end,
        "",
        &format!("a value is missing after `{operator}`"),
        &format!("Write the value, or remove the `{operator}`."),
    )
}

#[test]
fn every_operator_with_no_value_after_it_is_one_error_that_names_it() {
    let mut wrong = Vec::new();
    for operator in OPERATORS {
        for (entry, text) in PLACES {
            let input = text.replace('§', operator);
            let end = text.find('§').expect("a place") + operator.len();
            let expected = no_value(end, operator);
            let checked = check(entry, &input);
            let one_value = checked.count(SyntaxKind::BIN_EXPR) == 1;
            let nothing_skipped = checked.count(SyntaxKind::ERROR) == 0;
            if checked.diags != [expected] || !one_value || !nothing_skipped {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n{}",
                    checked.diags,
                    checked.parse.dump_tree()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_tree_of_every_operator_with_no_value_after_it() {
    let input: String = OPERATORS
        .iter()
        .map(|operator| format!("x = f(a {operator})\n"))
        .collect();
    let mut line = 0;
    let expected = OPERATORS.map(|operator| {
        let end = line + format!("x = f(a {operator}").len();
        line = end + ")\n".len();
        no_value(end, operator)
    });
    assert_parse(
        "every_operator_with_no_right_side",
        Entry::Body,
        &input,
        &expected,
    );
}
