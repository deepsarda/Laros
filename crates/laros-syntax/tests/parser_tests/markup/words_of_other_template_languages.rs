//! "A misspelled keyword, or a word of another template language, is an error too where both
//! parentheses and a `{` follow it, on one line and as its own word: … `@foreach (…) {`, `@while (…)
//! {`, `@switch (…) {`, `@unless (…) {`, `@elseif (…) {` and `@elif (…) {` get what Laros has
//! instead" (Language specification → Markup → Modes → Back to code with @, rule 3). "Without the
//! `{` they're text, like `@watch (new)`". Each is read as what Laros has, so only what it's told
//! of is said, and a mistake inside its block is reported as ever.

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::braces_in_text::{bare, unmark};
use crate::around::{assert_none, differs};
use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for the word and its parentheses.
const PLACES: [(Entry, &str); 5] = [
    (Entry::Content, "§ { <p>a</p> }\n<b>c</b>\n"),
    (Entry::Content, "<ul>§ { <li>a</li> }</ul>\n<b>c</b>\n"),
    (Entry::Content, "<p>a § { b } c</p>\n<b>c</b>\n"),
    (
        Entry::Content,
        "<div>\n  §   {\n    <p>a</p>\n  }\n</div>\n<b>c</b>\n",
    ),
    (
        Entry::File,
        "component A() {\n  <div>§ { <p>a</p> }</div>\n}\nnumber n = 1\n",
    ),
];

/// The error at `word`, which starts at `start`. `instead` is what Laros has.
fn no_such(start: usize, word: &str, instead: &str) -> Diag {
    diag(
        Code::S159,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write `{instead} {{ … }}` instead."),
    )
}

