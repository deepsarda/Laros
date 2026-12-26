//! A piece that's missing in the middle of a line, with code behind it that's right: in an `@{ }` of a
//! string, of an attribute and of page text, in a header, a call, a list and an arm. It's one error right
//! behind the last token before it (docs/errors.md → What an error looks like), and "everything around
//! it" stays as it is (Compiler → 10. The front end → The parser → Recovery).

use laros_diagnostics::messages::S006;
use laros_diagnostics::{Message, NoteId};

use super::said;
use super::{Fix, assert_all_right, wrong_errors, wrong_in};
use crate::Entry;

/// Code that lacks something at its end, the same code without the mistake, what the error says, and what
/// `laros fix` makes of it.
type Cut = (&'static str, &'static str, Message, Fix<'static>);

/// Values that lack something whatever closes behind them.
fn values_that_break_off() -> Vec<Cut> {
    vec![
        ("a.«»", "a.b", said::after_a_dot("`a`"), Fix::To("a")),
        ("a.b.«»", "a.b.c", said::after_a_dot("`b`"), Fix::To("a.b")),
        ("a?.«»", "a?.b", said::after_a_dot("`a`"), Fix::To("a")),
        (
            "f(a).«»",
            "f(a).b",
            said::after_a_dot("this value"),
            Fix::To("f(a)"),
        ),
        ("a +«»", "a + b", said::value("+"), Fix::To("a")),
        ("a &&«»", "a && b", said::value("&&"), Fix::To("a")),
        ("a ??«»", "a ?? b", said::value("??"), Fix::To("a")),
        ("a ==«»", "a == b", said::value("=="), Fix::To("a")),
        ("!«»", "!a", said::value("!"), Fix::No),
        ("a - -«»", "a - -b", said::value("-"), Fix::No),
        ("a is«»", "a is B", said::a_type("is"), Fix::To("a")),
        ("f(b, c:«»)", "f(b, c: d)", said::value(":"), Fix::No),
        (
            "f(b.«», c)",
            "f(b.d, c)",
            said::after_a_dot("`b`"),
            Fix::To("f(b, c)"),
        ),
        ("l[b +«»]", "l[b + c]", said::value("+"), Fix::To("l[b]")),
        (
            "[a, b *«»]",
            "[a, b * c]",
            said::value("*"),
            Fix::To("[a, b]"),
        ),
    ]
}

/// Values with a bracket that isn't closed before what's around them is.
fn values_with_an_open_bracket() -> Vec<Cut> {
    let open = said::never_closed;
    vec![
        ("f«(»a", "f(a)", open("("), Fix::To("f(a)")),
        ("f«(»a,", "f(a,)", open("("), Fix::To("f(a,)")),
        ("f«(»", "f()", open("("), Fix::To("f()")),
        ("a + f«(»b", "a + f(b)", open("("), Fix::To("a + f(b)")),
        ("f(a).g«(»b", "f(a).g(b)", open("("), Fix::To("f(a).g(b)")),
    ]
}

/// Places for a value, whose own end is a word, a brace, a comma or a `;`.
const PLACES: [(Entry, &str); 17] = [
    (Entry::Body, "x = \"hi @{§} there\"\ny = 2\n"),
    (Entry::Body, "x = \"@{§}\"\ny = 2\n"),
    (
        Entry::Body,
        "x = \"\"\"\n  hi @{§} there\n  \"\"\"\ny = 2\n",
    ),
    (Entry::Body, "x = [§]\ny = 2\n"),
    (Entry::Body, "x = { \"a\": § }\ny = 2\n"),
    (Entry::Body, "x = Todo { title: § }\ny = 2\n"),
    (Entry::Body, "x = () => { g(); § }\ny = 2\n"),
    (Entry::Body, "x = if (c) { § } else { 1 }\ny = 2\n"),
    (Entry::Body, "x = <p>@{§}</p>\ny = 2\n"),
    (Entry::Content, "<p>hi @{§} there</p>\n<p>b</p>"),
    (Entry::Content, "<p>@{§}</p>\n<p>b</p>"),
    (Entry::Content, "<p title=@{§}>a</p>\n<p>b</p>"),
    (Entry::Content, "<p title=@{§} class=\"b\">a</p>\n<p>b</p>"),
    (Entry::Content, "<p title=\"hi @{§} there\">a</p>\n<p>b</p>"),
    (Entry::Content, "<img alt=@{§} />\n<p>b</p>"),
    (Entry::Content, "<p on:click=@{() => §}>a</p>\n<p>b</p>"),
    (Entry::Content, "@if (c) { <p>@{§}</p> }\n<p>b</p>"),
];

/// The same in front of a `;`. A bracket that's open there holds what's behind the `;` too.
const PLACES_BEFORE_A_SEMICOLON: [(Entry, &str); 2] = [
    (Entry::Body, "x = match (c) { 1 => §; _ => 2 }\ny = 2\n"),
    (Entry::Body, "save(); § ; y = 2\n"),
];

/// Places whose own end is a `)` or a comma of a call, so a `(` that's open in them takes that.
const PLACES_IN_PARENTHESES: [(Entry, &str); 14] = [
    (Entry::Body, "f(§)\ny = 2\n"),
    (Entry::Body, "f(§, 1)\ny = 2\n"),
    (Entry::Body, "f(1, §)\ny = 2\n"),
    (Entry::Body, "f(1, name: §)\ny = 2\n"),
    (Entry::Body, "x = (§)\ny = 2\n"),
    (Entry::Body, "x = [1, §, 2]\ny = 2\n"),
    (Entry::Body, "x = { \"a\": §, \"b\": 1 }\ny = 2\n"),
    (Entry::Body, "if (§) { g() }\ny = 2\n"),
    (Entry::Body, "if (c) { g() } else if (§) { h() }\ny = 2\n"),
    (Entry::Body, "while (§) { g() }\ny = 2\n"),
    (Entry::Body, "for (number n of §) { g() }\ny = 2\n"),
    (Entry::Body, "x = match (§) { _ => 1 }\ny = 2\n"),
    (Entry::Content, "@if (§) { <p>a</p> }\n<p>b</p>"),
    (Entry::Content, "@match (§) { _ => <p>a</p> }\n<p>b</p>"),
];

#[test]
fn a_value_that_breaks_off_is_one_error_and_the_code_around_it_stays() {
    let places = (PLACES.iter())
        .chain(&PLACES_BEFORE_A_SEMICOLON)
        .chain(&PLACES_IN_PARENTHESES);
    let cuts = values_that_break_off();
    assert_all_right(places.flat_map(|&place| {
        cuts.iter()
            .map(move |(wrong, right, says, fix)| wrong_in(place, (wrong, right), says, *fix))
    }));
}

#[test]
fn a_bracket_left_open_is_one_error_at_it_and_the_code_around_it_stays() {
    let cuts = values_with_an_open_bracket();
    let in_places = PLACES.iter().flat_map(|&place| {
        cuts.iter()
            .map(move |(wrong, right, says, fix)| wrong_in(place, (wrong, right), says, *fix))
    });
    let before_a_semicolon = PLACES_BEFORE_A_SEMICOLON
        .iter()
        .flat_map(|&(entry, place)| {
            cuts.iter().map(move |(wrong, _, says, _)| {
                wrong_errors(entry, &place.replace('§', wrong), says, Fix::Any)
            })
        });
    assert_all_right(in_places.chain(before_a_semicolon));
}

/// Nothing at all where a value goes.
#[test]
fn a_value_thats_missing_whole_is_one_error() {
    let no = Fix::No;
    let value = said::value;
    let body = Entry::Body;
    let page = Entry::Content;
    let nothing = said::nothing_to_insert;
    let cases: Vec<(Entry, &str, Message, Fix)> = vec![
        (
            body,
            "x = \"hi «@{}» there\"\n",
            nothing(),
            Fix::To("x = \"hi there\"\n"),
        ),
        (
            body,
            "x = \"hi «@{ }» there\"\n",
            nothing(),
            Fix::To("x = \"hi there\"\n"),
        ),
        (
            page,
            "<p>hi «@{}» there</p>",
            nothing(),
            Fix::To("<p>hi there</p>"),
        ),
        (
            page,
            "<p title=\"hi «@{}» there\">a</p>",
            nothing(),
            Fix::To("<p title=\"hi there\">a</p>"),
        ),
        (
            page,
            "<p title=«»>a</p>",
            value("="),
            Fix::To("<p title>a</p>"),
        ),
        (page, "<img alt=«» />", value("="), Fix::To("<img alt />")),
        (
            page,
            "<p title=«»\n  class=\"b\">a</p>",
            value("="),
            Fix::To("<p title\n  class=\"b\">a</p>"),
        ),
        (body, "f(a, b:«»)\n", value(":"), no),
        (body, "f(a, b:«», c: 1)\n", value(":"), no),
        (body, "x = { \"a\":«», \"b\": 1 }\n", value(":"), no),
        (body, "x = Todo { a:«» }\n", value(":"), no),
        (body, "x = match (a) { 1 =>«»; _ => 2 }\n", value("=>"), no),
        (
            body,
            "x = match (a) {\n  1 =>«»\n  _ => 2\n}\n",
            value("=>"),
            no,
        ),
        (body, "for (number n of«») { g() }\n", value("of"), no),
        (
            body,
            "if («») { g() }\n",
            said::no_test("if", "if (count > 1)"),
            no,
        ),
        (
            body,
            "while («») { g() }\n",
            said::no_test("while", "while (count > 1)"),
            no,
        ),
        (
            body,
            "x = match («») { _ => 1 }\n",
            said::no_value_to_match(),
            no,
        ),
        (body, "x = if (a)«» else 1\n", said::no_value_of_an_if(), no),
        (
            page,
            "@if («») { <p>a</p> }",
            said::no_test("@if", "@if (count > 1)"),
            no,
        ),
    ];
    assert_all_right(
        cases
            .iter()
            .map(|(entry, text, says, fix)| wrong_errors(*entry, text, says, *fix)),
    );
}

/// `5%` is how others write a percentage, and Laros has `5pct` for that.
#[test]
fn a_percent_sign_behind_a_number_with_nothing_behind_it_may_be_a_percentage() {
    let cases = [
        ("x = 5%«»\n", "5", "x = 5pct\n"),
        ("x = 5%«»", "5", "x = 5pct"),
        (
            "x = 12.5%«» <!-- a note -->\ny = 2\n",
            "12.5",
            "x = 12.5pct <!-- a note -->\ny = 2\n",
        ),
        ("f(5%«», a)\n", "5", "f(5pct, a)\n"),
        ("x = \"@{5%«»}\"\n", "5", "x = \"@{5pct}\"\n"),
    ];
    assert_all_right(cases.map(|(text, digits, fixed)| {
        wrong_errors(Entry::Body, text, &said::percentage(digits), Fix::To(fixed))
    }));
    // Behind a name it's the rest of a division, whose second number is missing.
    let of_a_name = wrong_errors(
        Entry::Body,
        "x = a %«»\n",
        &said::value("%"),
        Fix::To("x = a\n"),
    );
    assert_all_right([of_a_name]);
}

/// A text in backticks has one error, for the backticks, whatever it lacks inside.
#[test]
fn backticks_are_the_one_error_of_a_text_with_a_dollar_sign_and_a_brace_left_open() {
    let cases = [
        "x = «`a ${b`»\ny = 2\n",
        "f(«`a ${b.c`, 1)»\ny = 2\n",
        "x = «`a ${b} ${c`»\ny = 2\n",
    ];
    let says = S006::Quotes {
        words: NoteId::Backticks,
    }
    .into();
    assert_all_right(cases.map(|text| wrong_errors(Entry::Body, text, &says, Fix::No)));
}
