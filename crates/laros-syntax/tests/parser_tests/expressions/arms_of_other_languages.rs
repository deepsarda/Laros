//! An arm of a `match` as another language writes it: `case Paid: "x"` and `default: "x"` of
//! JavaScript's and Java's `switch`, `Paid -> "x"` of Kotlin's `when`, and `case Paid => "x"` of
//! Scala's `match`. "`MatchArm = Pattern "=>" ( Expression | Block | ArmStatement )`" (Language
//! specification → Patterns → Grammar), and `_` matches anything. So each is one error, at the first
//! word or sign that no arm of Laros has there, and the arms around it stay. Behind a `case` and a
//! `default` with their `:`, the arm's value is read too.

use laros_diagnostics::{messages::S020, words::Place};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag, of_word};

/// What stands before an arm's value, with `case` or `default`, and what Laros has there.
const WITH_A_WORD: [(&str, &str); 15] = [
    ("case 1 =>", "1 =>"),
    ("case Paid(by) =>", "Paid(by) =>"),
    ("case _ =>", "_ =>"),
    ("case User u =>", "User u =>"),
    ("case 1 | 2:", "1 | 2 =>"),
    ("case Status.Paid:", "Status.Paid =>"),
    ("case Paid:", "Paid =>"),
    ("case Paid(by):", "Paid(by) =>"),
    ("case \"a: b\":", "\"a: b\" =>"),
    ("case 1:", "1 =>"),
    ("case -1:", "-1 =>"),
    ("default:", "_ =>"),
    // The rest of the line is skipped.
    ("case Paid ->", "Paid =>"),
    ("case Paid(by) ->", "Paid(by) =>"),
    ("default ->", "_ =>"),
];

/// The patterns that a `:` or a `->` may stand behind.
const PATTERNS: [&str; 5] = ["1", "Paid", "Paid(by)", "\"a: b -> c\"", "_"];

/// The values an arm may have in code and in markup, some with a `:` or a `->` of their own.
const VALUES: [&str; 7] = [
    "\"x\"",
    "\"a: b -> c\"",
    "n + 1",
    "save(a: 1)",
    "<p>a: b</p>",
    "{ save() }",
    "{ <p>a</p> }",
];

/// The error at the `case` or the `default` that `head` starts with, which stands at `start`.
fn no_word(start: usize, head: &str) -> Diag {
    let word = if head.starts_with("case") {
        "case"
    } else {
        "default"
    };
    of_word(word, Place::Arm, start..start + word.len())
}

/// The error for the `=>` in whose place `sign` stands, a `:` or, behind a blank, a `->`. The pattern ends at
/// `end`.
fn no_arrow(end: usize, sign: &str) -> Diag {
    let (start, written) = if sign == "->" {
        (end + 1, "=>")
    } else {
        (end, " =>")
    };
    let message = S020::Instead {
        right: "=>",
        wrong: sign,
    };
    diag(message, start..start + sign.len(), sign).safe(written)
}

/// Texts with `§` for an arm: a value's, a statement's and markup's `match`, with the arm as the
/// first one, the last one, between two, alone and on one line with others.
pub(super) const PLACES: [(Entry, &str); 15] = [
    (
        Entry::Body,
        "x = match (s) {\n  §\n  A => 1\n  B(n) => n\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = match (s) {\n  A => 1\n  §\n  B(n) => n\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = match (s) {\n  A => 1\n  B(n) => n\n  §\n}\ny = 2\n",
    ),
    (Entry::Body, "x = match (s) { § }\ny = 2\n"),
    (Entry::Body, "x = match (s) { A => 1; §; _ => 2 }\ny = 2\n"),
    (Entry::Body, "return match (s) {\n  §\n  _ => 2\n}\n"),
    (Entry::Body, "g(1, match (s) {\n  §\n  _ => 2\n})\ny = 2\n"),
    (Entry::Body, "match (s) {\n  §\n  A => g()\n}\ny = 2\n"),
    (
        Entry::Body,
        "match (s) {\n  A => { g() }\n  §\n  _ => if (a) { g() }\n}\ny = 2\n",
    ),
    (Entry::Body, "match (s) { A => g(); § }\ny = 2\n"),
    (
        Entry::File,
        "function string f(Status s) {\n  return match (s) {\n    A => 1\n    §\n  }\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component C(Status s) {\n  match (s) {\n    §\n    _ => <b>c</b>\n  }\n}\nrecord R { string s }\n",
    ),
    (
        Entry::Content,
        "<div>@match (s) {\n  §\n  A => <b>c</b>\n}</div>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<div>\n  @match (s) {\n    A => <b>c</b>\n    §\n    B(n) => { d }\n  }\n</div>\n<i>z</i>\n",
    ),
    (Entry::MatchArms, "A => 1\n§\nB => 2\n"),
];

/// The places where nothing else stands behind the arm on its line. What does isn't told apart from an arm
/// with no `=>`.
pub(super) fn places_on_lines() -> impl Iterator<Item = (Entry, &'static str)> + Clone {
    PLACES.into_iter().filter(|(_, text)| !text.contains("§;"))
}

