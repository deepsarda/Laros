//! Advice that repeats code with an operator of another language in it. "Each of them is one compile
//! error, whose fix is the table's right column", so an advice never tells anyone to write such an
//! operator again: it shows the Laros form (Language specification → Lexical structure → Operators and
//! punctuation). "What the advice writes has to compile" (Declarations → The order of parts), so with
//! each mended as its own error says, the text has no error.

use std::ops::Range;

use laros_diagnostics::{
    Code, Message, NoSource, NoteId,
    messages::{S018, S020, S086, S149, S173},
};

use super::first_of_each_line;
use crate::around::assert_none;
use crate::{Diag, Entry, at, check, diag};

/// Values with an operator that Laros writes otherwise, and each as Laros writes it.
const VALUES: [(&str, &str); 21] = [
    ("a and b", "a && b"),
    ("a or b", "a || b"),
    ("not a", "!a"),
    ("not not a", "!!a"),
    ("a and not b or c", "a && !b || c"),
    ("a in l", "l.has(a)"),
    ("a not in l", "!l.has(a)"),
    ("not a in l", "!l.has(a)"),
    ("a in l and b", "l.has(a) && b"),
    ("a in \"bc\"", "\"bc\".includes(a)"),
    ("a instanceof B", "a is B"),
    ("not a instanceof B", "!(a is B)"),
    ("a is null", "a == null"),
    ("a is not null", "a != null"),
    ("a is not B", "!(a is B)"),
    ("a is B or C", "a is B || a is C"),
    ("not a == b", "!(a == b)"),
    ("a <> b", "a != b"),
    ("a ?: b", "a ?? b"),
    ("a === b", "a == b"),
    ("a !== b", "a != b"),
];

/// A mistake whose advice repeats a value beside it, which stands in brackets at each `§`, so it needs
/// no parentheses of its own.
struct Mistake {
    /// The text, with `«»` around the place of its error.
    text: &'static str,
    /// What the error says, where a `§` is the value: as it's written in the first line, and in Laros in
    /// the advice.
    message: Message,
    safe: Option<&'static str>,
    /// The text once that's followed.
    followed: &'static str,
}

fn mistake(text: &'static str, message: impl Into<Message>, followed: &'static str) -> Mistake {
    Mistake {
        text,
        message: message.into(),
        safe: None,
        followed,
    }
}

fn mistakes() -> [Mistake; 14] {
    [
        mistake(
            "x = «new» Foo(§)",
            S149 {
                word: "new",
                fix: NoteId::CallTheClassName.with(["", "Foo(§)"]),
            },
            "x = Foo(§)",
        ),
        mistake(
            "x = «new» Foo(§).d",
            S149 {
                word: "new",
                fix: NoteId::CallTheClassName.with(["", "Foo(§).d"]),
            },
            "x = Foo(§).d",
        ),
        Mistake {
            safe: Some("."),
            ..mistake(
                "x = f(§)«->»d",
                S149 {
                    word: "->",
                    fix: NoteId::WriteInstead.with(["f(§).d"]),
                },
                "x = f(§).d",
            )
        },
        mistake(
            "x = d[§] «=» 1",
            S173::InsideAValue {
                fix: NoteId::AssignAbove.with(["d[§]", "=", "1"]),
            },
            "d[§] = 1\nx = d[§]",
        ),
        mistake(
            "x = y «=» f(§)",
            S173::InsideAValue {
                fix: NoteId::AssignAbove.with(["y", "=", "f(§)"]),
            },
            "y = f(§)\nx = y",
        ),
        mistake(
            "x = g(d() «+=» f(§))",
            S173::InsideAValue {
                fix: NoteId::WriteTheCode.with(["d() + f(§)"]),
            },
            "x = g(d() + f(§))",
        ),
        mistake(
            "x = { d «=» § }",
            S173::Field {
                fix: NoteId::WriteAColon.with(["d", "§"]),
            },
            "x = { d: § }",
        ),
        mistake(
            "x = g(d «=» §)",
            S173::Argument {
                fix: NoteId::WriteAColon.with(["d", "§"]),
            },
            "x = g(d: §)",
        ),
        mistake(
            "if (f(§) «=» d) { g() }",
            S173::Test {
                fix: NoteId::WriteAComparison.with(["f(§)", "d"]),
            },
            "if (f(§) == d) { g() }",
        ),
        mistake(
            "x = f(§) «is not D»",
            S149 {
                word: "is not D",
                fix: NoteId::NegateTheTest.with(["f(§)", "D"]),
            },
            "x = !(f(§) is D)",
        ),
        mistake(
            "x = f(§) «is not null»",
            S149 {
                word: "is not null",
                fix: NoteId::CompareInstead.with(["f(§)", "!=", "null"]),
            },
            "x = f(§) != null",
        ),
        mistake(
            "x = f(§) «in» d",
            S149 {
                word: "in",
                fix: NoteId::TestWhatHasIt.with(["d", "f(§)"]),
            },
            "x = d.has(f(§)) && d.includes(f(§))",
        ),
        mistake(
            "x = «not» f(§) == d",
            S149 {
                word: "not",
                fix: NoteId::NotInParens.with(["f(§) == d"]),
            },
            "x = !(f(§) == d)",
        ),
        mistake(
            "x = «typeof» f(§)",
            S149 {
                word: "typeof",
                fix: NoteId::TestTheTypeWithIs.with(["f(§)"]),
            },
            "x = f(§) is string",
        ),
    ]
}

