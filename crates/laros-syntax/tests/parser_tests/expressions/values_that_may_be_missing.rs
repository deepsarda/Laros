//! An `if` without its `else` and a `for`, where a value is needed. "`if` used as a value needs `else`"
//! (Language specification → Expressions → if and match as values, rule 1), and a `for` has no value. What
//! the reader most likely meant depends on the place: behind the arrow of a lambda it's a statement, in
//! page text it's an `@if`, and anywhere else a value is missing. So each place has a message of its own.

use laros_diagnostics::{Message, messages::S094};

use crate::{Diag, Entry, at, check, diag};

/// The error `says` at the `nth` time that `word` stands in `input`.
fn at_word(says: impl Into<Message>, input: &str, word: &str, nth: usize) -> Diag {
    diag(says, at(input, word, nth), word)
}

/// Asserts that `input` has only the error `expected`.
#[track_caller]
fn assert_only(entry: Entry, input: &str, expected: &Diag) {
    let checked = check(entry, input);
    assert_eq!(checked.diags, std::slice::from_ref(expected), "{input:?}");
    assert_eq!(checked.found, checked.diags, "{input:?}");
}

#[test]
fn an_if_without_its_else_is_one_error_where_a_value_is_needed() {
    for (entry, input, nth) in [
        (Entry::Body, "x = if (a) 1\ny = 2\n", 0),
        (Entry::Body, "x = if (a) { 1 }\ny = 2\n", 0),
        (Entry::Body, "x = if (a) { f()\n  1 }\ny = 2\n", 0),
        (Entry::Body, "string x = if (a) \"b\"\ny = 2\n", 0),
        // Whether `null` fits is known with the types, so there's no quick fix here either.
        (Entry::Body, "string? x = if (a) \"b\"\ny = 2\n", 0),
        (
            Entry::Body,
            "mut User? x = if (a) b else if (c) { d }\ny = 2\n",
            1,
        ),
        (Entry::Body, "x = 1 + if (a) 1\ny = 2\n", 0),
        (Entry::Body, "f(1, if (a) 1)\ny = 2\n", 0),
        (Entry::Body, "f(b: if (a) 1, c: 2)\ny = 2\n", 0),
        (Entry::Body, "x = [if (a) 1, 2]\ny = 2\n", 0),
        (Entry::Body, "x = { \"b\": if (a) 1, \"c\": 2 }\ny = 2\n", 0),
        (Entry::Body, "x = R { b: if (a) 1 }\ny = 2\n", 0),
        (Entry::Body, "x = \"b @{if (a) 1} c\"\ny = 2\n", 0),
        // The last one of a chain is the one without an `else`.
        (Entry::Body, "x = if (a) 1 else if (b) 2\ny = 2\n", 1),
        (Entry::Body, "x = if (a) (if (b) 1) else 2\ny = 2\n", 1),
        (
            Entry::File,
            "function string f(boolean a) {\n  return if (a) \"b\"\n}\n",
            0,
        ),
        (Entry::File, "number x = if (a) 1\nnumber y = 2\n", 0),
        (
            Entry::File,
            "record R { number b = if (a) 1; number c }\n",
            1,
        ),
        // In an attribute there's no `@if`.
        (Entry::Content, "<p title=@{if (a) \"b\"}>c</p>", 0),
        (Entry::Content, "<p class=\"b @{if (a) \"c\"} d\">e</p>", 0),
    ] {
        // A `record` has no `if` in its name, so this counts only the words.
        let nth = if input.starts_with("record") { 0 } else { nth };
        assert_only(entry, input, &at_word(S094::If {}, input, "if", nth));
    }
}

/// `input` as the quick fix of `error` leaves it, which isn't a safe one: the message has several meanings.
#[track_caller]
fn mended(input: &str, error: &Diag) -> String {
    let written = error
        .not_safe
        .as_deref()
        .expect("a quick fix, not a safe one");
    let mut text = input.to_owned();
    text.replace_range(error.over.clone().unwrap_or(error.at.clone()), written);
    text
}

