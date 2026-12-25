//! A `switch`, a `loop`, an `unless` and the other statements of Language specification → Statements →
//! Statements of other languages in braces where a value goes, as in `g({ switch (a) { … } })`. "Where one
//! starts a statement in its own language's form, it's one compile error, and what the statement holds
//! adds none." What Laros has for it is a statement too, which a map's braces couldn't hold either, so
//! the advice has the lambda around it: "what the advice writes has to compile" (Declarations → The
//! order of parts). None of these words is a keyword, so each may still name a field.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S006, S159},
};
use laros_syntax::SyntaxKind;

use super::names_that_stand_for_their_fields::no_colon;
use super::statements_in_a_values_braces::{every_place, no_map_entry};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A statement of another language, and what Laros has for it.
const STATEMENTS: [(&str, &str, &str); 6] = [
    (
        "switch",
        "switch (a) { case 1: b(); break; default: c() }",
        "match (a) { … }",
    ),
    ("unless", "unless (a) { b() }", "if (!a) { … }"),
    ("until", "until (a) { b() }", "while (!a) { … }"),
    ("loop", "loop { b(); break }", "while (true) { … }"),
    (
        "foreach",
        "foreach (Todo t of ts) { b(t) }",
        "for (Todo t of ts) { … }",
    ),
    (
        "try",
        "try { a() } catch (e) { b(e) }",
        "match (…) { Ok(value) => …; Err(error) => … }",
    ),
];

fn no_such_word(start: usize, word: &str, right: &str) -> Diag {
    diag(
        S159 {
            word,
            fix: NoteId::WriteInstead.with([right]),
        },
        start..start + word.len(),
        word,
    )
}

/// With another statement below it, the lambda says that there's more.
#[test]
fn a_statement_of_another_language_in_braces_is_one_error_that_writes_a_lambda() {
    let mut wrong = Vec::new();
    for place in every_place() {
        for (word, statement, right) in STATEMENTS {
            for (below, more) in [("", ""), ("; save()", "; …")] {
                let written = format!("{{ {statement}{below} }}");
                let lambda = format!("() => {{ {right}{more} }}");
                wrong.extend(differs(place, &written, "() => { save() }", |start| {
                    no_such_word(start + "{ ".len(), word, &lambda)
                }));
            }
        }
        let lambda = "() => { return Err(e); … }";
        wrong.extend(differs(
            place,
            "{ throw e; save() }",
            "() => { save() }",
            |start| no_such_word(start + "{ ".len(), "throw", lambda),
        ));
    }
    let all = every_place().count() * (STATEMENTS.len() * 2 + 1);
    assert_none(&wrong, all);
}

#[test]
fn the_tree_of_statements_of_other_languages_in_a_calls_braces() {
    let input = concat!(
        "function void f() {\n",
        "  g({ switch (a) { case 1: b() } })\n",
        "  g(1, { unless (a) { b() }; c() })\n",
        "  save(d)\n",
        "}\n",
        "record R { string s }\n",
    );
    let word = |word: &str, right: &str| no_such_word(at(input, word, 0).start, word, right);
    let checked = assert_parse(
        "statements_of_other_languages_in_a_calls_braces",
        Entry::File,
        input,
        &[
            word("switch", "() => { match (a) { … } }"),
            word("unless", "() => { if (!a) { … }; … }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// "These words aren't keywords", and a `:` after one says that it's a name here.
#[test]
fn such_a_word_with_a_colon_after_it_is_a_name() {
    let input = concat!(
        "g({ try: 1, loop: 2, do: 3, throw: 4, switch: 5, unless: 6, until: 7, foreach: 8 })\n",
        "x = Todo { try: 1, loop: 2 }\n",
        "x = { throw: throw }\n",
    );
    let checked = assert_parse(
        "names_that_are_words_of_other_languages",
        Entry::Body,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 0);
}

/// Alone, one is a name that stands for its field, as any other is.
#[test]
fn such_a_word_alone_in_braces_stands_for_its_field() {
    let input = "g({ loop, do })\ny = 2\n";
    let start = at(input, "loop", 0).start;
    let expected = no_colon(start, "loop", ",", "{ loop: loop, do: do }");
    assert_eq!(check(Entry::Body, input).diags, [expected]);
}

/// Text in JavaScript's quotes has an error of its own, which `laros fix` mends. The lambda has it in
/// Laros's quotes already, so whoever writes it has nothing left to mend.
#[test]
fn a_text_in_other_quotes_in_the_braces_is_an_error_beside_theirs() {
    let mut wrong = Vec::new();
    let rows = [
        ("return", "{ return §'a' }", "'a'", "() => { return \"a\" }"),
        (
            "if",
            "{ if (a) { b(§'a') } }",
            "'a'",
            "() => { if (a) { b(\"a\") } }",
        ),
        ("return", "{ return §`a` }", "`a`", "() => { return \"a\" }"),
    ];
    for (entry, text) in every_place() {
        let start = text.find('§').expect("a place");
        for (word, written, quoted, lambda) in rows {
            let quotes = if quoted.starts_with('`') {
                Arg::from(NoteId::Backticks)
            } else {
                Arg::from(NoteId::SingleQuotes)
            };
            // On a line of its own, the text's error shows too. The advice shows no block over lines.
            for (line_break, right) in [("", lambda), ("\n  ", "() => { … }")] {
                let written = written.replace('§', line_break);
                let input = text.replace('§', &written);
                let quote = start + written.find(quoted).expect("the text");
                let mut expected = vec![no_map_entry(start + "{ ".len(), word, right)];
                if !line_break.is_empty() {
                    let text = diag(
                        S006 {
                            found: quoted,
                            words: quotes.clone(),
                            right: "\"a\"",
                        },
                        quote..quote + quoted.len(),
                        quoted,
                    );
                    expected.push(text.safe("\"a\""));
                }
                let checked = check(entry, &input);
                if checked.diags != expected {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
            assert_eq!(check(entry, &text.replace('§', lambda)).diags, []);
        }
    }
    assert_none(&wrong, 2 * every_place().count() * rows.len());
}
