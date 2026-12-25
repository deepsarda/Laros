//! `@iff (a) { … }`, `@fro (…) { … }` and `@mtach (a) { … }` in code. In markup "`@iff (a) {` gets
//! 'Did you mean `@if`?'" (Language specification → Markup → Modes → Back to code with @, rule 3).
//! In code `if`, `for` and `match` take no `@` (rule 6), so the one error there names the keyword
//! alone, and what follows it reads as it does after the keyword.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S159},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at `word`, with its `@`, which starts at `start`.
fn misspelled(start: usize, word: &str, keyword: &str) -> Diag {
    diag(
        S159 {
            word,
            fix: NoteId::DidYouMeanTheKeyword.with([keyword]),
        },
        start..start + word.len(),
        word,
    )
}

/// A keyword, its misspellings, and what follows it.
const ROWS: [(&str, &[&str], &[&str]); 3] = [
    (
        "if",
        &["@iff", "@fi", "@iif", "@If", "@IF"],
        &[
            "(a) { b() }",
            "(a && b()) {\n    c()\n  } else { d() }",
            "(a) { b() } else if (c) { d() }",
        ],
    ),
    (
        "for",
        &["@fro", "@foor", "@ofr", "@For"],
        &["(Todo t of l) { b(t) }", "(Todo t of l; key t.id) { b(t) }"],
    ),
    (
        "match",
        &["@mtach", "@macth", "@mathc", "@matc", "@Match"],
        &[
            "(a) { 1 => b(); _ => c() }",
            "(a) {\n    B(c) => c\n    _ => 1\n  }",
        ],
    ),
];

const PLACES: [(Entry, &str); 6] = [
    (Entry::Body, "§\nz = 1\n"),
    (Entry::Body, "a()\n\n§\nz = 1\n"),
    (Entry::Body, "if (a) {\n  §\n}\nz = 1\n"),
    (Entry::Body, "f(() => {\n  a()\n  §\n}, 1)\nz = 1\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component C() {\n  §\n  <p>x</p>\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_misspelled_keyword_with_an_at_in_code_is_one_error_that_names_it_with_none() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (keyword, words, lines) in ROWS {
        for line in lines {
            for (entry, text) in PLACES {
                let text = text.replace('§', &format!("§ {line}"));
                for word in words {
                    all += 1;
                    wrong.extend(differs((entry, &text), word, keyword, |start| {
                        misspelled(start, word, keyword)
                    }));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// `@catch` belongs in a `<Boundary>`, and one that's misspelled is as near to it as to `match`. So is
/// `@watch`, a word of its own. Each is read as an attribute, which stands before a declaration.
#[test]
fn a_word_with_an_at_that_is_as_near_to_catch_is_told_no_match() {
    for word in ["@watch", "@patch", "@atch", "@catc", "@ctach"] {
        let input = format!("{word} (a) {{ b() }}\nz = 1\n");
        let expected = [diag(
            S020 {
                expected: NoteId::AType,
                found: NoteId::Quoted.with(["{"]),
                fix: NoteId::AddHere.with([NoteId::AType]),
            },
            at(&input, " {", 0).start..at(&input, " {", 0).start,
            "",
        )];
        assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
    }
}

#[test]
fn the_trees_of_misspelled_keywords_with_an_at_in_code() {
    let input = concat!(
        "@iff (a) { b() } else { c() }\n",
        "@fro (Todo t of l) { b(t) }\n",
        "@mtach (a) { 1 => b(); _ => c() }\n",
        "z = 1\n",
    );
    let error = |word: &str, keyword| misspelled(at(input, word, 0).start, word, keyword);
    let checked = assert_parse(
        "misspelled_at_keywords_in_code",
        Entry::Body,
        input,
        &[
            error("@iff", "if"),
            error("@fro", "for"),
            error("@mtach", "match"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::MATCH_EXPR), 1);
    assert_eq!(checked.root().children().count(), 4);
}
