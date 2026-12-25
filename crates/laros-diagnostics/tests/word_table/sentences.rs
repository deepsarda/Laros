//! What holds for the sentences of every row and of every topic, whatever they say (`docs/errors.md`,
//! What a message says). Whether they're good ones is for whoever reads the snapshot. These are the
//! mistakes that a reader of the snapshot easily misses.

use std::collections::BTreeSet;

use laros_diagnostics::words::{Topic, WordRow};

use super::{assert_of_every_row, in_backticks, said};

/// What the compiler's own words are called here: "make a variable", "a value", "a line", "a case". A
/// Laros word that the reader needs, like `match`, stands in backticks.
const WORDS_OF_THE_COMPILER: [&str; 29] = [
    "arm",
    "arms",
    "compiler",
    "declaration",
    "declarations",
    "declare",
    "declared",
    "declares",
    "expression",
    "expressions",
    "identifier",
    "identifiers",
    "infer",
    "inferred",
    "infers",
    "initializer",
    "literal",
    "literals",
    "operand",
    "operands",
    "operator",
    "operators",
    "parser",
    "statement",
    "statements",
    "syntax",
    "token",
    "tokens",
    "unexpected",
];

/// "No jokes, no exclamation marks, no "oops", no "please", no praise, no blame. It's read for the tenth
/// time, too."
const WORDS_OF_A_TONE: [&str; 8] = [
    "cannot",
    "forbidden",
    "illegal",
    "invalid",
    "must",
    "oops",
    "please",
    "sorry",
];

/// Each sentence that a row holds, by its part.
fn texts(row: &WordRow) -> impl Iterator<Item = (String, &'static str)> {
    let help = row.help.iter().enumerate();
    [(String::from("what's wrong"), row.wrong)]
        .into_iter()
        .chain(help.map(|(n, line)| (format!("line {n} of the help"), *line)))
}

/// `text` without what stands in backticks.
fn without_code(text: &str) -> String {
    text.split('`').step_by(2).collect::<Vec<_>>().join("`")
}

/// What's wrong with `text` as a line of whole sentences.
fn as_sentences(text: &str) -> Vec<&'static str> {
    let mut wrong = Vec::new();
    let is_cut = text.trim() != text || text.contains("  ") || text.contains(char::is_control);
    if text.is_empty() || is_cut {
        wrong.push("has a space or a line break too many");
    }
    if !text.starts_with(|c: char| c.is_ascii_uppercase() || c == '`') {
        wrong.push("doesn't start like a sentence");
    }
    let has_code_in_pairs = text.matches('`').count().is_multiple_of(2);
    let is_code_shown = in_backticks(text).all(|code| code.trim() == code && !code.is_empty());
    if !has_code_in_pairs || !is_code_shown {
        wrong.push("has a backtick too many");
    }
    let prose = without_code(text);
    if prose.contains(['!', '…']) || prose.contains("...") {
        wrong.push("has a sign that belongs in code");
    }
    wrong
}

/// The first of `words` that `text` uses outside of its code.
fn uses<'w>(words: &[&'w str], text: &str) -> Option<&'w str> {
    let prose = without_code(text).to_lowercase();
    let letters = |c: char| !c.is_alphabetic() && c != '\'';
    let used: BTreeSet<&str> = prose.split(letters).collect();
    words.iter().copied().find(|word| used.contains(word))
}

/// The place of the error comes behind what's wrong, so that ends with no period. Each line of the help
/// does.
#[test]
fn each_text_of_a_row_is_made_of_whole_sentences() {
    assert_of_every_row(|_, row| {
        let mut wrong = Vec::new();
        if row.help.is_empty() {
            wrong.push(String::from("says nothing about what to do"));
        }
        for (part, text) in texts(row) {
            for what in as_sentences(text) {
                wrong.push(format!("{part} {what}: {text:?}"));
            }
            let is_first = part == "what's wrong";
            if text.ends_with(['.', ',', ':', ';', '?']) == is_first {
                wrong.push(format!("{part} ends in the wrong way: {text:?}"));
            }
        }
        wrong
    });
}

#[test]
fn no_row_speaks_the_language_of_the_compiler() {
    assert_of_every_row(|_, row| {
        texts(row)
            .flat_map(|(part, text)| {
                let words = [
                    uses(&WORDS_OF_THE_COMPILER, text),
                    uses(&WORDS_OF_A_TONE, text),
                ];
                let words = words.into_iter().flatten();
                words.map(move |word| format!("{part} says \"{word}\": {text:?}"))
            })
            .collect()
    });
}

