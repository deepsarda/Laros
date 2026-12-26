//! A name that's missing: behind the type of a parameter, a field or a variable, and in a declaration
//! that has everything else. It's one error right behind the last token before the name (docs/errors.md →
//! What an error looks like). Only the reader knows the name, so `laros fix` writes none.

use laros_diagnostics::messages::S148;

use super::said;
use super::{Fix, assert_all_right, wrong_errors, wrong_in};
use crate::Entry;

/// Types with nothing behind them that could be a name.
const TYPES: [&str; 5] = [
    "string",
    "string?",
    "List<string>",
    "Shop.Item",
    "(number) => string",
];

/// Lists of parameters and of fields, with `§` for one of them.
const PARAMETERS: [(Entry, &str); 7] = [
    (Entry::File, "function void f(§) { }\n"),
    (Entry::File, "function void f(§, number b) { }\n"),
    (Entry::File, "function void f(number a, §) { }\n"),
    (
        Entry::File,
        "function void f(\n  §,\n  number b\n) { }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(\n  number a,\n  §\n) { }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(\n  § <!-- a note -->\n) { }\nrecord R { string s }\n",
    ),
    (Entry::File, "component C(§) {\n  <p>a</p>\n}\n"),
];

const FIELDS: [(Entry, &str); 6] = [
    (Entry::File, "record A { § }\n"),
    (Entry::File, "record A { §, number b }\n"),
    (
        Entry::File,
        "record A { number a; § }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "record A {\n  §\n  number b\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "record A {\n  §\n\n  number b\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "record A {\n  number b\n  § <!-- a note -->\n}\nrecord R { string s }\n",
    ),
];

#[test]
fn a_parameter_or_a_field_that_only_has_its_type_is_one_error_behind_the_type() {
    let kinds = [("parameter", &PARAMETERS[..]), ("field", &FIELDS[..])];
    assert_all_right(kinds.iter().flat_map(|&(kind, places)| {
        places.iter().flat_map(move |&place| {
            TYPES.map(|ty| {
                let (wrong, right) = (format!("{ty}«»"), format!("{ty} a"));
                wrong_in(place, (&wrong, &right), &said::only_a_type(kind), Fix::No)
            })
        })
    }));
}

/// Declarations with everything but their name. The example has that kind's own form.
#[test]
fn a_declaration_without_its_name_is_one_error_where_the_name_goes() {
    let cases = [
        (
            "function void«» () { g() }",
            "function",
            "function void save()",
        ),
        (
            "function void«»(number a) { g(a) }",
            "function",
            "function void save()",
        ),
        (
            "export function List<string>«»() { return a }",
            "function",
            "function void save()",
        ),
        (
            "record«» { string a }",
            "record",
            "record Todo { string title }",
        ),
        (
            "record«»\n{ string a }",
            "record",
            "record Todo { string title }",
        ),
        (
            "component«»(string a) { <p>a</p> }",
            "component",
            "component Card()",
        ),
        (
            "component«» <!-- a note --> () { <p>a</p> }",
            "component",
            "component Card()",
        ),
    ];
    assert_all_right(cases.map(|(text, kind, example)| {
        let text = format!("{text}\nrecord Below {{ string s }}\n");
        wrong_errors(Entry::File, &text, &said::no_name(kind, example), Fix::No)
    }));
}

#[test]
fn a_collection_without_its_files_is_one_error_behind_its_name() {
    let text = "collection Posts«» { string title }\nrecord Below { string s }\n";
    let found = wrong_errors(Entry::File, text, &said::no_content_path(), Fix::No);
    assert_all_right([found]);
}

#[test]
fn an_import_of_everything_without_a_name_is_one_error_behind_its_last_word() {
    let cases = [
        "import *«» from \"~/a\"\nnumber b = 2\n",
        "import * as«» from \"~/a\"\nnumber b = 2\n",
        "import *«»\nnumber b = 2\n",
        "import * as«»\nnumber b = 2\n",
    ];
    let says = said::no_name_for_everything();
    assert_all_right(cases.map(|text| wrong_errors(Entry::File, text, &says, Fix::No)));
}

/// A sign that joins nothing, where nothing is missing that has a name of its own.
#[test]
fn a_sign_that_joins_nothing_is_marked_itself() {
    let cases = [
        (Entry::Body, "f(«,» a)\n"),
        (Entry::Body, "f(a, «,» b)\n"),
        (Entry::Body, "x = [«,» 1]\n"),
        (Entry::File, "function void f(«,» number a) { }\n"),
    ];
    let says = said::does_not_fit("`,`");
    assert_all_right(cases.map(|(entry, text)| wrong_errors(entry, text, &says, Fix::Any)));
}

/// A value, a name or a tag may be what was meant, and `laros fix` doesn't take it out.
#[test]
fn a_value_or_a_tag_that_does_not_fit_is_marked_itself() {
    let cases = [
        (Entry::File, "record R { «\"a\"» }\n", "This text"),
        (Entry::Body, "x = (a\n  «b»)\n", "`b`"),
        (Entry::Body, "x = (<b>a</b> «<i»>b</i>)\n", "This tag"),
        (Entry::Body, "«@atch» (e) { g() }\ny = 2\n", "`@atch`"),
        (Entry::Body, "«@note» { g() }\ny = 2\n", "`@note`"),
    ];
    assert_all_right(cases.map(|(entry, text, found)| {
        wrong_errors(entry, text, &said::does_not_fit(found), Fix::No)
    }));
}

/// One `?` is right behind a type, so only the others are too many.
#[test]
fn a_second_question_mark_behind_a_type_is_marked_and_the_fix_takes_it_out() {
    let cases = [
        (
            Entry::File,
            "string?«?» a = \"\"\nnumber b = 2\n",
            "string? a = \"\"\nnumber b = 2\n",
        ),
        (
            Entry::File,
            "string?«??» a = \"\"\nnumber b = 2\n",
            "string? a = \"\"\nnumber b = 2\n",
        ),
        (
            Entry::File,
            "function void f(string?«?» a, number b) { }\n",
            "function void f(string? a, number b) { }\n",
        ),
        (
            Entry::File,
            "record R {\n  List<string?«?»>? a\n  number b\n}\n",
            "record R {\n  List<string?>? a\n  number b\n}\n",
        ),
    ];
    let says = S148 { close: "?" }.into();
    assert_all_right(
        cases.map(|(entry, text, fixed)| wrong_errors(entry, text, &says, Fix::To(fixed))),
    );
}

/// Two meanings are shown, so the fix, which takes the word out, isn't safe.
#[test]
fn mut_in_front_of_a_parameter_is_marked_itself() {
    let cases = [
        (
            Entry::File,
            "function void f(«mut» number a) { g(a) }\n",
            "function void f(number a) { g(a) }\n",
        ),
        (
            Entry::File,
            "function void f(string b, «mut» List<number> a) { g(a) }\n",
            "function void f(string b, List<number> a) { g(a) }\n",
        ),
        (
            Entry::File,
            "component C(«mut» number a) {\n  <p>@{a}</p>\n}\n",
            "component C(number a) {\n  <p>@{a}</p>\n}\n",
        ),
    ];
    assert_all_right(cases.map(|(entry, text, fixed)| {
        wrong_errors(entry, text, &said::mut_of_a_parameter(), Fix::To(fixed))
    }));
}
