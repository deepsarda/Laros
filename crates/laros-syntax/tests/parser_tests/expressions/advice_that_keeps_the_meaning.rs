//! Advice that repeats a value and goes on with it: `(a ?? b).appendedAll(more)` for `[...a ?? b, x]`.
//! "Code it tells you to write stands there whole" (Compiler → 12. Diagnostics → How a message's text is
//! put together, rule 4), and it has to mean what was written. So where an operator or a `.` beside the
//! value would take a part of it, "from the tightest binding to the loosest" (Language specification →
//! Expressions → Precedence), the value stands in parentheses, and nowhere else.
//!
//! Each advice is read too: it has no error, and in its tree the value is still one node.

use laros_diagnostics::Code;

use crate::around::{assert_none, holds_whole};
use crate::{Diag, Entry, at, check, diag};

/// Values that a `.` goes on with as they are.
const WHOLE: [&str; 9] = [
    "a",
    "a.b",
    "a?.b",
    "f(a)",
    "a[0]",
    "(a ?? b)",
    "n.map((number x) => x)",
    "R { a: 1 }",
    "R { a: 1 }.b",
];

/// Values written out, which are whole too.
const WRITTEN_OUT: [&str; 5] = ["self", "\"a\"", "[1, 2]", "{ \"a\": 1 }", "(1)"];

/// Values of which a `.` behind them would take the last part alone, and that bind tighter than a
/// comparison.
const TIGHT: [&str; 4] = ["a + b", "a * b", "await a", "a?"];

/// Such values that an operator of another language takes whole too.
const PREFIXED: [&str; 4] = ["!a", "-a", "if (c) a else b", "match (a) { _ => b }"];

/// And those that bind as a comparison does, or more loosely.
const LOOSE: [&str; 6] = ["a ?? b", "a || b", "a && b", "a == b", "a < b", "a is B"];

/// A text with one mistake, its error, and what the advice for it writes: each code that it shows, which
/// goes on with the value.
struct Mistake {
    input: String,
    error: Diag,
    writes: Vec<String>,
}

/// What's wrong with a mistake around `value`, if anything.
fn wrong_with(mistake: &Mistake, value: &str) -> Option<String> {
    let input = &mistake.input;
    let found = check(Entry::Body, input).diags;
    if found != [mistake.error.clone()] {
        return Some(format!("{input:?}\n  {found:?}"));
    }
    for code in &mistake.writes {
        assert!(mistake.error.fix.contains(code), "{code:?} in the fix");
        let read = check(Entry::Body, &format!("x = {code}\ny = 1\n"));
        if !read.diags.is_empty() || !holds_whole(&read.root(), code) {
            return Some(format!("{code:?} doesn't read: {:?}", read.diags));
        }
        if !holds_whole(&read.root(), value) {
            return Some(format!("{value:?} is no part of its own in {code:?}"));
        }
    }
    None
}

/// Asserts the advice for the mistake that `make` puts around each value, given as it was written and as
/// something goes on with it. That's in parentheses for `several`.
#[track_caller]
fn assert_keeps(whole: &[&str], several: &[&[&str]], make: impl Fn(&str, &str) -> Mistake) {
    let mut wrong = Vec::new();
    for value in whole {
        wrong.extend(wrong_with(&make(value, value), value));
    }
    let several = several.concat();
    for value in &several {
        wrong.extend(wrong_with(&make(value, &format!("({value})")), value));
    }
    assert_none(&wrong, whole.len() + several.len());
}

#[test]
fn a_list_spread_into_a_list_is_appended_to_as_a_whole() {
    let values = [&WHOLE[..], &WRITTEN_OUT].concat();
    assert_keeps(&values, &[&TIGHT, &LOOSE], |value, whole| {
        let input = format!("x = [...{value}, 3]\ny = 1\n");
        let spread = format!("...{value}");
        let writes = vec![
            format!("{whole}.appendedAll(more)"),
            format!("{whole}.appended(item)"),
        ];
        let error = diag(
            Code::S068,
            at(&input, &spread, 0),
            &spread,
            "`...` isn't valid Laros code",
            &format!(
                "To join lists, write {}. To add one item, write {}.",
                writes[0], writes[1]
            ),
        );
        Mistake {
            input,
            error,
            writes,
        }
    });
}

#[test]
fn a_map_or_a_record_spread_into_braces_is_copied_as_a_whole() {
    let values = [&WHOLE[..], &WRITTEN_OUT].concat();
    for braces in ["{ ...§, \"k\": 1 }", "R { ...§, k: 1 }", "R { k: 1, ...§ }"] {
        assert_keeps(&values, &[&TIGHT, &LOOSE], |value, whole| {
            let input = format!("x = {}\ny = 1\n", braces.replace('§', value));
            let spread = format!("...{value}");
            let writes = vec![
                format!("{whole}.with(name: value)"),
                format!("{whole}.with(key, value)"),
            ];
            let error = diag(
                Code::S068,
                at(&input, &spread, 0),
                &spread,
                "`...` isn't valid Laros code",
                &format!(
                    "To copy {whole} with a change, use its `with`: {} for a record, {} for a map.",
                    writes[0], writes[1]
                ),
            );
            Mistake {
                input,
                error,
                writes,
            }
        });
    }
}

