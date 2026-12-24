//! A postfix `?` with a blank before it, at the end of its line. A `?` is one of the tokens a
//! statement can end with, so the line break after it ends the statement (Language specification →
//! Lexical structure → Statements and line breaks), and the line below is the next one, whatever
//! markup and colons it holds. The blank is trivia: the tree is the one of `load()?`. JavaScript's
//! `c ? <a/> : <b/>` is an error on one line and over several.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What may stand between a value and its `?`.
const BLANKS: [&str; 4] = [" ", "   ", "\t", " <!-- a: b --> "];

/// What may stand after the `?` on its line.
const ENDS: [&str; 3] = ["\n", "\r\n\r\n", " <!-- a ? b : c -->\n"];

/// Whether `text`, with `¤` for the blank before a `?` and `¶` for the end of its line, has no error
/// and the tree it has without the blank. Gives the texts where that isn't so.
#[track_caller]
fn blanks_that_change(entry: Entry, text: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    for end in ENDS {
        let text = text.replace('¶', end);
        let touching = check(entry, &text.replace('¤', ""));
        assert_eq!(touching.diags, [], "{text:?}");
        let meant = without_trivia(&touching.root());
        for blank in BLANKS {
            let input = text.replace('¤', blank);
            let checked = check(entry, &input);
            if !checked.diags.is_empty() {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            } else if without_trivia(&checked.root()) != meant {
                wrong.push(format!("{input:?}\n  another tree"));
            }
        }
    }
    wrong
}

/// Statements that end with a `?`.
const STATEMENTS: [&str; 9] = [
    "Todo t = load()¤?",
    "mut Todo t = load(id: 1)¤?",
    "Todo t = first¤?",
    "Todo t = todos.first(done: true).copy()¤?",
    "Todo t = todos[0]¤?",
    "t = load()¤?",
    "n += load()¤?",
    "load()¤?",
    "Todo t = load()\n    .first()¤?",
];

/// Lines that stand below them, with the markup and the colons that a ternary's values have.
const BELOW: [&str; 14] = [
    "if (t.done) { <p>@{t.title}</p> }",
    "if (t.done) {\n    <p>@{t.title}</p>\n  }",
    "if (t.done) {\n    <p>a</p>\n  } else {\n    <b>c: d</b>\n  }",
    "Markup m = <p>a</p>",
    "Markup m = <p title=\"a: b\">c : d</p>",
    "Markup m = <Card a=@{b}>\n    c\n  </Card>",
    "x = <p />",
    "x = (<p>a</p>)",
    "x = { \"a\": <p>a</p> }",
    "<p>a</p>",
    "<p>a : b</p>\n  <b>c</b>",
    "save(<p>a</p>, id: 1)",
    "match (t) { A => <p>a</p>; _ => <b>b</b> }",
    "Todo u = load()¤?\n  Markup m = <p>a</p>",
];

#[test]
fn a_statement_that_ends_with_a_blank_and_a_question_mark_ends_at_its_line() {
    let mut wrong = Vec::new();
    for statement in STATEMENTS {
        for below in BELOW {
            for (entry, text) in [
                (Entry::Body, format!("{statement}¶{below}\ny = 2\n")),
                (
                    Entry::File,
                    format!(
                        "component A() {{\n  {statement}¶  {below}\n}}\nrecord R {{ string s }}\n"
                    ),
                ),
            ] {
                wrong.extend(blanks_that_change(entry, &text));
            }
        }
    }
    let all = STATEMENTS.len() * BELOW.len() * 2 * ENDS.len() * BLANKS.len();
    assert_none(&wrong, all);
}

/// A `return`, a `match`'s value and a file's top level are no other than a constant in a body.
#[test]
fn a_blank_before_a_question_mark_says_nothing_wherever_its_statement_stands() {
    let mut wrong = Vec::new();
    let texts = [
        (
            Entry::File,
            "Todo t = load()¤?¶Markup m = <p>a: b</p>\nnumber n = 1\n",
        ),
        (
            Entry::File,
            "function Todo f() {\n  if (a) {\n    return load()¤?¶  }\n  return b\n}\n",
        ),
        (Entry::Body, "return load()¤?¶<p>a: b</p>\n"),
        (Entry::Body, "g(() => {\n  load()¤?¶  <p>a: b</p>\n})\n"),
        (
            Entry::Body,
            "x = if (a) { load()¤?¶} else { <b>c: d</b> }\n",
        ),
        (
            Entry::Body,
            "x = Todo {\n  a: load()¤?¶  b: <p>a</p>\n  c: <b>d: e</b>\n}\n",
        ),
        (
            Entry::Content,
            "<p>@{\n  Todo t = load()¤?¶  <b>a: b</b>\n}</p>\n",
        ),
    ];
    for (entry, text) in texts {
        wrong.extend(blanks_that_change(entry, text));
    }
    assert_none(&wrong, texts.len() * ENDS.len() * BLANKS.len());
}