/// Asserts that each of `forms`, a word, its parentheses and what Laros has instead, is one error at
/// the word, and that the block and what's around it read as they do after `right`.
#[track_caller]
fn assert_one_error_at_the_word(right: &str, forms: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (word, parentheses, instead) in forms {
            for space in ["", " "] {
                let written = format!("{word}{space}{parentheses}");
                wrong.extend(differs(place, &written, right, |start| {
                    no_such(start, word, instead)
                }));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * forms.len());
}

#[test]
fn a_foreach_is_one_error_that_writes_a_for_with_a_key() {
    let todos = "@for (Todo todo of todos; key todo.id)";
    assert_one_error_at_the_word(
        todos,
        &[
            ("@foreach", "(Todo todo of todos)", todos),
            ("@foreach", "(todo in todos)", todos),
            ("@foreach", "($todos as $todo)", todos),
            ("@foreach", "(Todo todo of todos; key todo.id)", todos),
            // With Angular's word for the key.
            ("@foreach", "(todo of todos; track todo.id)", todos),
            ("@foreach", "(todo of todos; track(todo.id))", todos),
            ("@foreach", "(Todo todo of todos; track (todo.id))", todos),
            (
                "@foreach",
                "(name in names)",
                "@for (string name of names; key name)",
            ),
        ],
    );
}

/// Markup shows something for each item of a list, and has no loop that runs while a value is true.
#[test]
fn a_while_is_one_error_that_writes_a_for() {
    let todos = "@for (Todo todo of todos; key todo.id)";
    assert_one_error_at_the_word(
        "@if (a)",
        &[("@while", "(a)", todos), ("@while", "(a < 3)", todos)],
    );
}

#[test]
fn an_unless_is_one_error_that_writes_an_if_of_the_opposite() {
    assert_one_error_at_the_word(
        "@if (a)",
        &[
            ("@unless", "(a)", "@if (!a)"),
            ("@unless", "(a.b)", "@if (!a.b)"),
            ("@unless", "(!a)", "@if (a)"),
            ("@unless", "(a == b)", "@if (!(a == b))"),
            ("@unless", "(a && b)", "@if (!(a && b))"),
        ],
    );
}

/// The `@` and the one word are the one mistake, and the chain goes on: "an `else` that continues an
/// `@if` takes no `@`" (rule 2).
#[test]
fn an_else_if_in_one_word_is_one_error_and_goes_on_with_its_chain() {
    let places = [
        (
            Entry::Content,
            "@if (a) { <p>a</p> } § { <p>b</p> }\n<b>c</b>\n",
        ),
        (
            Entry::Content,
            "<div>\n  @if (a) {\n    <p>a</p>\n  }\n  § {\n    <p>b</p>\n  } else {\n    <p>c</p>\n  }\n</div>\n",
        ),
        (
            Entry::Content,
            "@if (a) { b } else if (c) { d } § { e } else if (f) { g } else { h }\n<b>c</b>\n",
        ),
    ];
    let forms = [
        ("@elseif", "b", "else if (b)"),
        ("@elif", "b", "else if (b)"),
        ("@elseif", "a.b == 1", "else if (a.b == 1)"),
        ("@elif", "!b", "else if (!b)"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (word, condition, right) in forms {
            wrong.extend(differs(
                place,
                &format!("{word} ({condition})"),
                right,
                |start| no_such(start, word, right),
            ));
        }
    }
    assert_none(&wrong, places.len() * forms.len());
}

/// What a `switch` holds is another language's too, so nothing is said of it.
#[test]
fn a_switch_is_one_error_whatever_its_cases_hold() {
    let blocks = [
        "{ 1 => <p>a</p>; _ => <p>b</p> }",
        "{ case 1: <p>a</p> }",
        "{\n  case 1:\n    <p>a</p>\n    break\n  case \"b\": { <p>b</p> }\n  default:\n    <p>c</p>\n}",
        "{ case 1: <p>@{a b}</p> }",
        "{ @case (1) { <p>a</p> } @default { <p>b</p> } }",
        "{ }",
    ];
    let places = [
        (Entry::Content, "§\n<b>c</b>\n"),
        (Entry::Content, "<div>§</div>\n<b>c</b>\n"),
        (
            Entry::File,
            "component A() {\n  <div>§</div>\n}\nnumber n = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for block in blocks {
            for subject in ["a", "a.b"] {
                wrong.extend(differs(
                    place,
                    &format!("@switch ({subject}) {block}"),
                    "@match (a) { _ => <p>b</p> }",
                    |start| no_such(start, "@switch", &format!("@match ({subject})")),
                ));
            }
        }
    }
    assert_none(&wrong, 2 * places.len() * blocks.len());
}

#[test]
fn a_mistake_inside_the_block_of_such_a_word_is_reported_too() {
    let block = "{\n  <p>@{a b}</p>\n}";
    let in_the_block = |start: usize| {
        diag(
            Code::S067,
            start..start + 1,
            "b",
            "`b` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
            "Put `b` on a line of its own, or write `;` before it.",
        )
    };
    let todos = "@for (Todo todo of todos; key todo.id)";
    for (before, word, parentheses, instead) in [
        ("", "@foreach", "(Todo todo of todos)", todos),
        ("", "@while", "(a)", todos),
        ("", "@unless", "(a)", "@if (!a)"),
        ("@if (a) { c } ", "@elseif", "(b)", "else if (b)"),
        ("@if (a) { c } ", "@elif", "(b)", "else if (b)"),
    ] {
        let input = format!("{before}{word} {parentheses} {block}\n<i>c</i>\n");
        let wrong = at(&input, "@{a b}", 0).start + "@{a ".len();
        let expected = [no_such(before.len(), word, instead), in_the_block(wrong)];
        assert_eq!(check(Entry::Content, &input).diags, expected, "{input}");
    }
}

/// Any word may stand after an `@` in text, with something in parentheses after it.
#[test]
fn such_a_word_without_a_brace_after_its_parentheses_is_text() {
    let input = concat!(
        "<p>@watch (new) and @maria (she's new) \\{ a \\}</p>\n",
        "<p>@foreach (a), @while (b), @switch (c), @unless (d), @elseif (e) and @elif (f)</p>\n",
        "<p>@foreach a \\{ b \\} @while \\{ c \\}</p>\n",
        "<p>@foreach (a)\n\\{ b \\}</p>\n",
        "<p>@unless (a) b \\{ c \\} @foreaches (a) \\{ b \\}</p>\n",
        "<p>\\@foreach (a) \\{ b \\} \\@switch (a) \\{ b \\}</p>\n",
        "<p title=\"@unless (a) { b; }\">c</p>\n",
        "@if (a) { b }\n<p>@elseif (b)</p>\n",
    );
    assert_parse(
        "words_of_other_template_languages_as_text",
        Entry::Content,
        input,
        &[],
    );
}

/// The word is text there too with bare braces behind it, and these are the mistake.
#[test]
fn bare_braces_behind_such_a_word_that_is_text_are_their_own_mistake() {
    for (marked, writes) in [
        ("<p>@maria (she's new) «{ a }»</p>\n", "@{a}"),
        ("<p>@foreach a «{ b }»</p>\n", "@{b}"),
        ("<p>@while «{ c }»</p>\n", "@{c}"),
        ("<p>@foreach (a)\n«{ b }»</p>\n", "@{b}"),
        ("<p>@unless (a) b «{ c }»</p>\n", "@{c}"),
        ("<p>@foreaches (a) «{ b }»</p>\n", "@{b}"),
        ("<p>\\@foreach (a) «{ b }»</p>\n", "@{b}"),
    ] {
        let (input, marks) = unmark(marked);
        let expected = bare(&input, marks[0].clone()).not_safe(writes);
        assert_eq!(check(Entry::Content, &input).diags, [expected], "{input}");
    }
}

/// "As its own word": after a letter or a number the `@` is part of an address or a handle.
#[test]
fn such_a_word_right_after_another_word_is_text() {
    let mut wrong = Vec::new();
    let words = [
        "@foreach", "@while", "@switch", "@unless", "@elseif", "@elif", "@iff",
    ];
    let places = ["<p>§</p>\n<b>c</b>\n", "§\n<b>c</b>\n", "<p>a § b</p>\n"];
    for file in places {
        for word in words {
            for before in ["me", "3", "a.b", "a-b"] {
                for block in ["\\{ b \\}", "{ b }"] {
                    let written = format!("{before}{word} (a) {block}");
                    let input = file.replace('§', &written);
                    let braces = input.find("{ b }").map(|start| start..start + block.len());
                    let expected: Vec<Diag> = braces
                        .map(|braces| bare(&input, braces).not_safe("@{b}"))
                        .into_iter()
                        .collect();
                    let checked = check(Entry::Content, &input);
                    if checked.diags != expected || !is_text(&checked, at(&input, &written, 0)) {
                        wrong.push(format!("{input}  {:?}", checked.diags));
                    }
                }
            }
        }
    }
    assert_none(&wrong, 2 * 4 * places.len() * words.len());
}

/// Whether all that stands at `place` is the page's text.
fn is_text(checked: &Checked, place: Range<usize>) -> bool {
    let root = checked.root();
    let tokens = root.descendants_with_tokens();
    let mut there = tokens
        .filter_map(|element| element.into_token())
        .filter(|token| {
            let range = token.text_range();
            usize::from(range.start()) < place.end && place.start < usize::from(range.end())
        });
    there.all(|token| token.kind() == SyntaxKind::MARKUP_TEXT)
}

#[test]
fn the_trees_of_words_of_other_template_languages() {
    let input = concat!(
        "<ul>@foreach (todo in todos) { <li>@{todo}</li> }</ul>\n",
        "@unless (a) { <p>a</p> } else { <p>b</p> }\n",
        "@if (a) { <p>a</p> } @elseif (b) { <p>b</p> }\n",
        "@while (a) { b }\n",
        "@switch (a) { case 1: <p>a</p> }\n",
    );
    let error = |word: &str, instead: &str| no_such(at(input, word, 0).start, word, instead);
    let todos = "@for (Todo todo of todos; key todo.id)";
    assert_parse(
        "words_of_other_template_languages",
        Entry::Content,
        input,
        &[
            error("@foreach", todos),
            error("@unless", "@if (!a)"),
            error("@elseif", "else if (b)"),
            error("@while", todos),
            error("@switch", "@match (a)"),
        ],
    );
}
