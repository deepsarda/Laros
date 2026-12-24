//! An `if`, a `match`, a loop, a `return` or JavaScript's `count++` in braces where a value goes, as in
//! `on:click=@{{ if (open) { close() } }}`. Nothing in a map's braces can run, so what was meant is a
//! lambda whose body is that block: `() => { … }` (Language specification → Expressions → Lambdas).
//! It's one error, which writes the lambda. None of these can be read as an entry with something
//! missing, so nothing is said of a key, of a `:` or of an `else`.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::statements_in_an_arguments_braces::PLACES;
use crate::advice::{Slip, misleads};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for a value that nothing says is a function's. An assignment there may be a field
/// with a `=` for its `:`, and none of the statements below can be one.
const VALUES: [(Entry, &str); 9] = [
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "Handler h = §\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = (§)\ny = 2\n"),
    (Entry::Body, "x = [§, 1]\ny = 2\n"),
    (Entry::Body, "x = Todo { done: §, id: 1 }\ny = 2\n"),
    (Entry::Body, "x = { \"k\": § }\ny = 2\n"),
    (Entry::Content, "<Card pick=@{§} />\n<i>z</i>\n"),
    (
        Entry::File,
        "function Handler f() {\n  return §\n}\nrecord R { string s }\n",
    ),
];

/// A statement that starts with a word of its own.
const STATEMENTS: [&str; 15] = [
    "if (a) { b() }",
    "if (a) { n = 1 }",
    "if (a) { b() } else { c() }",
    "if (a) { b() } else if (c) { d() }",
    "for (Todo t of ts) { b(t) }",
    "for (number i of List.range(0, 3)) { b(i: i) }",
    "while (a) { b() }",
    "while (a) { if (b) { break } }",
    "for (Todo t of ts) { if (t.done) { continue }; b(t) }",
    "match (a) { _ => b() }",
    "match (a) { A => b(); B(n) => { c(n) } }",
    "return",
    "return 1",
    "return save(id: 1)",
    "return { \"a\": 1 }",
];

/// What may stand after the first statement, with its `;`.
const BELOW: [&str; 5] = [
    "",
    "; save()",
    "; n = 1",
    "; if (d) { e() }; return",
    "; number n = 1; save(n)",
];

pub(super) fn every_place() -> impl Iterator<Item = (Entry, &'static str)> {
    PLACES.into_iter().chain(VALUES)
}

/// The error at the `word` that a statement starts with, at `start`: no entry of a map does.
pub(super) fn no_map_entry(start: usize, word: &str, lambda: &str) -> Diag {
    diag(
        Code::S020,
        start..start + word.len(),
        word,
        &format!("expected a map entry, found `{word}`"),
        &format!("Write `{lambda}` instead."),
    )
}

/// The word that `statement` starts with.
fn word_of(statement: &str) -> &str {
    let end = statement.find(|c: char| !c.is_ascii_alphabetic());
    &statement[..end.unwrap_or(statement.len())]
}

/// The error at `found`, which starts at `start`: what stands after a call, where an entry would have
/// its `:`.
fn no_entry(start: usize, found: &str, lambda: &str) -> Diag {
    diag(
        Code::S020,
        start..start + found.len(),
        found,
        &format!("expected `:`, found `{found}`"),
        &format!("Write `{lambda}` instead."),
    )
}

#[test]
fn a_statement_in_a_values_braces_is_one_error_that_writes_a_lambda() {
    let mut wrong = Vec::new();
    for place in every_place() {
        for first in STATEMENTS {
            for below in BELOW {
                let written = format!("{{ {first}{below} }}");
                let lambda = format!("() => {written}");
                wrong.extend(misleads(place, Slip::whole(&written, &lambda), |start| {
                    no_map_entry(start + "{ ".len(), word_of(first), &lambda)
                }));
            }
        }
    }
    let all = every_place().count() * STATEMENTS.len() * BELOW.len();
    assert_none(&wrong, all);
}