/// "An example starts with "for example:" and is correct Laros. Never "like `x`"." So no example can pass
/// for the code to write. `laros-db` puts each into a program.
#[test]
fn an_example_comes_behind_for_example_and_nowhere_else() {
    assert_of_every_row(|_, row| {
        let mut wrong = Vec::new();
        for (part, text) in texts(row) {
            let lower = text.to_lowercase();
            if lower.contains("like `") || lower.contains("such as") || lower.contains("e.g.") {
                wrong.push(format!("{part} has an example without its words: {text:?}"));
            }
            // `https://example.com` is code.
            let named = without_code(&lower).matches("example").count();
            if named != text.matches("for example: `").count() {
                wrong.push(format!(
                    "{part} has no code behind \"for example\": {text:?}"
                ));
            }
            if part == "what's wrong" && named > 0 {
                wrong.push(format!("{part} has an example: {text:?}"));
            }
        }
        wrong
    });
}

/// "It's fixed text. … It never rewrites the reader's line in Laros": whatever the word, only the word
/// differs, and it stands there as it's written, `React.useState` too.
#[test]
fn a_rows_text_changes_with_the_word_and_nothing_else() {
    const STAND_IN: &str = "Q0Q";
    assert_of_every_row(|id, row| {
        let mut wrong = Vec::new();
        for (part, text) in texts(row) {
            let holes = text.match_indices('{');
            let others = holes.filter(|&(at, _)| {
                let behind = text[at + 1..].split('}').next().unwrap_or("");
                let is_hole = !behind.is_empty() && behind.bytes().all(|b| b.is_ascii_digit());
                is_hole && behind != "0"
            });
            if others.count() > 0 {
                wrong.push(format!("{part} has a hole of its own: {text:?}"));
            }
        }
        let (of_any, help_of_any) = said(id, STAND_IN);
        for word in row.words.iter().copied().chain(["React.useState"]) {
            let (first, help) = said(id, word);
            let expected: Vec<String> = help_of_any
                .iter()
                .map(|line| line.replace(STAND_IN, word))
                .collect();
            if first != of_any.replace(STAND_IN, word) || help != expected {
                wrong.push(format!(
                    "{first:?} {help:?} beside {of_any:?} {help_of_any:?}"
                ));
            }
            if help.len() != row.help.len() {
                wrong.push(format!("{} lines, not {}", help.len(), row.help.len()));
            }
        }
        wrong
    });
}

/// Two lines that say the same would make the reader look for a difference.
#[test]
fn no_line_of_the_help_stands_twice() {
    assert_of_every_row(|_, row| {
        let different: BTreeSet<&str> = row.help.iter().copied().collect();
        if different.len() == row.help.len() {
            vec![]
        } else {
            vec![format!("says a thing twice: {:?}", row.help)]
        }
    });
}

#[test]
fn a_topic_has_a_name_of_its_own_whole_sentences_and_an_example() {
    let mut names = BTreeSet::new();
    let mut explanations = BTreeSet::new();
    let mut wrong = Vec::new();
    for topic in Topic::ALL {
        let (name, explanation, example) = (topic.name(), topic.explanation(), topic.example());
        let is_small = name.chars().all(|c| c.is_ascii_lowercase() || c == ' ');
        if name.is_empty() || !is_small || !names.insert(name) {
            wrong.push(format!("{name:?} isn't a name of its own"));
        }
        if !explanations.insert(explanation) {
            wrong.push(format!("{name} has the explanation of another"));
        }
        for what in as_sentences(explanation) {
            wrong.push(format!("{name}'s explanation {what}: {explanation:?}"));
        }
        if !explanation.ends_with('.') {
            wrong.push(format!("{name}'s explanation has no end: {explanation:?}"));
        }
        for words in [&WORDS_OF_A_TONE[..], &WORDS_OF_THE_COMPILER] {
            if let Some(word) = uses(words, explanation) {
                wrong.push(format!(
                    "{name}'s explanation says \"{word}\": {explanation:?}"
                ));
            }
        }
        if example.trim() != example || example.is_empty() || example.contains(['`', '\t', '…']) {
            wrong.push(format!("{name}: no code to copy in {example:?}"));
        }
    }
    assert_eq!(wrong, [""; 0]);
}
