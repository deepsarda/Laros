//! A comma, a `:`, an arrow, a bracket or a word that's missing between two things that are both right:
//! one error behind the first, and `laros fix` writes the sign. "Something missing is marked right behind
//! the last token before it … Never at the next token, which may stand on another line and be right"
//! (docs/errors.md → What an error looks like).

use super::said;
use super::said::Place::{After, AfterThisText, Here};
use super::{Fix, assert_all_right, wrong_errors, wrong_in};
use crate::{Entry, check};

#[test]
fn a_comma_missing_between_two_items_is_marked_behind_the_first() {
    let cases = [
        (
            Entry::Body,
            "x = [\"tea\"«» \"milk\"]\n",
            AfterThisText,
            "x = [\"tea\", \"milk\"]\n",
        ),
        (Entry::Body, "x = [a«» b]\n", After("a"), "x = [a, b]\n"),
        (
            Entry::Body,
            "x = [a, b.c«» d]\n",
            After("c"),
            "x = [a, b.c, d]\n",
        ),
        (Entry::Body, "x = [1«» 2]\n", After("1"), "x = [1, 2]\n"),
        (
            Entry::Body,
            "x = [true«» false]\n",
            After("true"),
            "x = [true, false]\n",
        ),
        (Entry::Body, "x = [f(a)«» b]\n", Here, "x = [f(a), b]\n"),
        (Entry::Body, "f(a«» b)\n", After("a"), "f(a, b)\n"),
        (
            Entry::Body,
            "f(a«» name: 1)\n",
            After("a"),
            "f(a, name: 1)\n",
        ),
        (
            Entry::Body,
            "f(\"hi\"«» name: 1)\n",
            AfterThisText,
            "f(\"hi\", name: 1)\n",
        ),
        (
            Entry::Body,
            "f(a: 1«» b: 2)\n",
            After("1"),
            "f(a: 1, b: 2)\n",
        ),
        (
            Entry::Body,
            "x = { \"a\": 1«» \"b\": 2 }\n",
            After("1"),
            "x = { \"a\": 1, \"b\": 2 }\n",
        ),
        (
            Entry::Body,
            "x = \"@{f(a«» b)}\"\n",
            After("a"),
            "x = \"@{f(a, b)}\"\n",
        ),
        (
            Entry::Content,
            "<p title=@{f(a«» b)}>a</p>",
            After("a"),
            "<p title=@{f(a, b)}>a</p>",
        ),
        (
            Entry::File,
            "function void f(number a«» number b) { }\n",
            After("a"),
            "function void f(number a, number b) { }\n",
        ),
        (
            Entry::File,
            "function void f(number a = 1«» number b = 2) { }\n",
            After("1"),
            "function void f(number a = 1, number b = 2) { }\n",
        ),
        (
            Entry::File,
            "Map<string«» number> x = {}\n",
            After("string"),
            "Map<string, number> x = {}\n",
        ),
        (
            Entry::File,
            "import { a«» b } from \"~/a\"\n",
            After("a"),
            "import { a, b } from \"~/a\"\n",
        ),
    ];
    assert_all_right(cases.map(|(entry, text, place, fixed)| {
        wrong_errors(entry, text, &said::a_comma(place), Fix::To(fixed))
    }));
}

/// A line break separates no items of such a list. What stands between the two may be an empty line or a
/// comment.
#[test]
fn a_comma_missing_at_a_lines_end_is_marked_on_that_line() {
    let lists = [
        (
            Entry::Body,
            "x = [\n  \"tea\"«»§\"milk\"\n]\ny = 2\n",
            AfterThisText,
        ),
        (Entry::Body, "x = [\n  a«»§b,\n  c\n]\ny = 2\n", After("a")),
        (Entry::Body, "x = [\n  a,\n  f(b)«»§c\n]\ny = 2\n", Here),
        (
            Entry::Body,
            "x = {\n  \"a\": 1«»§\"b\": 2\n}\ny = 2\n",
            After("1"),
        ),
        (Entry::Body, "f(\n  a«»§b\n)\ny = 2\n", After("a")),
        (
            Entry::Body,
            "f(\n  a,\n  name: b«»§other: c\n)\ny = 2\n",
            After("b"),
        ),
        (
            Entry::File,
            "function void f(\n  number a«»§number b\n) { }\nrecord R { string s }\n",
            After("a"),
        ),
        (
            Entry::File,
            "import {\n  a«»§b\n} from \"~/a\"\nrecord R { string s }\n",
            After("a"),
        ),
    ];
    let between = [
        "\n  ",
        "   \n  ",
        "\n\n  ",
        "\r\n  ",
        " <!-- a note -->\n  ",
        "\n  <!-- a note -->\n  ",
    ];
    assert_all_right(lists.iter().flat_map(|&(entry, list, place)| {
        between.map(|between| {
            let text = list.replace('§', between);
            let fixed = text.replace("«»", ",");
            wrong_errors(entry, &text, &said::a_comma(place), Fix::To(&fixed))
        })
    }));
}