#[test]
fn an_if_without_its_else_behind_a_lambdas_arrow_is_mended_with_braces() {
    for (entry, place) in [
        (Entry::Body, "f = §\ny = 2\n"),
        (Entry::Body, "l.forEach(§)\ny = 2\n"),
        (Entry::Body, "f(a: §, b: 1)\ny = 2\n"),
        (Entry::Content, "<button on:click=@{§}>a</button>"),
    ] {
        for (lambda, right) in [
            ("() => if (a) { g() }", "() => { if (a) { g() } }"),
            (
                "(number n) => if (n > 1) { g(n) }",
                "(number n) => { if (n > 1) { g(n) } }",
            ),
            (
                "() => if (a) { g() } else if (b) { h() }",
                "() => { if (a) { g() } else if (b) { h() } }",
            ),
            (
                "() => if (a) {\n  g()\n  h()\n}",
                "() => { if (a) {\n  g()\n  h()\n} }",
            ),
        ] {
            let input = place.replace('§', lambda);
            let checked = check(entry, &input);
            let [error] = &checked.diags[..] else {
                panic!("one error is wanted: {input:?}\n{:?}", checked.diags);
            };
            assert_eq!(checked.found, checked.diags, "{input:?}");
            let nth = lambda.matches("if").count() - 1;
            let bare = Diag {
                not_safe: None,
                over: None,
                ..error.clone()
            };
            assert_eq!(
                bare,
                at_word(S094::IfInALambda {}, &input, "if", nth),
                "{input:?}"
            );
            let right = place.replace('§', right);
            assert_eq!(mended(&input, error), right, "{input:?}");
            assert_eq!(check(entry, &right).found, [], "{right:?}");
        }
    }
}

#[test]
fn an_if_without_its_else_in_page_text_is_one_error_that_shows_the_if_of_a_page() {
    for input in [
        "<p>@{if (a) \"b\"}</p>",
        "<p>c @{if (a) \"b\"} d</p>",
        "<p>@{ if (a) { \"b\" } }</p>",
        "<p>@{if (a) <b>c</b>}</p>",
        "<ul>\n  <li>c</li>\n  @{if (a) <li>b</li>}\n</ul>",
    ] {
        let expected = at_word(S094::IfInPageText {}, input, "if", 0);
        assert_only(Entry::Content, input, &expected);
    }
    let chain = "<p>@{if (a) \"b\" else if (c) \"d\"}</p>";
    let expected = at_word(S094::IfInPageText {}, chain, "if", 1);
    assert_only(Entry::Content, chain, &expected);
}

/// A loop where a value goes, behind a `=` and a `return`.
#[test]
fn a_for_where_a_value_goes_is_one_error_at_the_for() {
    for (entry, input) in [
        (Entry::Body, "x = for (Todo t of ts) { f(t) }\ny = 2\n"),
        (Entry::Body, "x = for (Todo t of ts) {\n  f(t)\n}\ny = 2\n"),
        (Entry::Body, "return for (Todo t of ts) { f(t) }\n"),
        (
            Entry::File,
            "List<string> l = for (Todo t of ts) { t.title }\nrecord R { string s }\n",
        ),
    ] {
        assert_only(entry, input, &at_word(S094::Loop {}, input, "for", 0));
    }
}

#[test]
fn an_if_with_its_else_and_one_that_gives_no_value_are_correct() {
    for (entry, input) in [
        (
            Entry::Body,
            "x = if (a) 1 else 2\nf(if (a) 1 else if (b) 2 else 3)\n",
        ),
        (Entry::Body, "x = if (a) { f()\n  1 } else { 2 }\n"),
        (Entry::Body, "string? x = if (a) \"b\" else null\n"),
        (
            Entry::Body,
            "if (a) { g() }\nfor (Todo t of ts) { if (t.done) { g(t) } }\n",
        ),
        (
            Entry::Body,
            "f = () => { if (a) { g() } }\nf = () => { for (Todo t of ts) { g(t) } }\n",
        ),
        (
            Entry::Content,
            "<p>@{if (a) \"b\" else \"c\"} @if (a) { <b>d</b> }</p>",
        ),
        (Entry::Content, "<p>if it rains, for a day</p>"),
    ] {
        assert_eq!(check(entry, input).found, [], "{input:?}");
    }
}