/// All the errors of `value` alone, those that share a line too, for which `start` is where it stands.
fn errors_of_the_value(value: &str, start: usize) -> Vec<Diag> {
    const BEFORE: &str = "x = (";
    let alone = check(Entry::Body, &format!("{BEFORE}{value})\ny = 1\n")).found;
    assert!(!alone.is_empty(), "{value:?} has no error");
    let moved =
        |range: Range<usize>| range.start - BEFORE.len() + start..range.end - BEFORE.len() + start;
    alone
        .into_iter()
        .map(|error| Diag {
            at: moved(error.at),
            over: error.over.map(moved),
            ..error
        })
        .collect()
}

/// The errors in the order of the text, an outer one before those inside it.
fn in_order(mut errors: Vec<Diag>) -> Vec<Diag> {
    errors.sort_by_key(|error| {
        (
            error.at.start,
            usize::MAX - error.at.end,
            error.code.as_str(),
        )
    });
    errors
}

#[test]
fn a_value_that_an_advice_repeats_has_the_operators_of_laros() {
    let mut wrong = Vec::new();
    let mistakes = mistakes();
    for mistake in &mistakes {
        for (written, meant) in VALUES {
            let text = format!("{}\ny = 1\n", mistake.text.replace('§', written));
            let start = text.find('«').expect("where the error is");
            let end = text.find('»').expect("where it ends") - '«'.len_utf8();
            let input = text.replace(['«', '»'], "");
            let error = Diag {
                code: mistake.message.code(),
                at: start..end,
                text: input[start..end].to_owned(),
                message: mistake.message.text(&NoSource).replace('§', written),
                fix: mistake.message.help(&NoSource).replace('§', meant),
                safe: mistake.safe.map(str::to_owned),
                not_safe: None,
                over: None,
            };
            let value = input.find(written).expect("the value");
            let mut expected = errors_of_the_value(written, value);
            expected.push(error);
            let checked = check(Entry::Body, &input);
            let (shown, found) = (checked.diags, in_order(checked.found));
            let expected = in_order(expected);
            if found != expected || shown != first_of_each_line(&input, expected) {
                wrong.push(format!("{input:?}\n  {found:?}\n  shown {shown:?}"));
            }
            let followed = format!("{}\ny = 1\n", mistake.followed.replace('§', meant));
            let left = check(Entry::Body, &followed).diags;
            if !left.is_empty() {
                wrong.push(format!("followed, {followed:?}\n  {left:?}"));
            }
        }
    }
    assert_none(&wrong, 2 * mistakes.len() * VALUES.len());
}

