//! A statement of another language "is one compile error", at its word, and "the text is fixed for each
//! word" (Language specification → Statements → Statements of other languages), so it's the same one whatever
//! the condition is. What's wrong in the condition is an error of its own, which shows where it stands on
//! another line.
//!
//! Each word is tried with a plain condition, with `and`, `or` and `not`, and with a mistake in it, and what
//! Laros has instead, put in the statement's place, has no error.
//!
//! The last test is the other way round: the statements that the advice writes, functions of your own
//! with these names, and page text that starts with one of them have no error.

use std::ops::Range;

use laros_diagnostics::words::Place::{self, Arm, Between};
use laros_diagnostics::{
    NoteId,
    messages::{S020, S173},
};

use super::first_of_each_line;
use crate::around::{around, assert_none, differs_by};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_misspelled_word, of_word};

/// A statement of another language: its word, and where it stands (`§`).
pub(super) struct Statement {
    pub(super) place: (Entry, &'static str),
    word: &'static str,
    /// The whole statement, with `§` for its condition.
    pub(super) written: &'static str,
    /// What Laros has instead, with `§` for the condition and `¤` for what the block holds.
    pub(super) right: &'static str,
    /// What the block holds there.
    block: &'static str,
    /// Whether `right` has the opposite of the condition.
    pub(super) opposite: bool,
    /// The words in its block that have an error of their own.
    arms: &'static [&'static str],
}

pub(super) const BODY: (Entry, &str) = (Entry::Body, "§\ny = 2\n");
const BELOW_AN_IF: (Entry, &str) = (Entry::Body, "if (z) { f() } § else { h() }\ny = 2\n");