#[test]
fn an_arm_with_a_word_of_another_language_is_one_error_at_the_word() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (head, right) in WITH_A_WORD {
        for place in PLACES {
            if !head.ends_with("=>") && place.1.contains("§;") {
                continue;
            }
            for value in VALUES {
                all += 1;
                let written = format!("{head} {value}");
                let arm = format!("{right} {value}");
                wrong.extend(differs(place, &written, &arm, |start| no_word(start, head)));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn an_arm_with_another_sign_for_its_arrow_is_one_error_at_the_sign() {
    let mut wrong = Vec::new();
    for place in places_on_lines() {
        for pattern in PATTERNS {
            for (sign, blank) in [(":", ""), ("->", " ")] {
                for value in VALUES {
                    let written = format!("{pattern}{blank}{sign} {value}");
                    let arm = format!("{pattern} => {value}");
                    wrong.extend(differs(place, &written, &arm, |start| {
                        no_arrow(start + pattern.len(), sign)
                    }));
                }
            }
        }
    }
    let all = places_on_lines().count() * PATTERNS.len() * 2 * VALUES.len();
    assert_none(&wrong, all);
}

/// Each is an arm all the same, so the `match` has as many as were written.
#[test]
fn an_arm_with_a_word_of_another_language_is_an_arm_with_its_value() {
    let with_their_value = WITH_A_WORD
        .into_iter()
        .filter(|(head, _)| !head.ends_with("->"));
    for (entry, text) in PLACES {
        for (head, right) in with_their_value.clone() {
            let arms = |head: &str| {
                let input = text.replace('§', &format!("{head} save(a: 1)"));
                let checked = check(entry, &input);
                [SyntaxKind::MATCH_ARM, SyntaxKind::CALL_EXPR].map(|kind| checked.count(kind))
            };
            assert_eq!(arms(head), arms(right), "{head:?} in {text:?}");
        }
    }
}

/// Each arm is a mistake of its own, so all of them written alike have an error each.
#[test]
fn a_whole_match_of_another_languages_arms_has_an_error_for_each() {
    let input = concat!(
        "function string f(Status s) {\n",
        "  g(match (s) {\n",
        "    case Paid: \"a\"\n",
        "    case Sent(by): by\n",
        "    default: \"b\"\n",
        "  })\n",
        "  match (s) {\n",
        "    Paid -> g()\n",
        "    Sent(by) -> { g(by) }\n",
        "    _ -> h()\n",
        "  }\n",
        "  return match (s) {\n",
        "    Paid: \"a\"\n",
        "    Sent(by): by\n",
        "    _ => \"b\"\n",
        "  }\n",
        "}\n",
        "component C(Status s) {\n",
        "  <p>@match (s) {\n",
        "    case Paid: <b>a</b>\n",
        "    case Sent(by): <i>@{by}</i>\n",
        "    default -> c\n",
        "  }</p>\n",
        "}\n",
    );
    let word = |head: &str, nth| no_word(at(input, head, nth).start, head);
    let sign = |pattern: &str, sign: &str, value: &str| {
        let arm = format!("    {pattern}{sign} {value}");
        no_arrow(at(input, &arm, 0).start + 4 + pattern.len(), sign.trim())
    };
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            word("case Paid:", 0),
            word("case Sent(by):", 0),
            word("default:", 0),
            sign("Paid", " ->", "g()"),
            sign("Sent(by)", " ->", "{ g(by) }"),
            sign("_", " ->", "h()"),
            sign("Paid", ":", "\"a\""),
            sign("Sent(by)", ":", "by"),
            word("case Paid:", 1),
            word("case Sent(by):", 1),
            word("default ->", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 12);
}

/// `else` is a keyword, and `default` is none. So `default => 2` is a binding, which matches anything
/// as `_` does, and its value may use the name.
#[test]
fn a_binding_called_default_is_an_arm_for_anything() {
    let input = "x = match (s) {\n  1 => 2\n  default => default + 1\n}\ny = 2\n";
    let checked = assert_parse("arm_that_binds_default", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}

/// None of `case` and `default` is a keyword (Lexical structure → Keywords), so a binding may have
/// one as its name, and a map's key may be a case.
#[test]
fn the_words_and_signs_of_those_arms_are_fine_where_they_belong() {
    let input = concat!(
        "x = match (s) {\n",
        "  case => case + 1\n",
        "}\n",
        "x = match (s) {\n",
        "  A(default) => default\n",
        "  B => { \"a\": 1 }\n",
        "  default => { Paid: 1 }\n",
        "}\n",
    );
    let checked = assert_parse("arms_named_after_foreign_words", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 4);
}

/// "A line break after any other token, like `+`, `,`, `=` or `(`, continues the statement" (Lexical
/// structure → Statements and line breaks, rule 1), whatever word the next line starts with.
#[test]
fn a_value_on_the_line_below_its_sign_may_start_with_default() {
    let input = concat!(
        "function number f(number? a, number default, number b) {\n",
        "  return match (b) {\n",
        "    1 => a ??\n",
        "      default - 1\n",
        "    _ => 2\n",
        "  }\n",
        "}\n",
    );
    assert_parse("arm_that_goes_on_with_default", Entry::File, input, &[]);
}

#[test]
fn a_value_that_starts_with_default_or_case_reads_the_same_on_the_line_below() {
    let arms = [
        "x = match (n) {\n  1 => §\n  _ => 2\n}\ny = 3\n",
        "x = match (n) {\n  1 => 2\n  _ => §\n}\ny = 3\n",
    ];
    // The first one has nothing but the arm's own `=>` in front.
    let before = [
        "",
        "a ??",
        "a ||",
        "a +",
        "a ==",
        "!",
        "(number b) =>",
        "if (a) 1 else",
    ];
    for arm in arms {
        for before in before {
            for value in ["default - 1", "case - 1"] {
                let [on_its_line, below] = [" ", "\n    "].map(|between| {
                    let input = arm.replace('§', &format!("{before}{between}{value}"));
                    let checked = check(Entry::Body, &input);
                    assert_eq!(checked.diags, [], "{input:?}");
                    without_trivia(&checked.root())
                });
                assert_eq!(below, on_its_line, "{value:?} below {before:?} in {arm:?}");
            }
        }
    }
}