/// Fields may stand on a line each, without a comma (Language specification → How to read this
/// specification → Grammar notation, `Fields`).
#[test]
fn two_fields_on_one_line_lack_a_comma_or_a_new_line() {
    let cases = [
        (
            Entry::File,
            "record R { string a«» string b }\n",
            After("a"),
            "record R { string a, string b }\n",
        ),
        (
            Entry::File,
            "record R { number a = 1«» string b }\n",
            After("1"),
            "record R { number a = 1, string b }\n",
        ),
        (
            Entry::Body,
            "x = Todo { a: 1«» b: 2 }\n",
            After("1"),
            "x = Todo { a: 1, b: 2 }\n",
        ),
        (
            Entry::Body,
            "x = Todo { a: \"b\"«» c: 2 }\n",
            AfterThisText,
            "x = Todo { a: \"b\", c: 2 }\n",
        ),
        (
            Entry::Config,
            "offline { enabled: true«» fallback: \"/offline\" }\n",
            After("true"),
            "offline { enabled: true, fallback: \"/offline\" }\n",
        ),
    ];
    assert_all_right(cases.map(|(entry, text, place, fixed)| {
        wrong_errors(
            entry,
            text,
            &said::a_comma_or_a_new_line(place),
            Fix::To(fixed),
        )
    }));
}

#[test]
fn a_colon_missing_behind_a_key_is_marked_behind_the_key() {
    let cases = [
        (
            "x = { \"tea\"«» 3 }\n",
            AfterThisText,
            "x = { \"tea\": 3 }\n",
        ),
        (
            "x = { \"a\": 1, \"tea\"«» f(b) }\n",
            AfterThisText,
            "x = { \"a\": 1, \"tea\": f(b) }\n",
        ),
        ("x = { 1«» \"one\" }\n", After("1"), "x = { 1: \"one\" }\n"),
        (
            "x = Todo { title«» \"a\" }\n",
            After("title"),
            "x = Todo { title: \"a\" }\n",
        ),
        (
            "x = Todo {\n  title«» \"a\"\n  done: true\n}\n",
            After("title"),
            "x = Todo {\n  title: \"a\"\n  done: true\n}\n",
        ),
    ];
    assert_all_right(cases.map(|(text, place, fixed)| {
        wrong_errors(Entry::Body, text, &said::a_colon(place), Fix::To(fixed))
    }));
}

#[test]
fn an_arrow_missing_behind_a_case_is_marked_behind_the_case() {
    let cases = [
        ("1«» \"one\"", After("1"), "1 => \"one\""),
        ("\"a\"«» \"one\"", AfterThisText, "\"a\" => \"one\""),
        ("Paid«» 1", After("Paid"), "Paid => 1"),
        ("Paid(number n)«» n", Here, "Paid(number n) => n"),
        ("_«» 1", After("_"), "_ => 1"),
        ("1 | 2«» \"one\"", After("2"), "1 | 2 => \"one\""),
    ];
    assert_all_right(cases.map(|(wrong, place, right)| {
        let lines = "x = match (a) {\n  9 => 0\n  §\n}\ny = 2\n";
        let says = said::an_arrow(place);
        wrong_in((Entry::Body, lines), (wrong, right), &says, Fix::To(right)).or_else(|| {
            let on_one_line = |arm: &str| format!("x = match (a) {{ {arm}; 9 => 0 }}\ny = 2\n");
            let fixed = on_one_line(right);
            wrong_errors(Entry::Body, &on_one_line(wrong), &says, Fix::To(&fixed))
        })
    }));
}

