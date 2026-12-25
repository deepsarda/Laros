//! An arm of a `match` as another language writes it: `case Paid: "x"` and `default: "x"` of
//! JavaScript's and Java's `switch`, `Paid -> "x"` and `else -> "x"` of Kotlin's `when`, and
//! `case Paid => "x"` of Scala's `match`. "`MatchArm = Pattern "=>" ( Expression | Block |
//! ArmStatement )`" (Language specification → Patterns → Grammar), and `_` matches anything. So each
//! is one error, which writes the arm in Laros: `Paid => "x"`, or `_ => "x"`. It says nothing of the
//! arm's value, which is read as it is there, and the arms around it stay.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The first token that no arm of Laros has where it stands.
#[derive(Clone, Copy, Debug)]
enum Wrong {
    /// `case` or `default`, a word of another language's `switch`.
    Word(&'static str),
    /// `else`, which is a word of Laros, and no pattern.
    Else,
    /// What's written for the `=>` after the pattern, which is this long with its blank.
    Arrow(&'static str, usize),
}

use Wrong::{Arrow, Else, Word};

/// What stands before an arm's value, and what Laros has there.
const HEADS: [(&str, &str, Wrong); 26] = [
    ("case 1 =>", "1 =>", Word("case")),
    ("case Paid(by) =>", "Paid(by) =>", Word("case")),
    ("case _ =>", "_ =>", Word("case")),
    ("case User u =>", "User u =>", Word("case")),
    ("case Paid ->", "Paid =>", Word("case")),
    ("case 1 | 2:", "1 | 2 =>", Word("case")),
    ("case Status.Paid:", "Status.Paid =>", Word("case")),
    ("1 ->", "1 =>", Arrow("->", 2)),
    ("case Paid:", "Paid =>", Word("case")),
    ("case Paid(by):", "Paid(by) =>", Word("case")),
    ("case \"a: b\":", "\"a: b\" =>", Word("case")),
    ("case 1:", "1 =>", Word("case")),
    ("Paid:", "Paid =>", Arrow(":", 4)),
    ("Paid(by):", "Paid(by) =>", Arrow(":", 8)),
    ("\"a: b\":", "\"a: b\" =>", Arrow(":", 6)),
    ("1:", "1 =>", Arrow(":", 1)),
    ("_:", "_ =>", Arrow(":", 1)),
    ("Paid ->", "Paid =>", Arrow("->", 5)),
    ("Paid(by) ->", "Paid(by) =>", Arrow("->", 9)),
    ("\"a -> b\" ->", "\"a -> b\" =>", Arrow("->", 9)),
    ("_ ->", "_ =>", Arrow("->", 2)),
    ("default:", "_ =>", Word("default")),
    ("default ->", "_ =>", Word("default")),
    ("else:", "_ =>", Else),
    ("else ->", "_ =>", Else),
    ("else =>", "_ =>", Else),
];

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

/// The error at an arm that starts at `start`. The specification has the code to write, and leaves
/// the rest of the error open.
fn no_arm(start: usize, wrong: Wrong, arm: &str) -> Diag {
    match wrong {
        Word(word) => diag(
            S159 {
                word,
                fix: NoteId::WriteInstead.with([arm]),
            },
            start..start + word.len(),
            word,
        ),
        Else => diag(
            S020 {
                expected: NoteId::APattern,
                found: NoteId::Quoted.with(["else"]),
                fix: NoteId::WriteInstead.with([arm]),
            },
            start..start + "else".len(),
            "else",
        ),
        Arrow(written, after) => diag(
            S020 {
                expected: NoteId::Quoted.with(["=>"]),
                found: NoteId::Quoted.with([written]),
                fix: NoteId::WriteInstead.with([arm]),
            },
            start + after..start + after + written.len(),
            written,
        ),
    }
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

#[test]
fn an_arm_of_another_language_is_one_error_that_writes_it_in_laros() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (head, right, at) in HEADS {
            for value in VALUES {
                let written = format!("{head} {value}");
                let arm = format!("{right} {value}");
                wrong.extend(misleads(place, Slip::whole(&written, &arm), |start| {
                    no_arm(start, at, &arm)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * HEADS.len() * VALUES.len());
}

/// Each is an arm all the same, so the `match` has as many as were written.
#[test]
fn an_arm_of_another_language_is_an_arm_with_its_value() {
    for (entry, text) in PLACES {
        for (head, right, _) in HEADS {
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
        "    else -> h()\n",
        "  }\n",
        "  return match (s) {\n",
        "    Paid: \"a\"\n",
        "    Sent(by): by\n",
        "    else => \"b\"\n",
        "  }\n",
        "}\n",
        "component C(Status s) {\n",
        "  <p>@match (s) {\n",
        "    case Paid: <b>a</b>\n",
        "    Sent(by) -> <i>@{by}</i>\n",
        "    default -> c\n",
        "  }</p>\n",
        "}\n",
    );
    let error = |head: &str, value: &str, right: &str, wrong| {
        let start = at(input, &format!("{head} {value}"), 0).start;
        no_arm(start, wrong, &format!("{right} {value}"))
    };
    let checked = assert_parse(
        "matches_of_other_languages_arms",
        Entry::File,
        input,
        &[
            error("case Paid:", "\"a\"", "Paid =>", Word("case")),
            error("case Sent(by):", "by", "Sent(by) =>", Word("case")),
            error("default:", "\"b\"", "_ =>", Word("default")),
            error("Paid ->", "g()", "Paid =>", Arrow("->", 5)),
            error("Sent(by) ->", "{ g(by) }", "Sent(by) =>", Arrow("->", 9)),
            error("else ->", "h()", "_ =>", Else),
            // The first `Paid: "a"` of the text is the one after a `case`.
            no_arm(
                at(input, "    Paid: ", 0).start + 4,
                Arrow(":", 4),
                "Paid => \"a\"",
            ),
            no_arm(
                at(input, "    Sent(by): ", 0).start + 4,
                Arrow(":", 8),
                "Sent(by) => by",
            ),
            error("else =>", "\"b\"", "_ =>", Else),
            error("case Paid:", "<b>a</b>", "Paid =>", Word("case")),
            error("Sent(by) ->", "<i>@{by}</i>", "Sent(by) =>", Arrow("->", 9)),
            error("default ->", "c", "_ =>", Word("default")),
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
