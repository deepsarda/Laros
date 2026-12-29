//! A type argument that neither the arguments nor the expected type give is an error (Language specification →
//! Types → The expected type, rule 2). Where an argument has a mistake of its own, that mistake is the reason,
//! and only it has an error.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, T013, T014};

use crate::lost_parts::{errors_of_all_stages, unmarked};

const PATH: &str = "lib/a.lr";

const HEAD: &str = "record User { string name }
function T? first<T>(List<T> list) { return list.first }
function T same<T>(T value) { return value }
function List<T> none<T>() { return [] }
function T? smallest<T>(List<T> list) where T is Comparable { return list.first }
function string orNothing(string? text) { return text ?? \"\" }
";

/// A value with its errors at the `«…»`, in order. Nothing expects a type where it stands.
type Value = (&'static str, Vec<Message>);

#[track_caller]
fn assert_errors(values: &[Value]) {
    let mut wrong = Vec::new();
    for (value, messages) in values {
        let marked =
            format!("{HEAD}function void f(User user) {{ log.info(\"v\", v: {value}) }}\n");
        let (text, expected) = unmarked(PATH, &marked, messages);
        let found = errors_of_all_stages(PATH, &text);
        if found != expected {
            wrong.push(format!("{value} has {found:#?}\n  and not {expected:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

fn not_there(name: &str) -> Message {
    F007::UnknownOrAText { name }.into()
}

fn left_open(callee: &str) -> Message {
    T013::UninferredTypeParam { callee, param: "T" }.into()
}

#[test]
fn a_type_parameter_that_nothing_gives_has_one_error_also_inside_another_call() {
    assert_errors(&[
        ("«first([])»", vec![left_open("first")]),
        ("«none()»", vec![left_open("none")]),
        ("«same(null)»", vec![left_open("same")]),
        ("same(«first([])»)", vec![left_open("first")]),
        ("same(same(«none()»))", vec![left_open("none")]),
        ("«smallest([])»", vec![left_open("smallest")]),
    ]);
}

#[test]
fn an_argument_with_a_mistake_of_its_own_has_that_error_alone() {
    let nmae = || {
        T014::Near {
            ty: "User",
            name: "nmae",
            near: "name",
        }
        .into()
    };
    assert_errors(&[
        ("first(«missing»)", vec![not_there("missing")]),
        ("first([«missing»])", vec![not_there("missing")]),
        ("first(«user.nmae»)", vec![nmae()]),
        ("first([«user.nmae»])", vec![nmae()]),
        ("same(first(«missing»))", vec![not_there("missing")]),
        ("same(same(first([«missing»])))", vec![not_there("missing")]),
        ("smallest(«missing»)", vec![not_there("missing")]),
        // A function of the library.
        ("untrack(«missing»)", vec![not_there("missing")]),
    ]);
}

/// Only a mistake inside the call is the reason. One beside it says nothing about its type parameter.
#[test]
fn a_mistake_beside_the_call_leaves_it_its_own_error() {
    let both = || vec![not_there("missing"), left_open("first")];
    assert_errors(&[
        ("[«missing», «first([])»]", both()),
        ("«missing», w: «first([])»", both()),
        ("first([«missing»]), w: «first([])»", both()),
    ]);
}

#[test]
fn a_type_parameter_has_no_error_where_an_argument_a_written_type_or_the_expected_type_gives_it() {
    assert_errors(&[
        ("first([1])", vec![]),
        ("smallest([2, 1])", vec![]),
        ("same(first([1]))", vec![]),
        ("first<number>([])", vec![]),
        ("same<number?>(null)", vec![]),
        ("none<string>()", vec![]),
        ("orNothing(first([]))", vec![]),
        ("orNothing(same(null))", vec![]),
    ]);
}
