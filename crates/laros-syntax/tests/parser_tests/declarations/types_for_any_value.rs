//! "Laros has no type for any value, so write the type it holds" (Language specification →
//! Declarations → Scope, under the names of types from other languages), for TypeScript's `any`,
//! `unknown` and `object`. Where the value that's written tells the type, it's in the advice. Where
//! it doesn't, a type would be a guess, so `…` stands there. (With no value at all it's `string a`,
//! as in the spec's table: `name_errors/types_and_names_in_every_place/` in laros-db.)

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// A type with no type for its value in it, its value, the type in Laros, and one that's valid
/// there.
type Row = (&'static str, &'static str, &'static str);

const TOLD: [Row; 19] = [
    ("any", "1", "number"),
    ("any", "-1", "number"),
    ("any", "\"a\"", "string"),
    ("any", "\"a${b}\"", "string"),
    ("any", "true", "boolean"),
    ("any", "a > 1", "boolean"),
    ("any", "!b", "boolean"),
    ("any", "[1, 2]", "List<number>"),
    ("any", "[\"a\"]", "List<string>"),
    ("any", "<p>a</p>", "Markup"),
    ("unknown", "1", "number"),
    ("object", "[1]", "List<number>"),
    ("any[]", "[1]", "List<number>"),
    ("Array<any>", "[\"a\"]", "List<string>"),
    ("any | null", "1", "number?"),
    ("any | undefined", "\"a\"", "string?"),
    // `null` tells one thing: that it may be `null`.
    ("any", "null", "…?"),
    ("any[]", "null", "List<…>?"),
    ("any | null", "null", "…?"),
];

const NOT_TOLD: [Row; 11] = [
    ("any", "g()", "…"),
    ("any", "b", "…"),
    ("any", "b.c", "…"),
    ("any", "[]", "…"),
    ("any", "{ b: 1 }", "…"),
    ("unknown", "g()", "…"),
    ("object", "{ b: 1 }", "…"),
    ("any[]", "[]", "List<…>"),
    ("any[]", "g()", "List<…>"),
    ("any | null", "g()", "…?"),
    ("Map<string, any>", "g()", "Map<string, …>"),
];

fn write_the_type_it_holds(like: &str) -> String {
    format!(
        "Laros has no type for any value, so write the type it holds before the name, like `{like}`."
    )
}

/// The places of a declaration with a value, where the type is written behind the name. A type
/// behind a name in a parameter's place, a prop's and a field's has a value too: its default.
const PLACES: [(Entry, &str); 9] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n"),
    (Entry::File, "component A() {\n  §\n  <p>a</p>\n}\n"),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "f(() => {\n  g()\n  §\n})\n"),
    (Entry::File, "function void f(§) { g(a) }\n"),
    (
        Entry::File,
        "function void f(number n, §, number m = 1) { g(a) }\n",
    ),
    (Entry::File, "component Card(§) { <p>a</p> }\n"),
    (Entry::File, "record R {\n  §\n  string s = \"\"\n}\n"),
];

/// In the first of [`PLACES`] a word may stand before the name.
const PLACES_FOR_A_WORD: usize = 5;

#[track_caller]
fn assert_advised(table: &[Row]) {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (nth, place) in PLACES.into_iter().enumerate() {
        for (ty, value, laros) in table {
            let right = "number a = 1";
            let declared = format!("a: {ty}");
            all += 1;
            let whole = format!("{declared} = {value}");
            wrong.extend(differs(place, &whole, right, |start| {
                diag(
                    Code::S104,
                    start..start + declared.len(),
                    &declared,
                    &format!(
                        "`{declared}` is in TypeScript's order: in Laros the type comes first"
                    ),
                    &write_the_type_it_holds(&format!("{laros} a")),
                )
            }));
            if nth >= PLACES_FOR_A_WORD {
                continue;
            }
            for word in ["const", "let", "var"] {
                all += 1;
                // A file's own values never change.
                let kept = if word == "const" || nth == 0 {
                    ""
                } else {
                    "mut "
                };
                wrong.extend(differs(place, &format!("{word} {whole}"), right, |start| {
                    no_word(start, word, &format!("{kept}{laros} a"))
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

fn no_word(start: usize, word: &str, like: &str) -> Diag {
    diag(
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &write_the_type_it_holds(like),
    )
}

#[test]
fn the_type_that_the_value_tells_is_in_the_advice() {
    assert_advised(&TOLD);
}

#[test]
fn a_value_that_tells_no_type_gets_an_ellipsis_and_no_guess() {
    assert_advised(&NOT_TOLD);
}

/// What a function gives back tells the type behind its `)`.
#[test]
fn a_function_with_any_as_its_return_type_has_the_type_it_gives_back() {
    let rows: [(&str, &str, &str); 11] = [
        ("any", "{ return 1 }", "number"),
        ("any", "{ return \"a\" }", "string"),
        ("any", "{\n  if (b) { return 1 }\n  return 2\n}", "number"),
        ("any", "{\n  if (b) { return 1 }\n  return \"a\"\n}", "…"),
        ("any", "{ return g() }", "…"),
        ("any", "{ g() }", "void"),
        ("any", "{ }", "void"),
        ("any", "{ l.map((number n) => { return n })\n}", "void"),
        ("unknown", "{ return true }", "boolean"),
        ("any[]", "{ return [1] }", "List<number>"),
        ("any[]", "{ return g() }", "List<…>"),
    ];
    let places = [
        (Entry::File, "§\nrecord R { string s }\n"),
        (Entry::File, "export §\nnumber n = 1\n"),
        (Entry::File, "record R { }\nimpl R {\n  §\n}\n"),
        (Entry::Body, "§\ny = 2\n"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (ty, body, laros) in rows {
            let header = "function f()";
            let behind = format!(": {ty}");
            let whole = format!("{header}{behind} {body}");
            let right = "function void f() { g() }";
            wrong.extend(differs(place, &whole, right, |start| {
                let start = start + header.len();
                diag(
                    Code::S104,
                    start..start + behind.len(),
                    &behind,
                    &format!("`{behind}` is in TypeScript's order: in Laros the type comes first"),
                    &write_the_type_it_holds(&format!("function {laros} f")),
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * rows.len());
}
