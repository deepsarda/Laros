//! An assignment in an argument's braces whose value has a mistake of its own, as in `g({ x = i++ })`.
//! `laros fix` writes the `:` of a field or an entry only "where nothing else can be meant" (Language
//! specification → Expressions, rule 2). In an argument's braces an assignment can be meant, whatever its
//! value is: with a `:` it would be gone without a word. The value's mistake is an error of its own, and
//! with it the lambda can't be written out.

use laros_diagnostics::Code;

use super::statements_in_an_arguments_braces::PLACES;
use crate::around::assert_none;
use crate::{Diag, Entry, check, diag};

/// Values with one mistake each.
const VALUES: [&str; 9] = [
    "i++", "a.b--", "c ** 2", "y!", "a->b", "(a) => a", "1 +", "f(1", "[1, 2",
];

/// The error at the `=` in `{ x = … }`, which starts at `start`. It has no automatic fix.
fn no_value(start: usize, fix: &str) -> Diag {
    let equals = start + "{ x ".len();
    diag(
        Code::S173,
        equals..equals + 1,
        "=",
        "an assignment has no value of its own, so nothing can use it here",
        fix,
    )
}

/// The one error of `value`, which stands in `text`, `moved` bytes further on.
#[track_caller]
fn mistake_in(entry: Entry, text: &str, value: &str, moved: usize) -> Diag {
    let [mistake] = &check(entry, text).diags[..] else {
        panic!("{value} is one mistake: {text:?}");
    };
    Diag {
        at: mistake.at.start + moved..mistake.at.end + moved,
        ..mistake.clone()
    }
}

/// A call may take a function or a record, so there "the advice names both". A tag's event takes a
/// function.
#[test]
fn an_assignment_of_a_mistaken_value_in_an_arguments_braces_is_never_made_an_entry() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place");
        for value in VALUES {
            // `x = ` is one longer than `x: `.
            let as_a_field = text.replace('§', &format!("{{ x: {value} }}"));
            let mistake = mistake_in(entry, &as_a_field, value, 1);
            let fix = if text.contains("on:") {
                "Write () => { … }."
            } else {
                "Write () => { x = … } to give `x` a value, or x: … for a field."
            };
            let input = text.replace('§', &format!("{{ x = {value} }}"));
            let checked = check(entry, &input);
            if checked.diags != [no_value(start, fix), mistake] {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

/// No record has a statement in it, so beside one the assignment is a lambda's everywhere.
#[test]
fn an_assignment_of_a_mistaken_value_beside_another_statement_is_told_to_write_a_lambda() {
    let mut wrong = Vec::new();
    let values = ["i++", "a.b--", "c ** 2", "y!", "a->b", "(a) => a"];
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place");
        for value in values {
            // What's in the braces is right in a lambda, but for the value's own mistake.
            let braces = format!("{{ x = {value}; save() }}");
            let input = text.replace('§', &braces);
            let as_a_lambda = text.replace('§', &format!("() => {braces}"));
            let written = check(entry, &as_a_lambda).diags;
            let [mistake] = &written[..] else {
                panic!("{value} is one mistake: {as_a_lambda:?}");
            };
            let arrow = "() => ".len();
            let mistake = Diag {
                at: mistake.at.start - arrow..mistake.at.end - arrow,
                ..mistake.clone()
            };
            let checked = check(entry, &input);
            if checked.diags != [no_value(start, "Write () => { … }."), mistake] {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}
