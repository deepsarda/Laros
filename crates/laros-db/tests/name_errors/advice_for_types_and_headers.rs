//! What the advice says to write for a type or a header of another language, written there, leaves a
//! program with no error: "its advice is what works in Laros" (Language specification →
//! Declarations → Scope). The programs here use what's declared, so a type that's lost, or a
//! function without its parameters, would leave an unknown name.

use crate::advice_put_into_the_program::{Advised, assert_advice_works};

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

/// `ChangeEvent` comes from a package here, and `dom` and `Markup` are there in every file.
#[test]
fn a_browsers_type_in_the_brackets_of_a_parameters_a_fields_or_a_values_type() {
    let place = (
        LR,
        concat!(
            "import { ChangeEvent } from \"some-package\"\n",
            "function void show(ChangeEvent<number> a) { log.info(a) }\n",
            "function Map<string, dom.HTMLElement> all() { return {} }\n",
            "§\n",
        ),
    );
    assert_works(
        place,
        &[
            [
                "function void f(a: ChangeEvent<HTMLInputElement>) { log.info(a) }",
                "ChangeEvent<dom.HTMLInputElement> a",
                "function void f(ChangeEvent<dom.HTMLInputElement> a) { log.info(a) }",
            ],
            [
                "function void f(a: Map<string, HTMLElement>) { log.info(a) }",
                "Map<string, dom.HTMLElement> a",
                "function void f(Map<string, dom.HTMLElement> a) { log.info(a) }",
            ],
            [
                "function void f(a: Array<ReactNode>) { log.info(a) }",
                "List<Markup> a",
                "function void f(List<Markup> a) { log.info(a) }",
            ],
            [
                "function void f(a: Array<Array<HTMLElement>>) { log.info(a) }",
                "List<List<dom.HTMLElement>> a",
                "function void f(List<List<dom.HTMLElement>> a) { log.info(a) }",
            ],
            [
                "const f = (a: Map<HTMLElement, ChangeEvent<HTMLInputElement>>) => { log.info(a) }",
                "function void f(Map<dom.HTMLElement, ChangeEvent<dom.HTMLInputElement>> a)",
                "function void f(Map<dom.HTMLElement, ChangeEvent<dom.HTMLInputElement>> a) { log.info(a) }",
            ],
            [
                "record Row { a: Array<HTMLElement> }",
                "List<dom.HTMLElement> a",
                "record Row { List<dom.HTMLElement> a }",
            ],
            [
                "function void f() { const a: Map<string, HTMLElement> = all(); log.info(a) }",
                "Map<string, dom.HTMLElement> a",
                "function void f() { Map<string, dom.HTMLElement> a = all(); log.info(a) }",
            ],
        ],
    );
}

#[test]
fn a_browsers_type_in_the_brackets_of_a_props_or_a_states_type() {
    let place = (
        COMPONENT,
        "§\nfunction List<dom.HTMLElement> all() { return [] }\n",
    );
    assert_works(
        place,
        &[
            [
                "component Card(a: Array<ReactNode>) { <p>@{a.length}</p> }",
                "List<Markup> a",
                "component Card(List<Markup> a) { <p>@{a.length}</p> }",
            ],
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
            [
                "component Card() {\n  const [a, setA] = useState<Array<HTMLElement>>([])\n  <p>@{a.length}</p>\n}",
                "mut List<dom.HTMLElement> a = []",
                "component Card() {\n  mut List<dom.HTMLElement> a = []\n  <p>@{a.length}</p>\n}",
            ],
            [
                "component Card() {\n  const [a, setA] = useState<Array<HTMLElement>>(all())\n  <p>@{a.length}</p>\n}",
                "mut List<dom.HTMLElement> a = …",
                "component Card() {\n  mut List<dom.HTMLElement> a = all()\n  <p>@{a.length}</p>\n}",
            ],
        ],
    );
}

/// The type of a call isn't told, so its `…` is filled in here, and a comparison is a `boolean`.
#[test]
fn a_value_with_type_arguments_beside_one_that_compares() {
    let place = (
        LR,
        concat!(
            "function Map<K, V> make<K, V>(number n) { return {} }\n",
            "function void f(number a, number b) {\n  §\n  log.info(m)\n}\n",
        ),
    );
    assert_works(
        place,
        &[
            [
                "const m = make<string, number>(1)",
                "… m",
                "Map<string, number> m = make<string, number>(1)",
            ],
            [
                "let m = [make<string, number>(1)]",
                "mut List<…> m",
                "mut List<Map<string, number>> m = [make<string, number>(1)]",
            ],
            ["const m = a < b", "boolean m", "boolean m = a < b"],
            [
                "const m = [a < b, b > a]",
                "List<boolean> m",
                "List<boolean> m = [a < b, b > a]",
            ],
        ],
    );
}

