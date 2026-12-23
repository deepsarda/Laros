//! A number or a text for a field's name, `{ 0: first }`, as JavaScript takes a list's items apart
//! by their places. After the `:` stands the name it declares, as after any other field's.

use crate::around::assert_none;
use crate::{Entry, assert_parse, at};

use super::{apart, misread, stands_for_a_parameter};

/// Parts whose first field has no name for a key, and the names they declare.
const FIELDS: [(&str, &[&str]); 14] = [
    ("{ 0: first }", &["first"]),
    ("{0:first}", &["first"]),
    ("{ 0: first, 1: second }", &["first", "second"]),
    ("{ 0: first, length }", &["first", "length"]),
    ("{ 0: first, ...rest }", &["first", "rest"]),
    ("{ 0: first = 1, 1: second = \"x\" }", &["first", "second"]),
    ("{ 0: { id }, 1: [a, b] }", &["id", "a", "b"]),
    ("{ 10: a, b: c }", &["a", "c"]),
    ("{ \"a-b\": c }", &["c"]),
    ("{ \"a-b\": { c }, d }", &["c", "d"]),
    ("{\n  0: first,\n  1: second,\n}", &["first", "second"]),
    ("{ 0: first }: Props", &["first"]),
    ("{ 0: first, length }: string[]", &["first", "length"]),
    ("{ 0: first }: { 0: string } = {}", &["first"]),
];

#[test]
fn a_number_or_a_text_as_the_first_key_starts_a_parameter_taken_apart() {
    let mut wrong = Vec::new();
    let places = [
        (
            Entry::File,
            "function number f(§) { return 1 }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function number f(number n, §) {\n  return n\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "impl R {\n  function void f(§) { g() }\n  function void h() { g() }\n}\n",
        ),
        (Entry::Body, "b(l.map((§) => 1))\ny = 2\n"),
        (
            Entry::Body,
            "b((§, number i) => { g(i) }, { 0: 1 })\ny = 2\n",
        ),
    ];
    for place in places {
        for (written, names) in FIELDS {
            wrong.extend(misread(place, written, "Point p", names, |start| {
                apart(start, written)
            }));
        }
    }
    assert_none(&wrong, places.len() * FIELDS.len());
}

/// "Each name in it is a prop", and here the only name is the one after the `:`.
#[test]
fn a_prop_whose_key_is_a_number_or_a_text_is_written_by_the_name_it_declares() {
    let mut wrong = Vec::new();
    let places = [
        (
            "component Card",
            "component Card(§) { <p>a</p> }\nrecord R { string s }\n",
        ),
        (
            "component Card",
            "component Card(§, number n) {\n  <p>@{n}</p>\n}\nnumber a = 1\n",
        ),
        ("page Home", "page Home(§) { <p>a</p> }\nnumber a = 1\n"),
        (
            "layout Frame",
            "layout Frame(§) { <p>a</p> }\nnumber a = 1\n",
        ),
    ];
    let props: [(&str, &[&str], &str); 6] = [
        ("{ 0: first }", &["first"], "string first"),
        ("{ 0: first }: Props", &["first"], "… first"),
        (
            "{ 0: first, 1: second = 2 }",
            &["first", "second"],
            "string first, number second = 2",
        ),
        (
            "{ 0: first, title }",
            &["first", "title"],
            "string first, string title",
        ),
        ("{ \"a-b\": c }", &["c"], "string c"),
        ("{ \"a-b\": c, ...rest }", &["c", "rest"], "string c"),
    ];
    for (header, file) in places {
        for (written, names, params) in props {
            let from = if written.ends_with("Props") {
                ", with its type from `Props`"
            } else {
                ""
            };
            let fix = format!("Write a parameter for each prop, like `{header}({params})`{from}.");
            let place = (Entry::File, file);
            wrong.extend(misread(place, written, "Point p", names, |start| {
                stands_for_a_parameter(start, written, &fix)
            }));
        }
    }
    assert_none(&wrong, places.len() * props.len());
}

#[test]
fn the_trees_of_parts_whose_first_key_is_a_number_or_a_text() {
    let input = concat!(
        "component Card({ 0: first }: Props) { <p>@{first}</p> }\n",
        "function void f({ \"a-b\": c, 1: { d } }) { g(c, d) }\n",
        "record R { string s }\n",
    );
    let (props, fields) = ("{ 0: first }: Props", "{ \"a-b\": c, 1: { d } }");
    assert_parse(
        "parts_with_a_number_or_a_text_for_a_key",
        Entry::File,
        input,
        &[
            stands_for_a_parameter(
                at(input, props, 0).start,
                props,
                "Write a parameter for each prop, like `component Card(… first)`, with its type from `Props`.",
            ),
            apart(at(input, fields, 0).start, fields),
        ],
    );
}
