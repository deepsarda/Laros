//! A binary operator with no value after it: "a value is missing after `+`", with the operator that
//! is written there in the message and in the fix (Language specification → How to read this
//! specification → Grammar notation, its four errors). The error stands right behind the operator,
//! whatever follows it.

use std::slice;

use laros_diagnostics::{NoteId, messages::S065, words::Place::Between};
use laros_syntax::SyntaxKind;

use super::operators_of_other_languages_in_every_place::row;
use crate::recovery::mistakes;
use crate::{Diag, Entry, check, diag};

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
        S065::Value {
            sign: operator,
            what: NoteId::MissingValue,
        },
        end..end,
        "",
    )
}

#[test]
fn every_operator_with_no_value_after_it_is_one_error_that_names_it() {
    let mut wrong = Vec::new();
    for operator in OPERATORS {
        for (entry, text) in PLACES {
            let input = text.replace('§', operator);
            let end = text.find('§').expect("a place") + operator.len();
            let expected = no_value(end, operator).with_its_edit(entry, &input);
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

/// Two errors at one place, and only the first one on a line is shown: the row's own.
#[test]
fn an_operator_of_another_language_with_no_value_after_it_has_the_error_of_its_row_first() {
    for operator in ["..", "..=", "in", "not in"] {
        let input = format!("x = f(a {operator})\ny = 2\n");
        let start = "x = f(a ".len();
        let own = row(Between, operator, start, operator);
        let end = start + operator.len();
        let missing = no_value(end, operator).not_safe_over(start - 1..end, "");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, slice::from_ref(&own), "{input:?}");
        assert_eq!(mistakes(&checked), [own, missing], "{input:?}");
    }
}