/// One that is what it's meant as but for its word: `else if` and its like.
pub(super) const fn same(
    place: (Entry, &'static str),
    word: &'static str,
    written: &'static str,
    right: &'static str,
    block: &'static str,
) -> Statement {
    Statement {
        place,
        word,
        written,
        right,
        block,
        opposite: false,
        arms: &[],
    }
}

/// One whose condition is turned round: `unless` and its like.
const fn opposite(
    place: (Entry, &'static str),
    word: &'static str,
    written: &'static str,
    right: &'static str,
    block: &'static str,
) -> Statement {
    Statement {
        opposite: true,
        ..same(place, word, written, right, block)
    }
}

const ELSE_IF: &str = "else if (§) { ¤ }";

/// The ones that are an `if` or a `while` with another word.
pub(super) const IFS_AND_LOOPS: [Statement; 5] = [
    same(BELOW_AN_IF, "elif", "elif (§) { g() }", ELSE_IF, "g()"),
    same(BELOW_AN_IF, "elsif", "elsif (§) { g() }", ELSE_IF, "g()"),
    same(BELOW_AN_IF, "elseif", "elseif (§) { g() }", ELSE_IF, "g()"),
    opposite(BODY, "unless", "unless (§) { g() }", "if (§) { ¤ }", "g()"),
    opposite(BODY, "until", "until (§) { g() }", "while (§) { ¤ }", "g()"),
];

/// The ones whose block changes too.
pub(super) const OTHERS: [Statement; 7] = [
    same(
        BODY,
        "switch",
        "switch (§) {\n  case 1: g(); break\n  default: h()\n}",
        "match (§) { ¤ }",
        "1 => g(); _ => h()",
    ),
    same(
        BODY,
        "swich",
        "swich (§) { case 1: g() }",
        "match (§) { ¤ }",
        "1 => g(); _ => h()",
    ),
    Statement {
        arms: &["case", "default"],
        ..same(
            (Entry::Body, "x = §\ny = 2\n"),
            "switch",
            "switch (§) { case 1: 2; default: 3 }",
            "match (§) { ¤ }",
            "1 => 2; _ => 3",
        )
    },
    opposite(
        BODY,
        "do",
        "do { g() } while (§)",
        "while (true) { ¤; if (§) { break } }",
        "g()",
    ),
    opposite(
        BODY,
        "do",
        "do {\n  g()\n}\nwhile (§)",
        "while (true) { ¤; if (§) { break } }",
        "g()",
    ),
    // It runs until the condition holds, so that's what ends it.
    same(
        BODY,
        "do",
        "do { g() } until (§)",
        "while (true) { ¤; if (§) { break } }",
        "g()",
    ),
    same(
        BODY,
        "do",
        "do {\n  g()\n}\nuntil (§)",
        "while (true) { ¤; if (§) { break } }",
        "g()",
    ),
];

/// A condition as it's written, the one that Laros has, and its opposite. A `!` is of the one value behind
/// it, so only an operator between two values needs parentheses for it, and a `not` is of all that's
/// compared behind it: Python and Ruby read `not a == b` as `not (a == b)`.
const CONDITIONS: [(&str, &str, &str); 39] = [
    ("a", "a", "!a"),
    ("a.b", "a.b", "!a.b"),
    ("!a", "!a", "a"),
    ("a == 1", "a == 1", "!(a == 1)"),
    ("a < b", "a < b", "!(a < b)"),
    // No tag, though a letter follows the `<`.
    ("a <b", "a <b", "!(a <b)"),
    ("a<b && c>d", "a<b && c>d", "!(a<b && c>d)"),
    ("a && b", "a && b", "!(a && b)"),
    ("a and b", "a && b", "!(a && b)"),
    ("a or b", "a || b", "!(a || b)"),
    ("not a", "!a", "a"),
    ("a and not b", "a && !b", "!(a && !b)"),
    ("a and (b or c)", "a && (b || c)", "!(a && (b || c))"),
    ("a <> b", "a != b", "!(a != b)"),
    ("a === b", "a == b", "!(a == b)"),
    ("a !== b", "a != b", "!(a != b)"),
    ("a == 'x'", "a == \"x\"", "!(a == \"x\")"),
    ("a\n    and b", "a && b", "!(a && b)"),
    ("g()", "g()", "!g()"),
    ("xs[0]", "xs[0]", "!xs[0]"),
    ("(a)", "(a)", "!(a)"),
    ("a.b.c()", "a.b.c()", "!a.b.c()"),
    ("a?.b()", "a?.b()", "!a?.b()"),
    ("await f()", "await f()", "!await f()"),
    ("a is Circle", "a is Circle", "!(a is Circle)"),
    ("a ?? b", "a ?? b", "!(a ?? b)"),
    ("if (a) b else c", "if (a) b else c", "!(if (a) b else c)"),
    ("!g()", "!g()", "g()"),
    ("!!a", "!!a", "!a"),
    ("!(a == b)", "!(a == b)", "a == b"),
    ("!a && b", "!a && b", "!(!a && b)"),
    ("!(a) && (b)", "!(a) && (b)", "!(!(a) && (b))"),
    ("(a) == (b)", "(a) == (b)", "!((a) == (b))"),
    ("(a) and (b)", "(a) && (b)", "!((a) && (b))"),
    ("not a == b", "!(a == b)", "a == b"),
    ("not a and b", "!a && b", "!(!a && b)"),
    ("not a or b", "!a || b", "!(!a || b)"),
    ("not (a and b)", "!(a && b)", "a && b"),
    ("a and not b == c", "a && !(b == c)", "!(a && !(b == c))"),
];

impl Statement {
    /// The error at its word, which starts at `start`.
    pub(super) fn error(&self, start: usize) -> Diag {
        let word = match self.word {
            "swich" => "switch",
            word => word,
        };
        of_misspelled_word(self.word, word, Place::Statement, start)
    }

    /// What's wrong with `written`, which is this statement with `condition`, if anything, where Laros has
    /// `meant`: its word has the one error, and only what's wrong in the condition on another line shows too.
    pub(super) fn differs(&self, written: &str, condition: &str, meant: &str) -> Option<String> {
        let right = self.advice_filled_in(meant);
        differs_by(self.place, written, &right, |start| {
            let input = self.place.1.replace('§', written);
            let open = written.find(&format!("({condition})"));
            let behind = open.expect("the condition's parentheses") + 1;
            let mut found = vec![self.error(start)];
            found.extend(self.errors_of(condition, start + behind));
            first_of_each_line(&input, &found)
        })
    }

    /// The errors about `condition`, which starts at `start`, as a statement of Laros's has them.
    fn errors_of(&self, condition: &str, start: usize) -> impl Iterator<Item = Diag> {
        let (before, behind) = if self.right.starts_with("match") {
            ("match (", ") { _ => g() }")
        } else {
            ("while (", ") { g() }")
        };
        let here = move |at: Range<usize>| {
            let moved = |at: usize| start + at - before.len();
            moved(at.start)..moved(at.end)
        };
        let own = check(Entry::Body, &format!("{before}{condition}{behind}"));
        own.found.into_iter().map(move |error| Diag {
            at: here(error.at.clone()),
            over: error.over.clone().map(here),
            ..error
        })
    }

    /// The errors in its block where it stands at `start` with `condition`.
    pub(super) fn errors_of_arms(
        &self,
        start: usize,
        condition: &str,
    ) -> impl Iterator<Item = Diag> {
        let written = self.written.replace('§', condition);
        self.arms.iter().map(move |word| {
            let at = start + written.find(word).expect("the word of an arm");
            of_word(word, Arm, at..at + word.len())
        })
    }

    /// Its advice with `condition`, and the block's own code in place of the `…`.
    pub(super) fn advice_filled_in(&self, condition: &str) -> String {
        self.right.replace('¤', self.block).replace('§', condition)
    }
}

#[test]
fn a_statement_with_any_condition_is_one_error_at_its_word_and_has_the_tree_of_laros_own() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for statement in IFS_AND_LOOPS.iter().chain(&OTHERS) {
        for (condition, right, turned) in CONDITIONS {
            all += 1;
            let meant = if statement.opposite { turned } else { right };
            let written = statement.written.replace('§', condition);
            wrong.extend(statement.differs(&written, condition, meant));
        }
    }
    assert_none(&wrong, all);
}

/// A mistake in a condition: its text, the part of that before what's marked, and the error, where the
/// mark starts.
type Mistake = (&'static str, &'static str, fn(usize) -> Diag);

/// A `match` compares a value with its arms, so an assignment there may be meant as one.
const IN_A_MATCH: Mistake = ("a = b", "a ", |at| {
    let fix = NoteId::AssignAbove.with(["a", "=", "b"]);
    diag(S173::InsideAValue { fix }, at..at + 1, "=")
});

const IN_A_TEST: Mistake = ("a = b", "a ", |at| {
    let fix = NoteId::WriteAComparison.with(["a", "b"]);
    diag(S173::Test { fix }, at..at + 1, "=")
});

const ANYWHERE: [Mistake; 2] = [
    ("a & 1", "a ", |at| of_word("&", Between, at..at + 1)),
    ("a, b", "a", |at| {
        let no_comma = S020 {
            expected: NoteId::Quoted.with([")"]),
            found: NoteId::Quoted.with([","]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with([")"])]),
        };
        diag(no_comma, at..at, "")
    }),
];