/// A call or an assignment may stand first, where a function is wanted, and the lambda holds all of
/// them.
#[test]
fn a_statement_below_a_call_in_an_arguments_braces_is_part_of_the_one_error() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for second in STATEMENTS {
            let written = format!("{{ save(); {second} }}");
            let lambda = format!("() => {written}");
            wrong.extend(misleads(place, Slip::whole(&written, &lambda), |start| {
                no_entry(start + "{ save()".len(), ";", &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * STATEMENTS.len());
}

/// Over lines the block stays as it was written, so the advice leaves it out.
#[test]
fn statements_over_lines_in_a_values_braces_are_one_error_that_writes_a_lambda() {
    let mut wrong = Vec::new();
    // The braces, and the same block on one line.
    let blocks = [
        (
            "{\n    if (a) {\n      b()\n    }\n  }",
            "{ if (a) { b() } }",
        ),
        (
            "{\n    for (Todo t of ts) {\n      b(t)\n    }\n    return\n  }",
            "{ for (Todo t of ts) { b(t) }; return }",
        ),
        (
            "{\n    if (a) {\n      b()\n    } else {\n      c()\n    }\n    save()\n  }",
            "{ if (a) { b() } else { c() }; save() }",
        ),
        (
            "{\n    while (a) { b() }\n    n = 1\n  }",
            "{ while (a) { b() }; n = 1 }",
        ),
        (
            "{\n    match (a) {\n      A => b()\n      _ => c()\n    }\n  }",
            "{ match (a) { A => b(); _ => c() } }",
        ),
        ("{\n    return save(1)\n  }", "{ return save(1) }"),
    ];
    for place in every_place() {
        for (written, block) in blocks {
            let first = written[1..].trim_start();
            let at = written.len() - first.len();
            let followed = format!("() => {block}");
            let slip = Slip {
                written,
                shown: "() => { … }",
                followed: &followed,
            };
            wrong.extend(misleads(place, slip, |start| {
                no_map_entry(start + at, word_of(first), "() => { … }")
            }));
        }
    }
    assert_none(&wrong, every_place().count() * blocks.len());
}

/// `++` and `--` with what they count, which stands before them, and the statement that Laros has.
const COUNTS: [(&str, &str, &str); 5] = [
    ("count", "++", "count += 1"),
    ("count", "--", "count -= 1"),
    ("a.n", "++", "a.n += 1"),
    ("a[0]", "--", "a[0] -= 1"),
    ("cart.items[i].n", "++", "cart.items[i].n += 1"),
];

/// The error at `op`, which starts at `start`.
pub(super) fn no_such_operator(start: usize, op: &str, lambda: &str) -> Diag {
    let what = if op == "++" { "increment" } else { "decrement" };
    diag(
        Code::S055,
        start..start + op.len(),
        op,
        &format!("`{op}` is JavaScript's, and Laros has no {what}"),
        &format!("Write `{lambda}` instead."),
    )
}

/// The advice for the operator alone would lead to the error of an assignment in braces, and a lambda
/// that keeps the operator would lead to the operator's. So the lambda has it written right.
#[test]
fn a_count_in_a_values_braces_is_one_error_that_writes_a_lambda_with_an_assignment() {
    let mut wrong = Vec::new();
    for place in every_place() {
        for (target, op, right) in COUNTS {
            for (before, after) in [("", ""), ("", "; save()"), ("save(); ", "")] {
                let written = format!("{{ {before}{target}{op}{after} }}");
                let lambda = format!("() => {{ {before}{right}{after} }}");
                wrong.extend(misleads(place, Slip::whole(&written, &lambda), |start| {
                    let at = start + "{ ".len() + before.len() + target.len();
                    no_such_operator(at, op, &lambda)
                }));
            }
        }
    }
    assert_none(&wrong, every_place().count() * COUNTS.len() * 3);
}

/// The error at `word`, a statement of JavaScript's that starts at `start`. What Laros has for it is a
/// statement too, which the same braces couldn't hold either, so the advice has its lambda.
fn no_such_word(start: usize, word: &str, right: &str) -> Diag {
    diag(
        Code::S159,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write `() => {{ {right} }}` instead."),
    )
}

/// An object that another language makes to throw it is a `…`: Laros throws none.
#[test]
fn a_throw_or_a_try_in_a_values_braces_is_one_error_at_the_word() {
    let mut wrong = Vec::new();
    let by_result = "match (…) { Ok(value) => …; Err(error) => … }";
    let rows = [
        ("throw", "{ throw e }", "return Err(e)"),
        ("throw", "{ throw \"a: b\" }", "return Err(\"a: b\")"),
        ("throw", "{ throw new Error(\"a\") }", "return Err(…)"),
        ("throw", "{ throw Error(\"a\") }", "return Err(…)"),
        (
            "throw",
            "{ throw new HttpError(404, \"a: b\") }",
            "return Err(…)",
        ),
        ("try", "{ try { a() } catch (e) { b(e) } }", by_result),
        ("try", "{ try { a() } catch { b() } }", by_result),
        (
            "try",
            "{\n    try {\n      a()\n    } catch (e) {\n      b(e)\n    }\n  }",
            by_result,
        ),
    ];
    for place in every_place() {
        for (word, written, right) in rows {
            let at = written.find(word).expect("the word");
            wrong.extend(differs(place, written, "() => { a() }", |start| {
                no_such_word(start + at, word, right)
            }));
        }
    }
    assert_none(&wrong, every_place().count() * rows.len());
}

/// The error at `word`, a `break` or a `continue` that starts at `start`. The advice is that of any with
/// no loop around it.
fn no_loop_around(start: usize, word: &str) -> Diag {
    diag(
        Code::S020,
        start..start + word.len(),
        word,
        &format!("expected a map entry, found `{word}`"),
        &format!("Return from the function, or move the {word} into the loop."),
    )
}

/// A `break` with no loop around it in its function is an error, and the edge of a lambda is a
/// function's (Statements → break and continue). So `() => { break }` would only lead to that error,
/// also where the call stands in a loop, and the advice is never that lambda.
#[test]
fn a_break_alone_in_a_values_braces_is_one_error_that_writes_no_lambda() {
    let mut wrong = Vec::new();
    let in_a_loop = [
        (Entry::Body, "for (Todo t of ts) { g(§) }\ny = 2\n"),
        (Entry::Body, "while (a) {\n  t.each(§)\n}\ny = 2\n"),
    ];
    for place in every_place().chain(in_a_loop) {
        for word in ["break", "continue"] {
            let written = format!("{{ {word} }}");
            wrong.extend(differs(place, &written, "() => { return }", |start| {
                no_loop_around(start + "{ ".len(), word)
            }));
        }
    }
    let all = (every_place().count() + in_a_loop.len()) * 2;
    assert_none(&wrong, all);
}

/// The same for one that stands further on in the braces, or in a block there that's no loop's. A
/// lambda around them would only lead to its error.
#[test]
fn a_break_with_no_loop_around_it_in_a_values_braces_is_the_one_error() {
    let mut wrong = Vec::new();
    // `¦` stands for the word.
    let blocks = [
        "{ save(); ¦ }",
        "{ save(); ¦; b() }",
        "{ if (a) { ¦ } }",
        "{ if (a) { b() } else { ¦ }; save() }",
        "{ match (a) { A => b(); _ => { ¦ } } }",
        "{ while (a) { b() }; ¦ }",
        "{ for (Todo t of ts) { ¦ }; if (a) { ¦ } }",
        "{\n    save()\n    ¦\n  }",
    ];
    for place in every_place() {
        for marked in blocks {
            for word in ["break", "continue"] {
                let at = marked.rfind('¦').expect("the word's place");
                let at = at + marked[..at].matches('¦').count() * (word.len() - '¦'.len_utf8());
                let written = marked.replace('¦', word);
                wrong.extend(differs(place, &written, "() => { return }", |start| {
                    no_loop_around(start + at, word)
                }));
            }
        }
    }
    assert_none(&wrong, every_place().count() * blocks.len() * 2);
}

#[test]
fn the_tree_of_statements_in_a_values_braces_has_them_in_a_lambda() {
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
    let after = |text: &str| at(input, text, 0).end;
    let checked = assert_parse(
        "statements_that_start_with_a_word_in_a_values_braces",
        Entry::File,
        input,
        &[
            no_map_entry(after("@{{ "), "if", "() => { if (count > 3) { stop() } }"),
            no_such_operator(after("{{ count"), "++", "() => { count += 1 }"),
            no_map_entry(
                after("each({ "),
                "for",
                "() => { for (Tag t of tags) { save(t) }; return }",
            ),
            no_map_entry(after("h = { "), "while", "() => { while (a) { b() } }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 0);
}

/// An `if` with both its values may be a map's key, a word may start with a keyword, and the braces
/// after a `=>`, a condition or an `else` are a block's.
#[test]
fn such_words_and_statements_have_no_error_where_they_belong() {
    let input = concat!(
        "x = { if (a) b else c: 1 }\n",
        "g({ if (a) b else c: 1, d: 2 })\n",
        "g({ if (a) { 1 } else { 2 }: 1 })\n",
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
    diag(
        Code::S095,
        start..start + word.len(),
        word,
        &format!("`{word}` is a keyword of the language, so it can't be a name"),
        "Choose another name.",
    )
}

/// "A field whose name is a reserved word is written quoted" (Expressions → Literals), so one as it is
/// is an error. With a `:` after it, it's meant as a name all the same, and never as a statement.
#[test]
fn a_keyword_with_a_colon_after_it_is_a_name_and_no_statement() {
    for word in ["if", "for", "while", "return", "match", "break", "continue"] {
        for braces in [
            format!("{{ {word}: 1 }}"),
            format!("{{ {word}: \"a\", b: 2 }}"),
            format!("{{ b: 2, {word}: 1 }}"),
        ] {
            for text in ["g(§)\ny = 2\n", "x = §\ny = 2\n", "x = Todo §\ny = 2\n"] {
                let input = text.replace('§', &braces);
                let checked = check(Entry::Body, &input);
                let expected = no_name(at(&input, word, 0).start, word);
                assert_eq!(checked.diags, [expected], "{input:?}");
                assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 0, "{input:?}");
            }
        }
    }
}
