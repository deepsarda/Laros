//! "Where the value after such an operator is missing too, that's still the operator's one error, for
//! every operator in the two tables: `x = a and` and `x = a ===`, with nothing after them or with
//! the next statement below" (Language specification → Lexical structure → Operators and
//! punctuation). An operator that Laros has, like `&&`, has the error of its missing value there.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S014, S032, S055, S056, S057, S058, S085, S149, S156},
};

use super::operators_of_other_languages_in_every_place::{PLACES, operators};
use super::types_missing_after_is::OTHER_STATEMENTS;
use crate::around::{assert_none, differs};
use crate::statements::values_missing_at_a_lines_end::{
    DECLARATIONS_OF_A_FILE, STATEMENTS_OF_A_BODY,
};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Each operator between two values, and its error after `a` when nothing follows it. "The Laros
/// form shows where the value goes": "a side that's missing is `…`".
pub(super) fn operators_alone() -> Vec<(&'static str, Diag)> {
    let either =
        |number: &str, boolean: &str| NoteId::WriteTheCallOrTheTest.with([number, boolean]);
    let alone = |op: &'static str, error: Diag| {
        let instead = |instead: &str, what| {
            Message::from(S057 {
                sign: op,
                what,
                instead,
            })
        };
        let message = match op {
            "in" => S149 {
                word: op,
                fix: NoteId::TestWhatHasIt.with(["…", "a"]),
            }
            .into(),
            "not in" => S149 {
                word: op,
                fix: NoteId::TestThatNoneHas.with(["…", "a"]),
            }
            .into(),
            "===" => S014 {
                sign: op,
                ours: "==",
                fix: "a == …",
            }
            .into(),
            "!==" => S014 {
                sign: op,
                ours: "!=",
                fix: "a != …",
            }
            .into(),
            "**" => S056 {
                instead: "math.pow(a, …)",
            }
            .into(),
            "&" => S058 {
                sign: op,
                what: NoteId::And,
                fix: either("math.bitAnd(a, …)", "a && …"),
            }
            .into(),
            "|" => S058 {
                sign: op,
                what: NoteId::Or,
                fix: either("math.bitOr(a, …)", "a || …"),
            }
            .into(),
            "^" => instead("math.bitXor(a, …)", NoteId::BitwiseXor),
            "<<" => instead("math.shiftLeft(a, …)", NoteId::Shift),
            ">>" => instead("math.shiftRight(a, …)", NoteId::Shift),
            ">>>" => instead("math.shiftRightUnsigned(a, …)", NoteId::Shift),
            "as" => S149 {
                word: op,
                fix: NoteId::NoCast.with(["as"]),
            }
            .into(),
            _ => return error,
        };
        // Its edit stays: it writes Laros's sign, whatever stands around it.
        Diag {
            safe: error.safe,
            ..diag(message, error.at, op)
        }
    };
    let operators = operators().into_iter();
    operators
        .map(|(op, _, error)| (op, alone(op, error)))
        .collect()
}

