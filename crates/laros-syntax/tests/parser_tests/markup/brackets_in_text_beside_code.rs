//! "Text inside a tag is plain text" (Language specification → Markup → Text, rule 1), and so is each
//! bracket in it: none opens or closes one of the code's. So text with a bracket reads as a word there
//! would, whatever code stands above it, and a brace too many in the code is that one error, whatever the
//! text around it shows. A bare brace in the text is a mistake of its own, and has only its own error.

use std::ops::Range;

use laros_diagnostics::{
    Code, NoteId,
    messages::{S148, S159},
};
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::braces_in_text::{bare, unmark};
use crate::around::assert_none;
use crate::reads_as::{outline, without_trivia};
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What a page may show, each with a bracket that has no other, or one of the wrong kind. A brace that
/// has an error where it's bare stands between `«` and `»`.
const BRACKETS: [&str; 14] = [
    "«}»",
    "«{»",
    "]",
    "[",
    ")",
    "(",
    "«}»}",
    "«}»«{»",
    "«}» ) ]",
    "( [ «{»",
    "(]",
    "«}» =>",
    "]: x",
    "«}») => «{»",
];

/// `bracket` with each brace written as one that's meant to be seen.
fn escaped(bracket: &str) -> String {
    let (text, _) = unmark(bracket);
    text.replace('{', "\\{").replace('}', "\\}")
}

/// The mistakes of the bare braces at `marks`, but for those in a quoted value, where a brace is text.
fn bare_braces(input: &str, marks: Vec<Range<usize>>) -> Vec<Diag> {
    let is_in_a_value = |mark: &Range<usize>| {
        let line = input[..mark.start].rsplit('\n').next();
        line.is_some_and(|line| line.contains("class=\"") && !line.contains("\">"))
    };
    let marks = marks.into_iter().filter(|mark| !is_in_a_value(mark));
    marks.map(|mark| bare(input, mark)).collect()
}

/// Valid programs, with `§` in text of a page. The `match` and the type of a function have a `=>`
/// each, which is where an arm's brace may be one too many.
const PROGRAMS: [&str; 14] = [
    // The type of a function below a `match`, and the text below it.
    "component C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n  <p>§</p>\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  derived () => void l = f\n  <p>§</p>\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  source () => void l = f\n  <p>§</p>\n}\n",
    // Above it, in another component, and in both.
    "component C() {\n  <p>§</p>\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n}\n",
    "component C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n}\ncomponent D() {\n  <p>§</p>\n}\n",
    "component D() {\n  <p>§</p>\n}\ncomponent C() {\n  match (s) {\n    A => a()\n  }\n  mount () => void l = f\n  <b>§</b>\n}\n",
    // Markup that an arm holds.
    "component C() {\n  match (s) {\n    A => <p>§</p>\n    B => { <b>§</b> }\n  }\n  mount () => void l = f\n}\n",
    // Text that goes on after code, on the same line.
    "component C() {\n  <p>@{ match (s) { A => b }} c => §</p>\n}\n",
    "component C(List<Row> rows) {\n  <ul>@for (Row r of rows; key r.id) { match (s) { A => b }} c => §</ul>\n}\n",
    "component C() {\n  <p class=\"@{match (s) { A => b }} c => §\">x</p>\n}\n",
    // Markup in brackets of the code.
    "component C() {\n  derived List<Markup> l = ([<p>§: x</p>])\n}\n",
    "component C() {\n  derived Map<string, Markup> l = ({ \"a\": <p>§ => x</p> })\n}\n",
    "component C() {\n  derived List<Markup> l = ([if (a) <p>§ => x</p> else <b>§: y</b>])\n}\n",
    "component C() {\n  mount Markup m = f(() => { return <p>§</p> })\n  g(<p>§, b: c</p>, 1)\n}\n",
];