/// Arms are items on lines (Patterns → Grammar, `Lines(MatchArm)`), so an arm ends at its line too,
/// and the next one has a pattern and a `=>` of its own.
#[test]
fn an_arm_that_ends_with_a_blank_and_a_question_mark_ends_above_the_next_one() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "x = match (s) {\n§}\ny = 2\n"),
        (Entry::Body, "return match (s) {\n§}\n"),
        (Entry::Body, "match (s) {\n§}\ny = 2\n"),
        (Entry::Content, "<p>@match (s) {\n§}</p>\n<b>c</b>\n"),
    ];
    let below = [
        "B => <p>b</p>",
        "B => { <p>a: b</p> }",
        "B(n) => <p>@{n}: b</p>",
        "User u => <p>a</p>",
        "\"b: c\" => <p>b</p>",
        "1 | 2 => <p>b</p>",
        "_ => <p>b</p>",
        "_ => g(id: 1)",
        "_ => { \"k\": <p>a</p> }",
    ];
    for (entry, place) in places {
        for next in below {
            for arms in [
                format!("  A => load()¤?¶  {next}\n"),
                format!("  A => load()¤?¶  C => load()¤?¶  {next}\n"),
                format!("  D => 1\n  A => load()¤?¶  {next}\n  _ => load()¤?¶"),
            ] {
                wrong.extend(blanks_that_change(entry, &place.replace('§', &arms)));
            }
        }
    }
    let all = places.len() * below.len() * 3 * ENDS.len() * BLANKS.len();
    assert_none(&wrong, all);
}

#[test]
fn the_tree_of_a_component_with_blanks_before_its_question_marks() {
    let input = concat!(
        "component A(Status s) {\n",
        "  Todo t = load() ?\n",
        "  if (t.done) {\n",
        "    <p>@{t.title}</p>\n",
        "  }\n",
        "  Todo u = load() ?\n",
        "  Markup m = <p>a: b</p>\n",
        "  x = match (s) {\n",
        "    A => load() ?\n",
        "    B => <p>b</p>\n",
        "  }\n",
        "}\n",
    );
    let checked = assert_parse(
        "question_marks_after_a_blank_at_a_lines_end",
        Entry::File,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TRY_EXPR), 3);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}

/// The error at the `nth` `?` of `input`, whose advice writes `right`.
fn no_ternary(input: &str, nth: usize, right: &str) -> Diag {
    diag(
        Code::S059,
        at(input, "?", nth),
        "?",
        "`? :` is JavaScript's, and Laros has no such operator",
        &format!("Write {right}."),
    )
}

/// The `:` after the first value is what makes it one, on its line or on a line below.
#[test]
fn a_ternary_of_markup_is_one_error_also_where_its_question_mark_ends_a_line() {
    let short = "if (c) { <a/> } else { <b/> }";
    for (written, right) in [
        ("c ? <a/> : <b/>", short),
        ("c ? <a/> :\n  <b/>", short),
        ("c ? <a/>\n  : <b/>", short),
        ("c ?\n  <a/> : <b/>", short),
        ("c ?\n  <a/> :\n  <b/>", short),
        ("c ?\n  <a/>\n  : <b/>", short),
        ("c ?\n    <a/>\n    : <b/>", short),
        ("c\n  ? <a/>\n  : <b/>", short),
        (
            "load() ?\n  <p>a: b</p>\n  : <b/>",
            "if (load()) { <p>a: b</p> } else { <b/> }",
        ),
        (
            "load() ?\n  <p>a</p> :\n  null",
            "if (load()) { <p>a</p> } else { null }",
        ),
    ] {
        for text in [
            "Markup m = §\ny = 2\n",
            "return §\n",
            "x = match (s) {\n  A => §\n  _ => <i/>\n}\ny = 2\n",
        ] {
            let input = text.replace('§', written);
            assert_eq!(
                check(Entry::Body, &input).diags,
                [no_ternary(&input, 0, right)],
                "{input:?}"
            );
        }
    }
}

/// The line above ends with its own `?`, so the ternary's is the second one.
#[test]
fn a_ternary_below_a_line_that_ends_with_a_blank_and_a_question_mark_is_one_error() {
    let input = concat!(
        "Todo t = load() ?\n",
        "Markup m = t.done ? <a/> : <b/>\n",
        "Todo u = load() ?\n",
        "Markup n = <p>a</p>\n",
    );
    let checked = assert_parse(
        "ternary_of_markup_below_a_blank_and_a_question_mark",
        Entry::Body,
        input,
        &[no_ternary(input, 1, "if (t.done) { <a/> } else { <b/> }")],
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 4);
}