/// An argument is a value of its own, so nothing takes a part of it there.
#[test]
fn a_list_spread_into_arguments_is_passed_as_it_is() {
    let values = [&WHOLE[..], &TIGHT, &LOOSE].concat();
    assert_keeps(&values, &[], |value, _| {
        let input = format!("f(...{value})\ny = 1\n");
        let spread = format!("...{value}");
        let error = diag(
            Code::S068,
            at(&input, &spread, 0),
            &spread,
            "`...` isn't valid Laros code",
            &format!("Write each argument, or let the function take a list and pass {value}."),
        );
        Mistake {
            input,
            error,
            writes: vec![value.to_owned()],
        }
    });
}

/// The error of Python's `in` or `not in`, whose advice is `has`, and `includes` for a text.
fn no_in(input: String, word: &str, negated: &str, list: &str, item: &str) -> Mistake {
    let writes = vec![
        format!("{negated}{list}.has({item})"),
        format!("{negated}{list}.includes({item})"),
    ];
    let error = diag(
        Code::S149,
        at(&input, word, 0),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write {}. In a text, write {}.", writes[0], writes[1]),
    );
    Mistake {
        input,
        error,
        writes,
    }
}

#[test]
fn what_an_in_looks_through_is_asked_as_a_whole() {
    for (word, negated) in [("in", ""), ("not in", "!")] {
        for place in [
            "x = §\ny = 1\n",
            "if (§) { g() }\ny = 1\n",
            "g(§, 1)\ny = 1\n",
        ] {
            assert_keeps(&WHOLE, &[&TIGHT, &PREFIXED], |value, whole| {
                let input = place.replace('§', &format!("k {word} {value}"));
                no_in(input, word, negated, whole, "k")
            });
        }
    }
}

/// "In a text" it's `includes`, and in a list `has`. Where the text or the list is written out, only one
/// of them can be meant.
#[test]
fn what_an_in_looks_through_tells_which_of_the_two_to_ask() {
    let mut wrong = Vec::new();
    let rows = [
        ("\"abc\"", "includes"),
        ("\"a @{b} c\"", "includes"),
        ("[1, 2]", "has"),
        ("[]", "has"),
    ];
    for (word, negated) in [("in", ""), ("not in", "!")] {
        for (value, method) in rows {
            let input = format!("x = k {word} {value}\ny = 1\n");
            let writes = vec![format!("{negated}{value}.{method}(k)")];
            let error = diag(
                Code::S149,
                at(&input, word, 0),
                word,
                &format!("Laros has no `{word}`"),
                &format!("Write {}.", writes[0]),
            );
            let mistake = Mistake {
                input,
                error,
                writes,
            };
            wrong.extend(wrong_with(&mistake, value));
        }
    }
    assert_none(&wrong, 2 * rows.len());
}

/// `in` compares, so it takes one side of what binds more loosely, as `==` would there.
#[test]
fn an_in_beside_a_looser_operator_takes_its_side_alone() {
    let mut wrong = Vec::new();
    let rows = [
        "k in a ?? b",
        "k in a || b",
        "k in a && b",
        "k in a == b",
        "b ?? k in a",
        "b || k in a",
        "b && k in a",
        "b == k in a",
    ];
    for written in rows {
        let mistake = no_in(format!("x = {written}\ny = 1\n"), "in", "", "a", "k");
        wrong.extend(wrong_with(&mistake, "a"));
    }
    assert_none(&wrong, rows.len());
}

#[test]
fn what_an_in_looks_for_is_an_argument_as_it_is() {
    let looked_for = [
        "a", "a.b", "f(a)", "a + b", "a * b", "await a", "a?", "!a", "-a", "\"a\"", "[1, 2]",
    ];
    for (word, negated) in [("in", ""), ("not in", "!")] {
        assert_keeps(&looked_for, &[], |value, _| {
            let input = format!("x = {value} {word} l\ny = 1\n");
            no_in(input, word, negated, "l", value)
        });
    }
}

/// `typeof` stands before one operand, a value with a sign before it included.
#[test]
fn the_value_of_a_typeof_is_tested_as_a_whole() {
    let read = [
        "a",
        "a.b",
        "f(a)",
        "a[0]",
        "n.map((number x) => x)",
        "self",
        "\"a\"",
    ];
    let words = ["1", "5s", "null", "nothing", "notFound"];
    let whole = [&read[..], &words].concat();
    let several = ["!a", "a?", "if (c) a else b", "match (a) { _ => b }"];
    assert_keeps(&whole, &[&several], |value, whole| {
        let input = format!("x = typeof {value}\ny = 1\n");
        let writes = vec![format!("{whole} is string")];
        let error = diag(
            Code::S149,
            at(&input, "typeof", 0),
            "typeof",
            "Laros has no `typeof`",
            &format!("To test the type of a value, use `is`, like: {}", writes[0]),
        );
        Mistake {
            input,
            error,
            writes,
        }
    });
}