#[test]
fn a_bracket_in_text_reads_as_a_word_there_does() {
    let mut wrong = Vec::new();
    for program in PROGRAMS {
        let input = format!("{}number n = 1\n", program.replace('§', "zz"));
        let meant = check(Entry::File, &input);
        assert_eq!(meant.diags, [], "{input:?}");
        for bracket in BRACKETS {
            for bracket in [bracket.to_owned(), escaped(bracket)] {
                let marked = format!("{}number n = 1\n", program.replace('§', &bracket));
                let (input, marks) = unmark(&marked);
                let checked = check(Entry::File, &input);
                let expected = bare_braces(&input, marks);
                let same = around_text(&checked.root()) == around_text(&meant.root());
                let shown = one_for_each_line(&input, expected.clone());
                if mistakes(&checked) != expected || checked.diags != shown || !same {
                    let tree = if same { "" } else { "\n  another tree" };
                    wrong.push(format!("{input:?}{tree}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, 2 * PROGRAMS.len() * BRACKETS.len());
}

/// The tree with `…` for each run of the page's own text, however many tokens it has.
fn around_text(root: &SyntaxNode) -> Vec<String> {
    let mut lines = without_trivia(root);
    for line in &mut lines {
        let depth = line.len() - line.trim_start().len();
        if line[depth..].starts_with("MARKUP_TEXT") || line[depth..].starts_with("ATTR_TEXT") {
            line.replace_range(depth.., "…");
        }
    }
    lines.dedup_by(|line, before| line.ends_with('…') && line == before);
    lines
}

#[test]
fn the_tree_of_braces_in_text_below_and_after_a_match() {
    let input = concat!(
        "component C() {\n",
        "  match (s) {\n",
        "    A => a()\n",
        "  }\n",
        "  mount () => void l = f\n",
        "  <p>}</p>\n",
        "}\n",
        "component D() {\n",
        "  <p class=\"@{match (s) { A => b }} c => }}\">@{ match (s) { A => b }} c => }}</p>\n",
        "}\n",
    );
    let below = at(input, "<p>}", 0).end;
    let after = at(input, "c => }}</p>", 0).start + "c => ".len();
    let checked = assert_parse(
        "braces_in_text_below_and_after_a_match",
        Entry::File,
        input,
        &[below - 1..below, after..after + 1].map(|brace| bare(input, brace)),
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
}

/// The error at the `}` right after `arm`.
fn one_too_many(input: &str, arm: &str, nth: usize) -> Diag {
    let end = at(input, &format!("{arm} }}"), nth).end;
    diag(S148 { close: "}" }, end - 1..end, "}")
}

/// "An extra one is skipped, and the text after it is read as if it weren't there" (Compiler → 10.
/// The front end → The parser → Recovery, rule 2). `¤` is that brace, and `§` stands in text.
#[test]
fn a_brace_too_many_after_an_arm_is_one_error_beside_text_with_brackets() {
    let programs = [
        "component C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n  <p>§</p>\n}\n",
        "component C() {\n  <p>§</p>\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\n",
        "component C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\ncomponent D() {\n  <p>§</p>\n}\n",
        "component D() {\n  <p>§</p>\n}\ncomponent C() {\n  match (s) {\n    A => a()¤\n    B => b()\n  }\n}\n",
        "component C(List<Row> rows) {\n  <ul>@for (Row r of rows; key r.id) {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n    <li>x§</li>\n  }</ul>\n}\n",
        "component C() {\n  <div>@if (a) {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  } else {\n    <b>§</b>\n  }</div>\n}\n",
        "component C() {\n  <p>@{\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  } x § y</p>\n}\n",
        "component C() {\n  <button on:click=@{() => {\n    match (s) {\n      A => a()¤\n      B => b()\n    }\n  }}>x §</button>\n}\n",
    ];
    for program in programs {
        let meant = format!(
            "{}number n = 1\n",
            program.replace('§', "x").replace('¤', "")
        );
        for bracket in ["x", "«}»", "«{»", ")", "]", "«}»}", "«}» =>"] {
            for bracket in [bracket.to_owned(), escaped(bracket)] {
                let text = format!("{}number n = 1\n", program.replace('§', &bracket));
                let (broken, marks) = unmark(&text.replace('¤', " }"));
                let mut expected = bare_braces(&broken, marks);
                // A `}` alone is told of only as its element's first mistake, and in these two the arm
                // is in the same element.
                if program.contains("} x § y") || program.contains("<button") {
                    expected.retain(|error| error.text != "}");
                }
                expected.push(one_too_many(&broken, "a()", 0));
                expected.sort_by_key(|error| error.at.start);
                assert_reads_as_beside_text(&broken, &meant, &expected);
            }
        }
    }
}

/// Asserts that `broken` has exactly the errors `expected`, that each brace too many is skipped, and that
/// the rest of its tree is the tree of `meant`, whatever words the page shows.
fn assert_reads_as_beside_text(broken: &str, meant: &str, expected: &[Diag]) {
    let checked = check(Entry::File, broken);
    assert_eq!(checked.diags, expected, "{broken}");
    let too_many = expected.iter().filter(|error| error.code == Code::S148);
    let root = checked.root();
    let errors = root
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::ERROR);
    let skipped: Vec<String> = errors.map(|node| node.text().to_string()).collect();
    assert_eq!(skipped, vec!["}"; too_many.count()], "{broken}");
    let repaired = check(Entry::File, meant);
    assert_eq!(repaired.diags, [], "{meant}");
    let without_words = |root: &SyntaxNode| -> Vec<String> {
        let lines = outline(root).into_iter();
        lines
            .map(|line| match line.find("CONTENT ") {
                Some(at) => line[..at + "CONTENT".len()].to_owned(),
                None => line,
            })
            .collect()
    };
    assert_eq!(
        without_words(&root),
        without_words(&repaired.root()),
        "{broken}"
    );
}

/// Each is a mistake of its own, and so is each bare brace in the text between them.
#[test]
fn a_brace_too_many_in_each_of_two_matches_is_an_error_at_each() {
    let text = concat!(
        "component C() {\n",
        "  match (s) {\n    A => a()¤\n    B => b()\n  }\n",
        "  <p>«}»</p>\n",
        "  match (t) {\n    A => a()¤\n    B => b()\n  }\n",
        "  <p>«{»</p>\n",
        "}\n",
    );
    let (broken, marks) = unmark(&text.replace('¤', " }"));
    let [below, last] = &bare_braces(&broken, marks)[..] else {
        panic!("two bare braces");
    };
    let expected = [
        one_too_many(&broken, "a()", 0),
        below.clone(),
        one_too_many(&broken, "a()", 1),
        last.clone(),
    ];
    let meant = text
        .replace('¤', "")
        .replace("«}»", "x")
        .replace("«{»", "x");
    assert_reads_as_beside_text(&broken, &meant, &expected);
}

/// "A function takes a block as a lambda, between its parentheses" (Language specification →
/// Statements → Statements of other languages). A `,` or a `:` that the page shows ends no argument
/// before it, so the advice has the markup whole.
#[test]
fn a_comma_and_a_colon_in_text_part_no_arguments_in_the_advice_for_a_block() {
    for markup in [
        "<p>Hi, name: Ada</p>",
        "<p>a, b</p>",
        "<p>\\}, )</p>",
        "<p>(</p>",
    ] {
        let input = format!("g({markup}) {{ save() }}\ny = 2\n");
        let written = format!("g({markup}) {{");
        let expected = diag(
            S159 {
                word: "g(…) { … }",
                fix: NoteId::PassTheBlockAsALambda
                    .with([format!("g({markup}, () => {{ save() }})")]),
            },
            0..written.len(),
            &written,
        );
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}