/// Asserts that `a op`, with nothing after the operator, is the operator's one error in each of
/// `places`, and that what stands around it reads as it does around `a`.
#[track_caller]
fn assert_one_error_each<'a>(places: impl IntoIterator<Item = (Entry, &'a str)>) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in places {
        for (op, error) in operators_alone() {
            // A `|` between an arm and the next is a pattern's.
            if op == "|" && text.contains("§\n  _ =>") {
                continue;
            }
            all += 1;
            wrong.extend(differs((entry, text), &format!("a {op}"), "a", |start| {
                Diag {
                    at: start + 2..start + 2 + op.len(),
                    ..error.clone()
                }
            }));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn an_operator_of_another_language_with_nothing_after_it_is_one_error_in_every_place() {
    assert_one_error_each(PLACES);
}

/// `else` starts no value, so what stands before it is the operator, a word too.
#[test]
fn an_operator_of_another_language_before_an_else_is_one_error() {
    assert_one_error_each([
        (Entry::Body, "x = if (c) §\nelse d\nz = 1\n"),
        (Entry::Body, "x = if (c) b else if (d) § else e\nz = 1\n"),
        (Entry::Body, "x = if (c) { § } else { d }\nz = 1\n"),
        (Entry::Content, "<p>@{if (c) § else d}</p>\n<i>z</i>\n"),
    ]);
}

#[test]
fn an_operator_of_another_language_at_the_end_of_a_file_or_a_block_is_one_error() {
    assert_one_error_each([
        (Entry::Body, "x = §"),
        (Entry::Body, "x = §\n"),
        (Entry::Body, "x = §\n\n\n"),
        (Entry::Body, "x = § <!-- b -->\nz = 1\n"),
        (Entry::Body, "x = §;\nz = 1\n"),
        (Entry::Body, "x = §; z = 1\n"),
        (Entry::Body, "if (b) { x = § }\nz = 1\n"),
        (Entry::Body, "if (b) {\n  x = §\n}\nz = 1\n"),
        (Entry::Body, "§"),
        (Entry::Body, "§\n"),
        (Entry::File, "number x = §"),
        (Entry::File, "number x = §\n"),
        (
            Entry::File,
            "function void f() {\n  x = §\n}\nrecord Below { string s }\n",
        ),
    ]);
}

#[test]
fn an_operator_of_another_language_above_any_statement_or_declaration_is_one_error() {
    let below = |first: &str, all: &[&str]| -> Vec<String> {
        all.iter().map(|text| format!("{first}\n{text}")).collect()
    };
    let in_a_body = below("x = §", &STATEMENTS_OF_A_BODY);
    let in_a_file = below("number x = §", &DECLARATIONS_OF_A_FILE);
    assert_one_error_each(
        in_a_body
            .iter()
            .map(|text| (Entry::Body, text.as_str()))
            .chain(in_a_file.iter().map(|text| (Entry::File, text.as_str()))),
    );
}

/// A call, a member and an item are no types, so `as` and `instanceof` don't go on below their line.
#[test]
fn a_type_operator_of_another_language_above_any_other_statement_is_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (op, error) in operators_alone() {
        if !["as", "instanceof"].contains(&op) {
            continue;
        }
        for below in OTHER_STATEMENTS {
            all += 1;
            let place = format!("x = §\n{below}");
            let written = format!("a {op}");
            wrong.extend(differs((Entry::Body, &place), &written, "a", |start| {
                Diag {
                    at: start + 2..start + 2 + op.len(),
                    ..error.clone()
                }
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Two operators with a value missing between them are the first one's error, and it's no name with
/// a statement of its own. What's left of the value may be skipped with it, as "one error node", and
/// what's around the value stays.
#[test]
fn an_operator_of_another_language_before_another_operator_is_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for (op, error) in operators_alone() {
            for rest in ["|| b", "&& b", "== b", "+ b", "* b"] {
                all += 1;
                let (written, right) = (format!("a {op} {rest}"), format!("a {rest}"));
                wrong.extend(differs((entry, text), &written, &right, |start| Diag {
                    at: start + 2..start + 2 + op.len(),
                    ..error.clone()
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// A record's field is a name, so before its `:` a `?` is part of the operator `?:`.
#[test]
fn a_question_mark_and_a_colon_after_a_name_in_a_record_is_the_operators_one_error() {
    let input = "x = { c: 1, a ?:, d: 2 }\nz = 1\n";
    let expected = diag(
        S149 {
            word: "?:",
            fix: NoteId::WriteInstead.with(["??"]),
        },
        at(input, "?:", 0),
        "?:",
    )
    .safe("??");
    assert_eq!(check(Entry::Body, input).diags, [expected]);
}

/// `~`, `++` and `--` stand before their value.
#[test]
fn a_prefix_operator_laros_has_none_of_with_no_value_is_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (op, message) in [
        (
            "~",
            Message::from(S057 {
                sign: "~",
                what: NoteId::BitwiseNot,
                instead: "math.bitNot(…)",
            }),
        ),
        (
            "++",
            Message::from(S055 {
                sign: "++",
                what: NoteId::Increment,
                fix: NoteId::WriteTheCode.with(["… += 1"]),
            }),
        ),
        (
            "--",
            Message::from(S055 {
                sign: "--",
                what: NoteId::Decrement,
                fix: NoteId::WriteTheCode.with(["… -= 1"]),
            }),
        ),
    ] {
        for (entry, text) in PLACES {
            // On a line of its own it follows the line above, or stands before the one below.
            if text.contains("c()\n§") {
                continue;
            }
            all += 1;
            wrong.extend(differs((entry, text), op, "a", |start| {
                diag(message.clone(), start..start + op.len(), op)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// What stands where the value goes and can't start one is no second error, whatever it has on its
/// right, or on the line below.
#[test]
fn what_follows_an_operator_of_another_language_and_starts_no_value_is_no_error_of_its_own() {
    for (input, op) in [
        ("x = a === * b\ny = 1\n", "==="),
        ("x = (a === ]\ny = 1\n", "==="),
        ("x = a in\n.b()\ny = 1\n", "in"),
    ] {
        let (_, error) = operators_alone()
            .into_iter()
            .find(|(own, _)| *own == op)
            .expect("the operator is in the table");
        let expected = Diag {
            at: at(input, op, 0),
            ..error
        };
        assert_eq!(check(Entry::Body, input).diags, [expected], "{input:?}");
    }
}

/// "A word at the end of its line is the operator", unless a type or `let` stands before it: then
/// it's the name of a declaration, which has no value.
#[test]
fn an_operators_word_after_a_type_at_the_end_of_its_line_is_a_name() {
    for word in ["in", "and", "or", "as", "instanceof"] {
        for (line, before, message) in [
            (
                format!("Todo {word}"),
                "Todo ",
                Message::from(S085 { name: word }),
            ),
            (
                format!("number {word}"),
                "number ",
                Message::from(S032 {
                    declaration: word,
                    start: format!("number {word}"),
                    value: "0",
                }),
            ),
            (
                format!("let {word}"),
                "",
                Message::from(S156 {
                    word: "let",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AType),
                        Arg::from(format!("mut string {word} = \"\"")),
                    ]),
                }),
            ),
        ] {
            let text = if before.is_empty() { "let" } else { word };
            for after in ["\n", "\ny = 1\n", ";\ny = 1\n"] {
                let input = format!("{line}{after}");
                let at = before.len()..before.len() + text.len();
                let expected = diag(message.clone(), at, text);
                assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
            }
        }
    }
}

#[test]
fn the_trees_of_operators_of_other_languages_with_nothing_after_them() {
    let input = concat!(
        "x = a in\n",
        "y = a and\n",
        "return y\n",
        "if (a.b not in) { g() }\n",
        "x = [a ===,\n  b <>]\n",
        "x = a ?:\n",
        "Todo t = b as\n",
        "x = c or || d\n",
    );
    assert_parse(
        "operators_of_other_languages_with_nothing_after_them",
        Entry::Body,
        input,
        &[
            diag(
                S149 {
                    word: "in",
                    fix: NoteId::TestWhatHasIt.with(["…", "a"]),
                },
                at(input, "in", 0),
                "in",
            ),
            diag(
                S149 {
                    word: "and",
                    fix: NoteId::WriteInstead.with(["&&"]),
                },
                at(input, "and", 0),
                "and",
            )
            .safe("&&"),
            diag(
                S149 {
                    word: "not in",
                    fix: NoteId::TestThatNoneHas.with(["…", "a.b"]),
                },
                at(input, "not in", 0),
                "not in",
            ),
            diag(
                S014 {
                    sign: "===",
                    ours: "==",
                    fix: "a == …",
                },
                at(input, "===", 0),
                "===",
            )
            .safe("=="),
            diag(
                S149 {
                    word: "<>",
                    fix: NoteId::WriteInstead.with(["!="]),
                },
                at(input, "<>", 0),
                "<>",
            )
            .safe("!="),
            diag(
                S149 {
                    word: "?:",
                    fix: NoteId::WriteInstead.with(["??"]),
                },
                at(input, "?:", 0),
                "?:",
            )
            .safe("??"),
            diag(
                S149 {
                    word: "as",
                    fix: NoteId::NoCast.with(["as"]),
                },
                at(input, "as", 0),
                "as",
            ),
            diag(
                S149 {
                    word: "or",
                    fix: NoteId::WriteInstead.with(["||"]),
                },
                at(input, "or", 0),
                "or",
            )
            .safe("||"),
        ],
    );
}