/// `Comparable` is built in, and `Named` the file's own.
#[test]
fn a_bound_on_a_functions_type_parameter() {
    let place = (
        LR,
        "interface Named { function string name() }\n§\nfunction void g() { log.info(first([1, 2])) }\n",
    );
    let comparable = "function T? first<T>(List<T> l) where T is Comparable";
    let both = "function T? first<T>(List<T> l) where T is Comparable, T is Named";
    let rows: Vec<_> = [
        (
            "function T? first<T extends Comparable>(List<T> l)",
            comparable,
        ),
        ("function T? first<T: Comparable>(List<T> l)", comparable),
        (
            "function first<T extends Comparable>(l: T[]): T | null",
            comparable,
        ),
        (
            "function T? first<T extends Comparable & Named>(List<T> l)",
            both,
        ),
        (
            "function first<T extends Comparable & Named>(l: Array<T>): T | null",
            both,
        ),
    ]
    .iter()
    .map(|(header, right)| {
        let body = "{ return l[0] }";
        (
            format!("{header} {body}"),
            *right,
            format!("{right} {body}"),
        )
    })
    .collect();
    let rows: Vec<_> = rows
        .iter()
        .map(|(written, advice, followed)| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect();
    assert_advice_works(&rows);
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

#[test]
fn a_tuple_with_a_name() {
    let nine = "record Pair { string first; string second; string third; string fourth; string fifth; string sixth; string seventh; string eighth; number item9 }";
    let two = "record Pair { string first; number second }";
    let nullable = "record Pair { List<string> first; number? second }";
    assert_works(
        (
            LR,
            "§\nfunction void f(Pair a) { log.info(a.first, a.second) }\n",
        ),
        &[
            ["type Pair = [string, number]", two, two],
            ["type Pair = [string[], number | null]", nullable, nullable],
            [
                "type Pair = [string, string, string, string, string, string, string, string, number]",
                nine,
                nine,
            ],
        ],
    );
}

/// The body reads the parameters, so advice without them would leave two unknown names.
#[test]
fn a_function_of_another_language_with_parameters() {
    let place = (LR, "§\nfunction void g() { add(1, 2) }\n");
    let typed = "function void add(number a, number b)";
    let right = "function void add(number a, number b) { log.info(a, b) }";
    assert_works(
        place,
        &[
            [
                "fn add(a: number, b: number) { log.info(a, b) }",
                typed,
                right,
            ],
            ["func add(a int, b int) { log.info(a, b) }", typed, right],
            ["def add(a: int, b: int) { log.info(a, b) }", typed, right],
            [
                "def add(a, b) { log.info(a, b) }",
                "function void add(… a, … b)",
                right,
            ],
            [
                "fn add(a: number, b: number) -> number { return a }",
                "function number add(number a, number b)",
                "function number add(number a, number b) { return a }",
            ],
        ],
    );
}

/// A class gives a record for its data and an `impl` for its methods, whatever word stands before it.
#[test]
fn a_class_with_words_before_it() {
    let record = "record Cart { … }";
    let followed = "record Cart { number n }\nimpl Cart { function number one() { return 1 } }";
    assert_works(
        (LR, "§\nfunction void f(Cart a) { log.info(a) }\n"),
        &[
            ["public class Cart { }", record, followed],
            ["sealed class Cart { }", record, followed],
            ["open class Cart { }", record, followed],
            ["final class Cart { }", record, followed],
            ["static class Cart { }", record, followed],
            ["public final class Cart { }", record, followed],
            [
                "data class Cart(val n: Int)",
                "record Cart { number n }",
                "record Cart { number n }",
            ],
        ],
    );
    assert_works(
        (LR, "§\nrecord Square { number side }\n"),
        &[[
            "abstract class Shape { }",
            "interface Shape { … }",
            concat!(
                "interface Shape { function number area() }\n",
                "impl Shape for Square { function number area() { return 1 } }",
            ),
        ]],
    );
}
