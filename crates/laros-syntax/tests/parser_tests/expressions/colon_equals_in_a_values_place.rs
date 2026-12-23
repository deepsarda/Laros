//! `:=` is how Go and Python give a variable a value, and in a value's place it's the mistake a `=`
//! is there: "A `=` after a value, where no assignment can stand, is one error, and its advice is
//! what's written there in Laros" (Language specification → Expressions, rule 2). In a condition it
//! declares the variable it tests, like `if (let user = find())`.

use super::equals_signs_after_a_value::Meant::{Argument, Comparison, Field, MapEntry, Value};
use super::equals_signs_after_a_value::{Meant, PLACES, no_assignment, repaired, sides};
use crate::around::{assert_none, differs};
use crate::statements::declarations_in_a_condition::no_declaration;
use crate::{Diag, Entry, assert_parse, at};

/// The error at the `:=` of `left := right`, which starts at `start`: a `=`'s, over both characters,
/// and the advice writes `=`, which Laros has.
fn no_colon_equals(meant: Meant, start: usize, left: &str, right: &str) -> Diag {
    let equals = no_assignment(meant, start, left, "=", right);
    Diag {
        at: equals.at.start..equals.at.end + 1,
        text: ":=".to_owned(),
        ..equals
    }
}

#[test]
fn a_colon_equals_after_a_value_is_the_one_error_of_an_equals_sign_there() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant == Comparison {
            continue;
        }
        for &(left, right) in sides(meant) {
            for after in [" ", "\n    "] {
                // The code in a string's `${ }`, or in a quoted value's `@{ }`, stands on one line.
                if after != " " && (text.contains("${") || text.contains("\"a @{")) {
                    continue;
                }
                all += 1;
                wrong.extend(differs(
                    (entry, text),
                    &format!("{left} :={after}{right}"),
                    &repaired(meant, left, right),
                    |start| no_colon_equals(meant, start, left, right),
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// Only a variable can be declared: `a.b` and `a[0]` are given a value. Either's value goes on to the
/// end of the condition, a `&&` after it included, so no place here has an operator after it.
#[test]
fn a_colon_equals_in_a_condition_declares_a_variable_or_gives_a_member_a_value() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant != Comparison || text.contains("§ &&") || text.contains("§ ||") {
            continue;
        }
        for (left, right) in [
            ("a", "f(1)"),
            ("a", "b.c && d"),
            ("a.b", "\"c\""),
            ("a[0]", "1"),
        ] {
            let declares = left == "a";
            // What stands before a `&&` isn't given a value with the member after it.
            if !declares && text.contains("&& §") {
                continue;
            }
            all += 1;
            let written = format!("{left} := {right}");
            wrong.extend(differs((entry, text), &written, left, |start| {
                if declares {
                    no_declaration(start, &written, left)
                } else {
                    no_colon_equals(Value, start, left, right)
                }
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_colon_equals_in_a_values_place() {
    let input = concat!(
        "g(b := 1)\n",
        "x = Todo { c := 1 }\n",
        "x = { \"d\" := 1 }\n",
        "x = (h := 1)\n",
        "x = [i := 1]\n",
        "x = j := 1\n",
        "while ((k := f()) != null) { g() }\n",
        "if (l := f()) { g(l) }\n",
        "return m := 1\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "colon_equals_in_a_values_place",
        Entry::Body,
        input,
        &[
            no_colon_equals(Argument, start("b :="), "b", "1"),
            no_colon_equals(Field, start("c :="), "c", "1"),
            no_colon_equals(MapEntry, start("\"d\" :="), "\"d\"", "1"),
            no_colon_equals(Value, start("h :="), "h", "1"),
            no_colon_equals(Value, start("i :="), "i", "1"),
            no_colon_equals(Value, start("j :="), "j", "1"),
            no_colon_equals(Value, start("k :="), "k", "f()"),
            no_declaration(start("l :="), "l := f()", "l"),
            no_colon_equals(Value, start("m :="), "m", "1"),
        ],
    );
}