/// On the statement's line the error at its word is the one that's shown, and the mistake is found beside
/// it. On a line of its own the condition shows it too.
#[test]
fn a_mistake_in_the_condition_keeps_its_own_error() {
    let mut wrong = Vec::new();
    let mut all = 0;
    let statements = IFS_AND_LOOPS.iter().chain(&OTHERS);
    for (statement, before) in
        statements.flat_map(|statement| [(statement, ""), (statement, "\n  ")])
    {
        let is_match = statement.right.contains("match");
        let assigned = if is_match { IN_A_MATCH } else { IN_A_TEST };
        for (condition, in_front, no_such) in [assigned].into_iter().chain(ANYWHERE) {
            let (entry, text) = statement.place;
            let condition = format!("{before}{condition}");
            let written = statement.written.replace('§', &condition);
            let input = text.replace('§', &written);
            let start = text.find('§').expect("a place for the statement");
            let own = statement.written.find('§').expect("its condition");
            let own = start + own + before.len() + in_front.len();
            let mut found = vec![statement.error(start), no_such(own)];
            found.extend(statement.errors_of_arms(start, &condition));
            let shown = first_of_each_line(&input, &found);
            let checked = check(entry, &input);
            let right = statement.advice_filled_in("a == b");
            let meant = check(entry, &text.replace('§', &right));
            let same = around(&checked.root(), &(start..start + written.len()))
                == around(&meant.root(), &(start..start + right.len()));
            if checked.found != found || checked.diags != shown || !same {
                wrong.push(format!("{input:?}, tree {same}\n  {:?}", checked.found));
            }
            all += 1;
        }
    }
    assert_none(&wrong, all);
}