/// What stands in the parentheses, a type and a name, is a lambda's and nothing else's. Without a value
/// behind it, the `=>` alone would lead to the next error, so there's no fix.
#[test]
fn an_arrow_missing_behind_the_parameters_of_a_lambda_is_marked_behind_them() {
    let cases = [
        "x = (number n)«»\ny = 2\n",
        "x = (number n, string s)«»\ny = 2\n",
        "f((number n)«»)\ny = 2\n",
    ];
    let says = said::a_bracket("=>", Here);
    assert_all_right(cases.map(|text| wrong_errors(Entry::Body, text, &says, Fix::No)));
}

/// What the quick fix makes of `wrong`, `right`, if the line goes on behind the gap: it writes what's missing
/// only there (docs/errors.md → What a row holds).
fn fix_of<'a>(wrong: &str, right: &'a str) -> Fix<'a> {
    if wrong.contains("«»\n") {
        Fix::No
    } else {
        Fix::To(right)
    }
}

/// A bracket that opens something, where what it holds and its other half are there.
#[test]
fn an_opening_bracket_missing_is_marked_behind_whats_in_front_of_it() {
    let brace = |place| said::a_bracket("{", place);
    let paren = |place| said::a_bracket("(", place);
    let cases = [
        (
            "record R«» string a }",
            "record R { string a }",
            brace(After("R")),
        ),
        (
            "record R«»\n  string a\n}",
            "record R {\n  string a\n}",
            brace(After("R")),
        ),
        (
            "function void f«» number a) { }",
            "function void f( number a) { }",
            paren(After("f")),
        ),
        (
            "component C«») { <p>a</p> }",
            "component C() { <p>a</p> }",
            paren(After("C")),
        ),
        (
            "component C«» number a) { <p>a</p> }",
            "component C( number a) { <p>a</p> }",
            paren(After("C")),
        ),
    ];
    let declarations = cases.map(|(wrong, right, says)| {
        let place = (Entry::File, "§\nrecord Below { string s }\n");
        wrong_in(place, (wrong, right), &says, fix_of(wrong, right))
    });
    // The lines are one level in, which shows what the `}` below them closes.
    let (wrong, right) = (
        "x = match (a)«»\n    1 => 2\n    _ => 3\n  }",
        "x = match (a) {\n    1 => 2\n    _ => 3\n  }",
    );
    let place = "function void f() {\n  §\n  h()\n}\nrecord Below { string s }\n";
    let of_a_match = wrong_in((Entry::File, place), (wrong, right), &brace(Here), Fix::No);
    assert_all_right(declarations.into_iter().chain([of_a_match]));
}

#[test]
fn a_bracket_missing_with_its_other_half_is_an_error() {
    for (entry, text) in [
        (Entry::Body, "if (a)\n  g()\n  h()\n"),
        (Entry::Body, "if (a) g() }\n"),
        (Entry::Body, "if a {\n  g()\n}\n"),
        (Entry::Body, "while a {\n  g()\n}\n"),
        (Entry::Body, "for number n of xs {\n  g(n)\n}\n"),
        (Entry::Body, "x = match a {\n  1 => 2\n  _ => 3\n}\n"),
        (Entry::File, "record R\n  string a\n  string b\n"),
        (Entry::File, "record R\nrecord Below { string s }\n"),
        (Entry::File, "function void f {\n  g()\n}\n"),
        (Entry::File, "function void f number a {\n  g(a)\n}\n"),
        (Entry::File, "component C {\n  <p>a</p>\n}\n"),
    ] {
        assert!(!check(entry, text).diags.is_empty(), "{text:?}");
    }
}

#[test]
fn a_word_missing_between_two_parts_is_marked_behind_the_first() {
    let cases = [
        (
            Entry::File,
            "import { a }«» \"~/a\"\n",
            "from",
            Here,
            "import { a } from \"~/a\"\n",
        ),
        (
            Entry::File,
            "import a«» \"~/a\"\n",
            "from",
            After("a"),
            "import a from \"~/a\"\n",
        ),
    ];
    assert_all_right(cases.map(|(entry, text, word, place, fixed)| {
        wrong_errors(entry, text, &said::a_word(word, place), Fix::To(fixed))
    }));
}
