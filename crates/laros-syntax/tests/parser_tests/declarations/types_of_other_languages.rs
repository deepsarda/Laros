//! A type as TypeScript writes it, `string[]` or `string | null`, is one error at the sign behind it, wherever a
//! type goes, and the name after it stays (Language specification → Types → Writing types). Every other place is in
//! laros-db's `name_errors/types_and_names_in_every_place`.

use laros_diagnostics::{messages::S152, words::Place};

use crate::around::{assert_none, differs};
use crate::type_errors::{
    joined_types, no_type, no_type_of_laros_behind, sign_behind, type_behind,
};
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag, of_word};

/// The error of the row that `const` has, at the `nth` one.
fn no_const(input: &str, nth: usize) -> Diag {
    of_word("const", Place::Statement, at(input, "const", nth))
}

/// Types with a sign of another language behind them, marked, and what the quick fix makes of each. It changes only
/// the signs, all of them at once.
const SIGNS: [(&str, &str); 13] = [
    ("string«[]»", "List<string>"),
    ("string«[]»?", "List<string>?"),
    ("string?«[]»", "List<string?>"),
    ("string«[]»[]", "List<List<string>>"),
    ("string«[]»?[]?", "List<List<string>?>?"),
    ("string«[]» | null", "List<string>?"),
    ("Shop.Order«[]»", "List<Shop.Order>"),
    ("Map<string, number>«[]»", "List<Map<string, number>>"),
    ("((number) => void)«[]»", "List<((number) => void)>"),
    ("string «| null»", "string?"),
    ("string «| undefined»", "string?"),
    ("string? «| null»", "string?"),
    ("string «| null» | undefined", "string?"),
];

/// Types with a `|` between them. They need a union, which has a name.
const JOINED: [&str; 3] = [
    "string «|» number",
    "string«|»number",
    "string «|» number | null",
];

/// Where a type goes: alone, between others, and inside another.
const PLACES: [(Entry, &str); 8] = [
    (
        Entry::File,
        "function void f(§ a, number b) { }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function § f() { return a }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "record Q { § a; number b }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "record Q { Map<string, §> a }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f((§, number) => string a) { }\nrecord R { string s }\n",
    ),
    (Entry::Body, "mut § a = b\ny = 2\n"),
    (
        Entry::Body,
        "for (§ row of rows) {\n  save(row)\n}\ny = 2\n",
    ),
    (Entry::Body, "rows.map((§ a, number b) => b)\ny = 2\n"),
];