/// An assignment to what can't be one, in a value's place: what's meant is its operator.
fn no_value_of_an_assignment(sign: &str, value: &str, whole: &str) -> Mistake {
    let operator = sign.strip_suffix('=').expect("an assignment's sign");
    let input = format!("x = g(a() {sign} {value})\ny = 1\n");
    let writes = vec![format!("a() {operator} {whole}")];
    let (code, message) = if matches!(operator, "||" | "&&" | "??") {
        (Code::S149, format!("Laros has no `{sign}`"))
    } else {
        (
            Code::S173,
            "an assignment has no value of its own, so nothing can use it here".to_owned(),
        )
    };
    let error = diag(
        code,
        at(&input, &format!(" {sign} "), 0).start + 1..at(&input, &format!(" {sign} "), 0).end - 1,
        sign,
        &message,
        &format!("Write {}.", writes[0]),
    );
    Mistake {
        input,
        error,
        writes,
    }
}

/// "`+`, `-`" bind looser than "`*`, `/`, `%`", and those on one level are read from the left, so the
/// right side of a `-` holds no other `-` without parentheses.
#[test]
fn the_right_side_of_an_assigning_operator_keeps_its_parts_together() {
    let prefixed = [
        "await a",
        "a?",
        "!a",
        "-a",
        "if (c) a else b",
        "a.b",
        "(a - b)",
    ];
    let products = ["a * b", "a / b", "a % b"];
    let sums = ["a + b", "a - b"];
    for sign in ["+=", "-="] {
        let whole = [&prefixed[..], &products].concat();
        assert_keeps(&whole, &[&sums, &LOOSE], |value, whole| {
            no_value_of_an_assignment(sign, value, whole)
        });
    }
    for sign in ["*=", "/=", "%="] {
        assert_keeps(&prefixed, &[&products, &sums, &LOOSE], |value, whole| {
            no_value_of_an_assignment(sign, value, whole)
        });
    }
    // "Mixing `??` with `&&` or `||` needs parentheses".
    let compared = ["a == b", "a < b", "a is B"];
    let whole = [&prefixed[..], &products, &sums, &compared].concat();
    let and = [&whole[..], &["a && b"]].concat();
    for (sign, whole, several) in [
        ("||=", &and, &["a || b", "a ?? b"][..]),
        ("&&=", &whole, &["a && b", "a || b", "a ?? b"][..]),
        ("??=", &whole, &["a && b", "a || b", "a ?? b"][..]),
    ] {
        assert_keeps(whole, &[several], |value, whole| {
            no_value_of_an_assignment(sign, value, whole)
        });
    }
}

/// Python's `not` takes a whole comparison, and a `!` only what stands right behind it.
#[test]
fn a_not_before_a_comparison_has_it_in_parentheses() {
    let compared = [
        "a == b", "a != b", "a < b", "a >= b", "a is B", "a + b", "a * b",
    ];
    assert_keeps(&[], &[&compared], |value, whole| {
        let input = format!("x = not {value}\ny = 1\n");
        let writes = vec![format!("!{whole}")];
        let error = diag(
            Code::S149,
            at(&input, "not", 0),
            "not",
            "Laros has no `not`",
            &format!("Write {}.", writes[0]),
        );
        Mistake {
            input,
            error,
            writes,
        }
    });
}

/// "`x is null` … is `x == null`" and "`x is not Admin` is `!(x is Admin)`" (Expressions → is, rule 1).
/// What binds tighter than a comparison stands before it as it is.
#[test]
fn a_tested_value_stands_before_the_test_as_it_was_written() {
    let values = [&WHOLE[..], &TIGHT, &PREFIXED[..2]].concat();
    for (words, before, after) in [
        ("is null", "", " == null"),
        ("is not null", "", " != null"),
        ("is not B", "!(", " is B)"),
    ] {
        assert_keeps(&values, &[], |value, _| {
            let input = format!("x = {value} {words}\ny = 1\n");
            let writes = vec![format!("{before}{value}{after}")];
            let error = diag(
                Code::S149,
                at(&input, words, 0),
                words,
                &format!("Laros has no `{words}`"),
                &format!("Write `{}`.", writes[0]),
            );
            Mistake {
                input,
                error,
                writes,
            }
        });
    }
}

/// A `!` behind parentheses claims it of all that they hold, and so does the `orBug` in its place.
#[test]
fn the_value_before_a_bang_keeps_its_parentheses() {
    let several = [&TIGHT[..], &PREFIXED, &LOOSE].concat();
    assert_keeps(&[], &[&several], |_, whole| {
        let input = format!("x = {whole}!\ny = 1\n");
        let bang = input.find("!\n").expect("a bang");
        let writes = vec![format!("{whole}.orBug(\"…\")")];
        let error = diag(
            Code::S149,
            bang..bang + 1,
            "!",
            &format!("Laros has no `{whole}!`"),
            &format!("Give it a name and test that, or write `{}`.", writes[0]),
        );
        Mistake {
            input,
            error,
            writes,
        }
    });
}
