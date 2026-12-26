//! An `if`, a `match`, a loop, a `return` or JavaScript's `count++` in braces where a value goes, as in
//! `on:click=@{{ if (open) { close() } }}`. Nothing in a map's braces can run, so what was meant is a
//! lambda whose body is that block: `() => { … }` (Language specification → Expressions → Lambdas).
//! It's one error at the brace, and the braces are read as that block.

use laros_diagnostics::messages::{S020, S095, S197};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag};

#[test]
fn statements_in_a_values_braces_are_in_a_lambda() {
    let input = concat!(
        "component C() {\n",
        "  mut number count = 0\n",
        "  <button on:click=@{{ if (count > 3) { stop() } }}>x</button>\n",
        "  <button on:click=@{{ count++ }}>y</button>\n",
        "}\n",
        "function void f() {\n",
        "  todos.each({ for (Tag t of tags) { save(t) }; return })\n",
        "  Handler h = { while (a) { b() } }\n",
        "}\n",
        "record R { string s }\n",
    );
    let no_map = |braces: &str| {
        let whole = at(input, braces, 0);
        let brace = whole.start..whole.start + 1;
        diag(S197::StatementsInBraces {}, whole, braces).safe_over(brace, "() => {")
    };
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            no_map("{ if (count > 3) { stop() } }"),
            no_map("{ count++ }"),
            no_map("{ for (Tag t of tags) { save(t) }; return }"),
            no_map("{ while (a) { b() } }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 0);
}

/// An `if` in parentheses may be a map's key, a word may start with a keyword, and the braces
/// after a `=>`, a condition or an `else` are a block's.
#[test]
fn such_words_and_statements_have_no_error_where_they_belong() {
    let input = concat!(
        "x = { (if (a) b else c): 1 }\n",
        "g({ (if (a) b else c): 1, d: 2 })\n",
        "g({ (if (a) { 1 } else { 2 }): 1 })\n",
        "g({ match (a) { _ => b }: 1 })\n",
        "g({ format: 1, returns: 2, iffy: 3, matches: 4, breaks: 5, tryAgain: 6 })\n",
        "x = if (a) { return 1 } else { return 2 }\n",
        "x = match (s) { A => { return 1 }; _ => { if (a) { b() } } }\n",
        "g(() => { if (a) { b() } })\n",
        "g(() => { for (Todo t of ts) { b(t) }; return })\n",
        "g(then: () => { while (a) { b(); break } })\n",
        "g(() => { match (a) { _ => b() } })\n",
    );
    let checked = assert_parse(
        "ifs_as_keys_and_statements_in_blocks",
        Entry::Body,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 1);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 4);
}

/// The error at `word`, a keyword in the place of a name, which starts at `start`.
fn no_name(start: usize, word: &str) -> Diag {
    diag(S095 { name: word }, start..start + word.len(), word)
}

/// "As a map's key, such a word stands in quotes" (Lexical structure → Keywords → Reserved keywords), so
/// without them it's an error, whose quick fix writes them. A record's field has to have another name. With a
/// `:` after it, the word is meant as a name all the same, and never as a statement.
#[test]
fn a_keyword_with_a_colon_after_it_is_a_name_and_no_statement() {
    for word in [
        "if", "for", "while", "return", "match", "break", "continue", "function",
    ] {
        let quoted = format!("\"{word}\"");
        for braces in [
            format!("{{ {word}: 1 }}"),
            format!("{{ {word}: \"a\", b: 2 }}"),
            format!("{{ b: 2, {word}: 1 }}"),
        ] {
            for text in ["g(§)\ny = 2\n", "x = §\ny = 2\n", "x = Todo §\ny = 2\n"] {
                let input = text.replace('§', &braces);
                let checked = check(Entry::Body, &input);
                let key = at(&input, word, 0);
                let expected = if text.contains("Todo") {
                    no_name(key.start, word)
                } else {
                    let right = quoted.as_str();
                    diag(S020::Instead { right, wrong: word }, key, word).safe(right)
                };
                assert_eq!(checked.diags, [expected], "{input:?}");
                assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 0, "{input:?}");
            }
        }
    }
}