/// Values whose Laros form binds as they do, so nothing needs other parentheses once they're mended.
const BOUND_ALIKE: [(&str, &str); 9] = [
    ("a and b", "a && b"),
    ("a or b", "a || b"),
    ("not a", "!a"),
    ("a and not b or c", "a && !b || c"),
    ("a instanceof B", "a is B"),
    ("a <> b", "a != b"),
    ("a ?: b", "a ?? b"),
    ("a === b", "a == b"),
    ("a !== b", "a != b"),
];

/// The operators of other languages in [`BOUND_ALIKE`] that one word of Laros's stands for.
const OPERATORS: [(&str, &str); 6] = [
    ("and", "&&"),
    ("or", "||"),
    ("not", "!"),
    ("instanceof", "is"),
    ("<>", "!="),
    ("?:", "??"),
];

/// `not` takes a whole comparison, and what stands after it here is one more part of that.
const NO_NOT: &[&str] = &["not a"];

/// With no `(` in front, the error is at the sign, and one with a `:` in it ends the header.
const NO_SIGNS: &[&str] = &["not a", "a ?: b"];

/// Texts with a mistake whose advice may repeat a part of the `§` in it, and the values that would be
/// another mistake there: a `B = d` declares something, and a `?:` between a `?` and a `:` has one more
/// `:`.
const AROUND: [(&str, &[&str]); 22] = [
    ("x = [...§, 3]", NO_NOT),
    ("x = { ...§ }", NO_NOT),
    ("x = R { ...§, k: 1 }", NO_NOT),
    ("x = d() += §", &[]),
    ("x = g(d() ??= §)", &[]),
    ("x = g(d ||= §)", &[]),
    ("x = § ?? d", &[]),
    ("x = d ?? §", &[]),
    ("x = § ?? d && e", &[]),
    ("if (§ = d) { g() }", &["not a", "a instanceof B"]),
    ("if (d = §) { g() }", &[]),
    ("if (let d = §) { g() }", &[]),
    ("x = y = §", &[]),
    ("x = § in d", NO_NOT),
    ("x = d in (§)", &[]),
    ("x = not §", &[]),
    ("x = § is not null", NO_NOT),
    ("x = d ? § : e", &["a ?: b"]),
    ("x = § ? d : e", &[]),
    ("if § { g() }", NO_SIGNS),
    ("while § { g() }", NO_SIGNS),
    ("for (let i = 0; i < n && §; i++) { g() }", &[]),
];

