//! "Text inside a tag is plain text" (Language specification → Markup → Text, rule 1), and so is each
//! bracket in it: none opens or closes one of the code's. So text with a bracket reads as a word there
//! would, whatever code stands above it. A bare brace in the text is a mistake of its own, and has only its own error.

use std::ops::Range;

use laros_diagnostics::messages::S067;
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::braces_in_text::{bare, unmark};
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, assert_errors, at, check, diag};

/// What a page may show, each with a bracket that has no other, or one of the wrong kind. A brace that
/// has an error where it's bare stands between `«` and `»`.
const BRACKETS: [&str; 14] = [
    "«}»",
    "«{»",
    "]",
    "[",
    ")",
    "(",
    "«}»«}»",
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
fn the_errors_of_braces_in_text_below_and_after_a_match() {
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
    let checked = assert_errors(
        Entry::File,
        input,
        &[below - 1..below, after..after + 1].map(|brace| bare(input, brace)),
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
}

/// "A function takes a block as a lambda, between its parentheses. The error is at the `{`" (Language
/// specification → Statements → Statements of other languages), whatever the markup in them shows.
#[test]
fn a_block_behind_a_call_with_markup_in_it_is_one_error_at_its_brace() {
    for markup in [
        "<p>Hi, name: Ada</p>",
        "<p>a, b</p>",
        "<p>\\}, )</p>",
        "<p>(</p>",
    ] {
        let input = format!("g({markup}) {{ save() }}\ny = 2\n");
        let brace = "g() ".len() + markup.len();
        let expected = diag(S067::BlockBehindACall {}, brace..brace + 1, "{");
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}
