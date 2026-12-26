//! What the advice says to write for a type or a header of another language, written there, leaves a
//! program with no error: "its advice is what works in Laros" (Language specification →
//! Declarations → Scope). The programs here use what's declared, so a type that's lost, or a
//! function without its parameters, would leave an unknown name.

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::assert_no_errors;

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The rows of one `place`: what's written, the code of the advice, and what's written then.
#[track_caller]
fn assert_works(place: (&str, &str), rows: &[[&str; 3]]) {
    let rows: Vec<_> = rows
        .iter()
        .map(|&[written, advice, followed]| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect();
    assert_advice_works(&rows);
}

#[test]
fn a_browsers_type_in_the_brackets_of_a_props_type() {
    assert_works(
        (COMPONENT, "§\n"),
        &[
            [
                "component Card({ a }: { a: Map<string, HTMLElement> }) { <p>@{a.length}</p> }",
                "component Card(Map<string, dom.HTMLElement> a)",
                "component Card(Map<string, dom.HTMLElement> a) { <p>@{a.length}</p> }",
            ],
            [
                "function Card({ a }: { a: Array<ReactNode> }) { return <p>@{a.length}</p> }",
                "component Card(List<Markup> a)",
                "component Card(List<Markup> a) { <p>@{a.length}</p> }",
            ],
        ],
    );
}

/// Right as they stand: a value beside its type, whose name or whose own type arguments stand in brackets,
/// and a comparison, whose `<` opens none.
#[test]
fn a_typed_value_with_type_arguments_or_with_a_comparison_has_no_error() {
    for declaration in [
        "Map<string, number> m = make<string, number>(1)",
        "mut List<Map<string, number>> m = [make<string, number>(1)]",
        "boolean m = a < b",
        "List<boolean> m = [a < b, b > a]",
        "Map<string, dom.HTMLElement> m = make<string, dom.HTMLElement>(1)",
        "mut List<dom.HTMLElement> m = []",
        "Map<dom.HTMLElement, dom.Event> m = {}",
    ] {
        println!("{declaration}");
        let file = format!(
            "function Map<K, V> make<K, V>(number n) {{ return {{}} }}\nfunction void f(number a, number b) {{\n  {declaration}\n  log.info(m, a, b)\n}}\n"
        );
        assert_no_errors(&[(LR, &file)]);
    }
}

/// "A record, a union and a component can't" have a `where` (Types → Generics, rule 2).
#[test]
fn a_bound_on_the_type_parameter_of_a_record_a_union_or_a_component() {
    let named = "interface Named { function string name() }\n§\n";
    assert_works(
        (LR, named),
        &[
            [
                "record Box<T extends Named> { T item }",
                "extends Named",
                "record Box<T> { T item }",
            ],
            [
                "record Box<A extends Named, B: Comparable> { A a; B b }",
                "Box<A, B>",
                "record Box<A, B> { A a; B b }",
            ],
            [
                "union Box<T: Named> = Some(T value) | None",
                ": Named",
                "union Box<T> = Some(T value) | None",
            ],
        ],
    );
    assert_works(
        (COMPONENT, named),
        &[
            [
                "component Box<T extends Named>(List<T> l) { <p>@{l.length}</p> }",
                "extends Named",
                "component Box<T>(List<T> l) { <p>@{l.length}</p> }",
            ],
            [
                "component Box<A extends Named, B extends Comparable>(List<A> a, List<B> b) { <p>@{a.length}@{b.length}</p> }",
                "Box<A, B>",
                "component Box<A, B>(List<A> a, List<B> b) { <p>@{a.length}@{b.length}</p> }",
            ],
        ],
    );
}