/// The trees: each condition stands whole in its statement, with the words of other languages in it.
#[test]
fn the_trees_of_borrowed_statements_with_words_for_their_operators() {
    let input = concat!(
        "if (a) { f() } elif (b and not c) { g() }\n",
        "unless (a or b) { g() }\n",
        "until (not a) { g() }\n",
        "unless (\n  a = b\n) { g() }\n",
        "h()\n",
    );
    let error = |word: &str, nth: usize| of_word(word, Place::Statement, at(input, word, nth));
    assert_parse(
        "borrowed_statements_with_words_for_operators",
        Entry::Body,
        input,
        &[
            error("elif", 0),
            error("unless", 0),
            error("until", 0),
            error("unless", 1),
            diag(
                S173::Test {
                    fix: NoteId::WriteAComparison.with(["a", "b"]),
                },
                at(input, "=", 0),
                "=",
            ),
        ],
    );
}

/// "These words aren't keywords, so a function of yours may have one as its name" (Statements of other
/// languages), and in markup "without the `{` they're text" (Markup → Modes → Back to code with @,
/// rule 3), as a word with no `@` always is. A brace behind one is a brace that the page shows.
#[test]
fn laros_statements_own_functions_and_page_text_with_these_words_have_no_error() {
    assert_parse(
        "correct_code_like_borrowed_statements",
        Entry::File,
        concat!(
            "function void loop() { }\n",
            "function boolean unless(boolean a) { return !a }\n",
            "function boolean until(boolean a, () => void run) {\n  run()\n  return a\n}\n",
            "function void f(boolean a, boolean b, number n) {\n",
            "  if (a) { loop() } else if (b) { loop() }\n",
            "  if (!a) { loop() }\n",
            "  while (!a) { loop() }\n",
            "  while (true) { loop(); if (!a) { break } }\n",
            "  match (n) { 1 => loop(); _ => unless(a) }\n",
            "  loop()\n",
            "  unless(a)\n",
            "  until(a, () => { loop() })\n",
            "  if (unless(a) && until(b, loop)) { loop() }\n",
            "}\n",
            "component C(boolean a) {\n",
            "  <p>unless (a) it stops</p>\n",
            "  <p>until (a) \\{ b \\}</p>\n",
            "  <p>switch (a) \\{ case 1 \\}</p>\n",
            "  <p>\n    loop \\{ a \\}\n    do \\{ a \\} while (b)\n    elif (a) \\{ b \\}\n  </p>\n",
            "  <p>@unless (a) it stops</p>\n",
            "  <div>@if (!a) { <i>unless (a) you go</i> }</div>\n",
            "}\n",
        ),
        &[],
    );
}
