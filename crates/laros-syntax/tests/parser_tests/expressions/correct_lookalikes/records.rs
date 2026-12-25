//! A record's value: its type's name, then its fields in braces (Language specification → Expressions →
//! Literals). It's what the advice for `new Todo() { Title = "a" }` writes. And `new` is a name like any
//! other in Laros, so a variable, a function, a field or a parameter may be called that.

use super::{PLACES, assert_correct};
use crate::{Entry, assert_parse};

const RECORDS: [&str; 13] = [
    "Todo { title: \"a\" }",
    "Todo { title: \"a\", done: true }",
    "Todo { title: \"a\", }",
    "Todo {}",
    "Todo { }",
    "ui.Todo { title: \"a\" }",
    "Todo {\n  title: \"a\"\n}",
    "Todo {\n  title: \"a\",\n  done: true,\n}",
    "Todo { owner: User { name: \"a\" } }",
    "Todo { on: () => { g() } }",
    "Todo { tags: [1, 2], m: { \"a\": 1 } }",
    "Todo { title: a == b }",
    "Todo { new: new }",
];

#[test]
fn a_records_value_has_no_error_in_any_place_of_a_value() {
    assert_correct(&RECORDS, &PLACES);
}

#[test]
fn what_goes_on_after_a_records_value_has_no_error() {
    let going_on = [
        "Todo { title: \"a\" }.title",
        "Todo { title: \"a\" }.with(done: true)",
        "Todo { title: \"a\" }.f().g",
        "Todo { title: \"a\" } == t",
        "t != Todo { title: \"a\" }",
        "a ?? Todo { title: \"a\" }",
        "Ok(Todo { title: \"a\" })",
        "[Todo { title: \"a\" }, Todo { title: \"b\" }]",
    ];
    assert_correct(&going_on, &PLACES);
}

#[test]
fn a_records_value_in_a_header_leaves_the_block_behind_it_alone() {
    let headers = [
        (Entry::Body, "if (t == §) { g() }\ny = 1\n"),
        (
            Entry::Body,
            "if (a) { g() } else if (t == §) { h() }\ny = 1\n",
        ),
        (Entry::Body, "while (t != §) { g() }\ny = 1\n"),
        (Entry::Body, "for (Todo t of [§]) { g(t) }\ny = 1\n"),
        (Entry::Body, "match (§) {\n  Todo t => g(t)\n}\ny = 1\n"),
        (Entry::Content, "<p>@if (t == §) { <b>x</b> }</p>\n"),
    ];
    assert_correct(&RECORDS, &headers);
}

#[test]
fn a_name_spelled_new_has_no_error_as_a_value() {
    let uses = [
        "new",
        "new.title",
        "new.f()",
        "new(1)",
        "new(a, b: 1)",
        "new[0]",
        "new?.title",
        "a.new",
        "a.new()",
        "new + 1",
        "new == old",
        "new ?? a",
        "new is Todo",
        "[new, old]",
        "f(new: 1)",
        "if (new) a else b",
        "(Todo new) => new.title",
    ];
    assert_correct(&uses, &PLACES);
}

#[test]
fn the_trees_of_statements_with_a_name_spelled_new() {
    let input = concat!(
        "Todo new = Todo { title: \"a\" }\n",
        "new = old\n",
        "new.title = \"b\"\n",
        "new.save()\n",
        "x = new\n",
        "Todo t = new\n",
        "x = new\n",
        "f()\n",
        "for (Todo new of l) { g(new) }\n",
        "match (a) {\n",
        "  Todo new => new.title\n",
        "  _ => \"@{new}\"\n",
        "}\n",
        "return new\n",
    );
    assert_parse(
        "statements_with_a_name_spelled_new",
        Entry::Body,
        input,
        &[],
    );
}
