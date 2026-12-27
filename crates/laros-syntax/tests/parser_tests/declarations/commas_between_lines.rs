//! A `,` between two items that stand on lines, as an object has between its fields. "What separates the
//! items of a list is part of its production" (Language specification → How to read this specification →
//! Grammar notation): in a `Lines(X)`, like the variables of `env`, the groups of `tokens` and the members
//! of a `store`, that's a line break or a `;`, and so it is between the declarations of a file. In a
//! `Fields(X)`, like the entries of `config`, it may be a `,` too.

use std::ops::Range;

use laros_diagnostics::{
    NoteId,
    messages::{S020, S103, S104},
};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// The text of `marked` without its marks, and the places in it that they mark: `a«,» b` has one.
fn unmarked(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut pieces = marked.split(['«', '»']);
    let mut text = pieces.next().expect("a piece").to_owned();
    let mut places = Vec::new();
    while let (Some(inside), Some(behind)) = (pieces.next(), pieces.next()) {
        places.push(text.len()..text.len() + inside.len());
        text.push_str(inside);
        text.push_str(behind);
    }
    (text, places)
}

/// The error at the sign that stands at `place`, and fits nowhere there.
fn left_over(input: &str, place: &Range<usize>) -> Diag {
    let sign = &input[place.clone()];
    let found = NoteId::Quoted.with([sign]);
    diag(S020::Leftover { found }, place.clone(), sign)
}

#[test]
fn a_comma_between_items_on_lines_is_one_error_and_reads_as_a_line_break() {
    for marked in [
        "config {\n  env {\n    string a«,»\n    public string b«,»\n    number c = 1«,»\n  }\n}\n",
        "config { env { string a«,» string b } }\n",
        "config { env { string a«,,» string b } }\n",
        "config { env { string a;«,» string b } }\n",
        "tokens { color { a: \"x\" }«,» space { b: 4px } }\n",
        "tokens {\n  color { a: \"x\" }«,»\n  space { b: 4px }«,»\n}\n",
        "theme Dark {\n  color { a: \"x\" }«,»\n  space { b: 4px }\n}\n",
        "store S {\n  mut number a = 1«,»\n  mut number b = 2«,»\n}\n",
        "store S { mut number a = 1«,» mut number b = 2 }\n",
        "store S {\n  function void f() { }«,»\n  function void g() { }«,»\n}\n",
        "store S { function void f() { }«,» function void g() { } }\n",
        "interface I {\n  function void f()«,»\n  function void g()\n}\n",
        "impl R {\n  function void f() { }«,»\n  function void g() { }\n}\n",
        "record A { string s }«,»\nrecord B { string s }\n",
        "number a = 1«,»\nnumber b = 2\n",
        "number a = 1«,» number b = 2\n",
        "config { port: 1 }«,»\nrecord B { string s }\n",
    ] {
        let (input, places) = unmarked(marked);
        let commas: Vec<&str> = places.iter().map(|place| &input[place.clone()]).collect();
        let mut meant = input.clone();
        for place in places.iter().rev() {
            meant.replace_range(place.clone(), "\n");
        }
        let errors: Vec<Diag> = places
            .iter()
            .map(|place| left_over(&input, place).not_safe(""))
            .collect();
        assert_reads_as(Entry::File, &input, &meant, &commas, &errors);
    }
}

/// The line has one mistake, so the word behind the `,` has no error of its own.
#[test]
fn a_comma_in_front_of_a_word_at_a_files_top_is_the_one_error_of_its_line() {
    let input = "record A { string s }\n, foo\nrecord B { string s }\n";
    let comma = left_over(input, &at(input, ",", 0)).not_safe("");
    assert_errors(Entry::File, input, &[comma]);
}

/// A variable's value has a `=` in front, as `EnvDecl` says. Where the `,` stands behind it on the line, the
/// `:` is the line's one error.
#[test]
fn a_colon_before_the_value_of_a_variable_is_one_error_in_each_line() {
    for marked in [
        "config { env { string a«:» \"x\" } }\n",
        "config {\n  env {\n    string a«:» \"x\"\n    public string b«:» \"y\",\n    number c«:» 3\n  }\n}\n",
    ] {
        let (input, places) = unmarked(marked);
        let errors: Vec<Diag> = places.iter().map(|at| left_over(&input, at)).collect();
        assert_errors(Entry::File, &input, &errors);
    }
}

/// The type behind the name, as TypeScript has it, and a variable with no type, as zod's: each says more
/// than its line's `,` does.
#[test]
fn a_comma_behind_a_variable_with_another_mistake_is_no_second_error() {
    let input = concat!(
        "config {\n",
        "  env {\n",
        "    dbUrl: string,\n",
        "    apiKey: z.string(),\n",
        "    port: number,\n",
        "  }\n",
        "}\n",
    );
    let the_type_first = |written: &str, right: &str| {
        diag(S104::Variable { right }, at(input, written, 0), written).safe(right)
    };
    let no_type = diag(
        S103::Variable { name: "apiKey" },
        at(input, "apiKey", 0),
        "apiKey",
    );
    let errors = [
        the_type_first("dbUrl: string", "string dbUrl"),
        no_type,
        the_type_first("port: number", "number port"),
    ];
    assert_errors(Entry::File, input, &errors);
}

/// `ConfigDecl = "config" "{" Fields(ConfigEntry | EnvBlock) "}"`, and a block of settings holds
/// `Fields(ConfigEntry)`. So a `,` may stand behind each of them, `env { … }` too.
#[test]
fn a_comma_behind_a_block_or_a_setting_of_config_has_no_error() {
    let input = concat!(
        "config {\n",
        "  locales { default: \"en\", },\n",
        "  env { string a },\n",
        "  port: 1,\n",
        "}\n",
    );
    assert_parse("commas_between_config_entries", Entry::File, input, &[]);
}