/// The advice around a value is the same whether that has the operator of another language or of Laros,
/// and so are the errors, but for the operator's own. That may be the first of its line, so all that's
/// found is compared, not only what a line shows.
#[test]
fn advice_around_an_operator_of_another_language_is_the_advice_around_the_one_of_laros() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (text, left_out) in AROUND {
        for (written, meant) in BOUND_ALIKE {
            if left_out.contains(&written) {
                continue;
            }
            all += 1;
            let errors = |value: &str| {
                let input = format!("{}\ny = 1\n", text.replace('§', value));
                check(Entry::Body, &input).found
            };
            // The condition's own error stands for the `let` in it, whose type is only told where the
            // value shows it.
            let is_its_own = |error: &Diag| {
                error.code == Code::S014
                    || error.code == Code::S156
                    || OPERATORS.iter().any(|&(theirs, laros)| {
                        let says = S149 {
                            word: theirs,
                            fix: NoteId::WriteInstead.with([laros]),
                        };
                        let own = diag(says, error.at.clone(), theirs);
                        error.text == own.text
                            && error.message == own.message
                            && error.fix == own.fix
                    })
            };
            let said = |errors: Vec<Diag>| -> Vec<(Code, String, String)> {
                let others = errors.into_iter().filter(|error| !is_its_own(error));
                others
                    .map(|error| {
                        let message = error.message.replace(written, meant);
                        (error.code, message, error.fix)
                    })
                    .collect()
            };
            let (found, expected) = (said(errors(written)), said(errors(meant)));
            if found != expected {
                wrong.push(format!(
                    "{written:?} in {text:?}\n  {found:?}\n  {expected:?}"
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// A list made with a `Set`, and an arm with a condition, repeat a value too.
#[test]
fn a_value_in_a_set_or_in_an_arms_condition_is_repeated_with_the_operators_of_laros() {
    for (written, meant) in BOUND_ALIKE {
        if ["<>", "?:"].iter().any(|sign| written.contains(sign)) {
            continue;
        }
        let set = format!("[...new Set(f({written}))]");
        let input = format!("x = {set}\ny = 1\n");
        let error = diag(
            S149 {
                word: &set,
                fix: NoteId::WriteInstead.with([format!("f({meant}).distinct()")]),
            },
            at(&input, &set, 0),
            &set,
        );
        let mut expected = errors_of_the_value(written, "x = [...new Set(f(".len());
        expected.push(error);
        let checked = check(Entry::Body, &input);
        let expected = in_order(expected);
        assert_eq!(in_order(checked.found), expected, "{input:?}");
        let shown = first_of_each_line(&input, expected);
        assert_eq!(checked.diags, shown, "{input:?}");
        let followed = format!("x = f({meant}).distinct()\ny = 1\n");
        assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");

        let input = format!("x = match (a) {{ B t if f({written}) => 1; _ => 2 }}\ny = 1\n");
        let error = diag(
            S020 {
                expected: NoteId::Quoted.with(["=>"]),
                found: NoteId::Quoted.with(["if"]),
                fix: NoteId::WriteTheIfAfterTheArrow.with([format!("B t => if (f({meant})) …")]),
            },
            at(&input, "if", 0),
            "if",
        );
        assert_eq!(check(Entry::Body, &input).diags, [error], "{input:?}");
        let followed =
            format!("x = match (a) {{ B t => if (f({meant})) 1 else 2; _ => 2 }}\ny = 1\n");
        assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");
    }
}

/// `??` beside a word that means `&&` or `||` needs the parentheses that it needs beside those
/// (Expressions → Precedence, rule 1). Both forms in the advice are whole. They're told once the word is
/// mended, which is the one error of its line.
#[test]
fn parentheses_beside_a_nullish_operator_are_advised_around_the_operators_of_laros() {
    for (word, operator) in [("and", "&&"), ("or", "||")] {
        for (is_before, written, first, second) in [
            (true, "a § b ?? c", "(a § b) ?? c", "a § (b ?? c)"),
            (false, "a ?? b § c", "a ?? (b § c)", "(a ?? b) § c"),
        ] {
            let of_laros = |code: &str| code.replace('§', operator);
            let input = format!("x = {}\ny = 1\n", written.replace('§', word));
            let mended = format!("x = {}\ny = 1\n", of_laros(written));
            let (sign, code) = (operator, of_laros(written));
            let (left, right) = (of_laros(first), of_laros(second));
            let message = if is_before {
                Message::from(S086 {
                    sign,
                    code,
                    left,
                    right,
                })
            } else {
                Message::from(S018 {
                    sign,
                    code,
                    left,
                    right,
                })
            };
            let mixed = diag(message, at(&mended, operator, 0), operator);
            let own = diag(
                S149 {
                    word,
                    fix: NoteId::WriteInstead.with([operator]),
                },
                at(&input, word, 0),
                word,
            )
            .safe(operator);
            assert_eq!(check(Entry::Body, &input).diags, [own], "{input:?}");
            assert_eq!(check(Entry::Body, &mended).diags, [mixed], "{mended:?}");
            for advised in [first, second] {
                let followed = format!("x = {}\ny = 1\n", of_laros(advised));
                assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");
            }
        }
    }
}