#[test]
fn each_sign_behind_a_type_is_one_error_whose_fix_changes_only_the_signs() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (ty, right) in SIGNS {
            let written = ty.replace(['«', '»'], "");
            wrong.extend(differs(place, &written, right, |start| {
                sign_behind(start, ty, right)
            }));
        }
        for ty in JOINED {
            let written = ty.replace(['«', '»'], "");
            wrong.extend(differs(place, &written, "Value", |start| {
                joined_types(start, ty)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * (SIGNS.len() + JOINED.len()));
}

/// The sign belongs to what the function gives back, and that's not a list's or a union's `void`.
#[test]
fn a_sign_behind_a_function_that_gives_nothing_back_has_no_quick_fix() {
    for ty in ["() => void«[]»", "() => void «| null»"] {
        let written = ty.replace(['«', '»'], "");
        let input = format!("function void f({written} a) {{ }}\nrecord R {{ string s }}\n");
        let error = joined_types(at(&input, &written, 0).start, ty);
        assert_errors(Entry::File, &input, &[error]);
    }
}

#[test]
fn the_trees_of_types_with_signs_behind_them() {
    let input = concat!(
        "function string[]? a() { return [] }\n",
        "interface N { function number | null b() }\n",
        "record R { string | number | null c; string d }\n",
        "newtype Ids(Id[])\n",
    );
    let start = |written: &str| at(input, written, 0).start;
    assert_parse(
        "types_with_signs_behind_them",
        Entry::File,
        input,
        &[
            sign_behind(start("string[]?"), "string«[]»?", "List<string>?"),
            sign_behind(start("number | null"), "number «| null»", "number?"),
            joined_types(start("string | number"), "string «|» number | null"),
            sign_behind(start("Id[]"), "Id«[]»", "List<Id>"),
        ],
    );
}

/// Several names are one error, at the first, and its quick fix takes out all of them.
#[test]
fn names_beside_the_types_of_a_function_are_one_error() {
    let input = concat!(
        "function void f((number a, string b) => void done, string c) { }\n",
        "function void g((id: number, name?: string) => void done) { }\n",
        "record R { (string) => void ok }\n",
    );
    let error = |name: &str, nth: usize, all: &str, right: &str| {
        diag(S152::FunctionType {}, at(input, name, nth), name).safe_over(at(input, all, 0), right)
    };
    assert_parse(
        "names_in_the_types_of_functions",
        Entry::File,
        input,
        &[
            error("a", 0, " a, string b", ", string"),
            // Each of the three words `void` above it has an `id` too.
            error("id", 3, "id: number, name?: ", "number, "),
        ],
    );
}

/// The type after the name is the mistake. The quick fix swaps the two and writes nothing else, so there's
/// none with a type that Laros writes in another way.
#[test]
fn a_type_after_its_name_is_one_error_whatever_its_form() {
    let input = concat!(
        "function void a(b: string[]) { }\n",
        "function void b(d?: number) { }\n",
        "record R { e: List<User>;\n  g: number | null; string ok }\n",
    );
    let start = |written: &str| at(input, written, 0).start;
    assert_errors(
        Entry::File,
        input,
        &[
            no_type_of_laros_behind(start("b: string[]"), "b: string[]"),
            type_behind(start("d?: number"), "d?: number", "number? d"),
            type_behind(start("e: List<User>"), "e: List<User>", "List<User> e"),
            no_type_of_laros_behind(start("g: number"), "g: number | null"),
        ],
    );
}

/// Types that a `|` joins would be wrong in front of the name too. So the error is about them, and the next
/// parameter is read as ever.
#[test]
fn the_tree_of_a_parameter_with_joined_types_behind_its_name() {
    let input = "function void f(size: \"sm\" | \"lg\", number n) { g(size) }\n";
    let start = at(input, "\"sm\"", 0).start;
    assert_parse(
        "joined_types_behind_the_name_of_a_parameter",
        Entry::File,
        input,
        &[joined_types(start, "\"sm\" «|» \"lg\"")],
    );
}

#[test]
fn joined_types_behind_names_on_several_lines_are_one_error_on_each() {
    let input = concat!(
        "component Button(\n",
        "  size: \"sm\" | \"lg\",\n",
        "  label: string,\n",
        "  tone: \"a\" | \"b\",\n",
        ") { <p>c</p> }\n",
    );
    let start = |written: &str| at(input, written, 0).start;
    assert_errors(
        Entry::File,
        input,
        &[
            joined_types(start("\"sm\""), "\"sm\" «|» \"lg\""),
            type_behind(start("label"), "label: string", "string label"),
            joined_types(start("\"a\""), "\"a\" «|» \"b\""),
        ],
    );
}

/// As Prettier writes a long one.
#[test]
fn joined_types_with_a_line_for_each_are_one_error_at_the_first_sign() {
    let input = concat!(
        "component Button(\n",
        "  size:\n",
        "    | \"sm\"\n",
        "    | \"lg\",\n",
        "  number n,\n",
        ") { <p>c</p> }\n",
    );
    let first = at(input, "|", 0).start;
    let error = joined_types(first, "«|» \"sm\"");
    assert_errors(Entry::File, input, &[error]);
}

/// It may be meant as the value, so the error stays the one at a name with no type.
#[test]
fn one_text_behind_the_name_of_a_parameter_is_no_type() {
    let input = "function void f(kind: \"a\", number n) { }\n";
    assert_errors(Entry::File, input, &[no_type(input, "kind", 0)]);
}

/// The type behind the word is a second mistake of its line, so the next run shows that.
#[test]
fn a_const_before_the_type_of_a_parameter_or_a_field_is_one_error_at_the_word() {
    let input = concat!(
        "function void f(const string[] a) { }\n",
        "record Q { const string[] a; string ok }\n",
        "component C(const string[] a) { <p>b</p> }\n",
        "tag T(const string[] a)\n",
        "union U = One(const string[] a)\n",
        "record R { string s }\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[0, 1, 2, 3, 4].map(|nth| no_const(input, nth)),
    );
}
