//! "The name before `is` is one of the function's own type parameters" (Language specification →
//! Types → Generics, rule 2). Any other name is one error there, `F038`, with the message the
//! spec prints under Generics, and it resolves to nothing: a type in scope isn't one, nor is a
//! type parameter of a function around this one.

use laros_diagnostics::Code;

use crate::resolve::whole_file::{Found, no_type_named, resolve_whole_file};

/// `F038` at `at`: `name` is no type parameter of the function, and `near` is the nearest one.
pub(crate) fn not_its_type_parameter(at: &str, name: &str, near: Option<&str>) -> Found {
    let near = near.map_or_else(String::new, |near| format!(" Did you mean {near}?"));
    Found {
        code: Code::F038,
        at: String::from(at),
        text: String::from(name),
        message: format!("`{name}` isn't a type parameter of this function"),
        fix: format!("Write one of the function's own type parameters before `is`.{near}"),
    }
}

#[test]
fn a_misspelled_type_parameter_is_the_error_and_names_the_nearest() {
    let one = resolve_whole_file(
        "a.lr",
        "function void f<Item>(Item i) where Itm is Comparable { }\n",
    );
    assert_eq!(
        one.errors,
        [not_its_type_parameter("1:37", "Itm", Some("Item"))]
    );
    assert_eq!(
        one.names,
        [
            "1:10 void = std void",
            "1:23 Item = type parameter Item",
            "1:37 Itm = unknown",
            "1:44 Comparable = std Comparable",
        ]
    );

    let two_of_three = resolve_whole_file(
        "a.lr",
        "function void f<Key, Value>(Key k, Value v) where Kay is Comparable, Valeu is Comparable, Value is Comparable { }\n",
    );
    assert_eq!(
        two_of_three.errors,
        [
            not_its_type_parameter("1:51", "Kay", Some("Key")),
            not_its_type_parameter("1:70", "Valeu", Some("Value")),
        ]
    );
    assert_eq!(
        two_of_three.names,
        [
            "1:10 void = std void",
            "1:29 Key = type parameter Key",
            "1:36 Value = type parameter Value",
            "1:51 Kay = unknown",
            "1:58 Comparable = std Comparable",
            "1:70 Valeu = unknown",
            "1:79 Comparable = std Comparable",
            "1:91 Value = type parameter Value",
            "1:100 Comparable = std Comparable",
        ]
    );
}

#[test]
fn a_where_on_a_function_with_no_type_parameter_is_the_error_and_names_none() {
    let found = resolve_whole_file("a.lr", "function void f() where T is Comparable { }\n");
    assert_eq!(found.errors, [not_its_type_parameter("1:25", "T", None)]);
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:25 T = unknown",
            "1:30 Comparable = std Comparable",
        ]
    );
}

/// The spec's own example. One edit turns any letter into any other, so `Q` is no misspelling of
/// `T` (Compiler → 12. Diagnostics → A nearest name, rule 2).
#[test]
fn a_one_letter_name_is_the_error_and_names_no_other_letter() {
    let found = resolve_whole_file(
        "a.lr",
        "function void f<T>(T v) where Q is Comparable { }\n",
    );
    assert_eq!(found.errors, [not_its_type_parameter("1:31", "Q", None)]);
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:20 T = type parameter T",
            "1:31 Q = unknown",
            "1:36 Comparable = std Comparable",
        ]
    );
}

/// The name before `is` and the interface after it are two mistakes, so two errors.
#[test]
fn a_where_wrong_on_both_sides_is_an_error_at_each() {
    let found = resolve_whole_file(
        "a.lr",
        "function void f<Item>(Item i) where Quantity is Comparble { }\n",
    );
    assert_eq!(
        found.errors,
        [
            not_its_type_parameter("1:37", "Quantity", None),
            no_type_named("1:49", "Comparble", "Comparble", Some("Comparable")),
        ]
    );
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:23 Item = type parameter Item",
            "1:37 Quantity = unknown",
            "1:49 Comparble = unknown",
        ]
    );
}

#[test]
fn a_type_in_scope_is_no_type_parameter() {
    let found = resolve_whole_file(
        "a.lr",
        "record Order { string id }\nfunction void f<Row>(Row r) where Order is Comparable { }\n",
    );
    assert_eq!(
        found.errors,
        [not_its_type_parameter("2:35", "Order", None)]
    );
    assert_eq!(
        found.names,
        [
            "1:16 string = std string",
            "2:10 void = std void",
            "2:22 Row = type parameter Row",
            "2:35 Order = unknown",
            "2:44 Comparable = std Comparable",
        ]
    );
}

/// A function inside another constrains its own type parameters, though it sees the outer's as
/// types.
#[test]
fn a_type_parameter_of_the_function_around_is_not_the_inner_functions_own() {
    let found = resolve_whole_file(
        "a.lr",
        concat!(
            "function void f<Item>(Item i) {\n",
            "  function void g<T>(T v, Item o) where Item is Comparable { }\n",
            "}\n",
        ),
    );
    assert_eq!(found.errors, [not_its_type_parameter("2:41", "Item", None)]);
    assert_eq!(
        found.names,
        [
            "1:10 void = std void",
            "1:23 Item = type parameter Item",
            "2:12 void = std void",
            "2:22 T = type parameter T",
            "2:27 Item = type parameter Item",
            "2:41 Item = unknown",
            "2:49 Comparable = std Comparable",
        ]
    );
}

/// "Only a function can have a `where` clause, and that includes a method in an `impl`."
#[test]
fn a_method_of_an_impl_constrains_its_own_type_parameters() {
    let found = resolve_whole_file(
        "a.lr",
        concat!(
            "record R { number n }\n",
            "impl R {\n",
            "  function void m<Item>(Item i) where Item is Comparable, Itme is Comparable { }\n",
            "}\n",
        ),
    );
    assert_eq!(
        found.errors,
        [not_its_type_parameter("3:59", "Itme", Some("Item"))]
    );
    assert_eq!(
        found.names,
        [
            "1:12 number = std number",
            "2:6 R = record R",
            "3:12 void = std void",
            "3:25 Item = type parameter Item",
            "3:39 Item = type parameter Item",
            "3:47 Comparable = std Comparable",
            "3:59 Itme = unknown",
            "3:67 Comparable = std Comparable",
        ]
    );
}
