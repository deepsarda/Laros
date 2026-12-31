//! What generic code can't do with a package: hand it a value whose type mentions a type parameter, because "the
//! compiler must know whether the value is labeled", and read a value from it as such a type, because that's decoded
//! by its type (Language specification → Types → Where a type parameter can't go).

use laros_diagnostics::messages::T038;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::calls_in_a_database_file::DB;
use super::{CHART_KIT, DRAW};

const GENERIC: InProject<'static> = InProject {
    before: "\
import Chart from \"chart-kit\"
record Box<T> { T value }
record Named<T> { string name; T value }",
    ..DRAW
};

/// A row is a part of a generic component.
const CARD: InProject<'static> = InProject {
    path: "ui/card.component.lr",
    item: "Card",
    before: "\
import Chart from \"chart-kit\"
component Card<T>(Chart chart, string title, T value) {",
    after: "}\n",
    beside: &[CHART_KIT],
    without_a_type: &[],
};

fn leaves(ty: &'static str, function: &'static str) -> Says {
    T038::Leaves {
        ty,
        function,
        param: "T",
    }
    .into()
}

fn decoded(call: &'static str, ty: &'static str, function: &'static str) -> Says {
    T038::Decoded { call, ty, function }.into()
}

#[test]
fn a_package_takes_no_value_whose_type_mentions_a_type_parameter() {
    GENERIC.assert_mistakes(vec![
        // The caller knows the type.
        (
            "function Result<void, JsError> draw<T>(Chart chart, T value) { return chart.send(«value») }",
            leaves("T", "draw"),
            "function Result<void, JsError> draw(Chart chart, string value) { return chart.send(value) }",
        ),
        (
            "function Result<void, JsError> draw<T>(Chart chart, T? value) { return chart.send(«value») }",
            leaves("T?", "draw"),
            "function Result<void, JsError> draw(Chart chart, string? value) { return chart.send(value) }",
        ),
        (
            "function Result<void, JsError> draw<T>(Chart chart, List<T> items) { return chart.send(«items») }",
            leaves("List<T>", "draw"),
            "function Result<void, JsError> draw<T>(Chart chart, List<T> items) { return chart.send(items.length) }",
        ),
        (
            "function Result<void, JsError> draw<T>(Chart chart, Box<T> box) { return chart.send(«box») }",
            leaves("Box<T>", "draw"),
            "function Result<void, JsError> draw(Chart chart, Box<string> box) { return chart.send(box) }",
        ),
        // A field with a type of its own is known, whatever `T` is.
        (
            "function Result<void, JsError> draw<T>(Chart chart, Named<T> it) { return chart.send(«it.value») }",
            leaves("T", "draw"),
            "function Result<void, JsError> draw<T>(Chart chart, Named<T> it) { return chart.send(it.name) }",
        ),
        // At the item, and not at the whole list.
        (
            "function Result<void, JsError> draw<T>(Chart chart, T value) { return chart.send([«value»]) }",
            leaves("T", "draw"),
            "function Result<void, JsError> draw(Chart chart, string value) { return chart.send([value]) }",
        ),
        // What a constraint promises says nothing about a label.
        (
            "function Result<void, JsError> draw<T>(Chart chart, T a, T b) where T is Comparable { return chart.send(«a») }",
            leaves("T", "draw"),
            "function Result<void, JsError> draw<T>(Chart chart, T a, T b) where T is Comparable { return chart.send(a.compare(b)) }",
        ),
        // The function that has the `T` is the inner one.
        (
            "function Result<void, JsError> draw(Chart chart, string text) {
  function Result<void, JsError> one<T>(T value) { return chart.send(«value») }
  return one(text)
}",
            leaves("T", "one"),
            "function Result<void, JsError> draw(Chart chart, string text) {
  function Result<void, JsError> one(string value) { return chart.send(value) }
  return one(text)
}",
        ),
    ]);
}

/// The package could call it, to get a `T` or to give it one.
#[test]
fn a_package_takes_no_function_whose_type_mentions_a_type_parameter() {
    GENERIC.assert_mistakes(vec![
        (
            "function Result<void, JsError> draw<T>(Chart chart, T value) { return chart.send(«() => value») }",
            leaves("() => T", "draw"),
            "function Result<void, JsError> draw<T>(Chart chart, Named<T> it) { return chart.send(() => it.name) }",
        ),
        (
            "function Result<void, JsError> draw<T>(Chart chart, string label(T item)) { return chart.send(«label») }",
            leaves("(T) => string", "draw"),
            "function Result<void, JsError> draw(Chart chart, string label(number at)) { return chart.send(label) }",
        ),
    ]);
}

#[test]
fn a_generic_component_gives_a_package_what_it_knows() {
    CARD.assert_mistakes(vec![(
        "  <button on:click=@{() => chart.send(«value»)}>Send</button>",
        leaves("T", "Card"),
        "  <button on:click=@{() => chart.send(title)}>Send</button>",
    )]);
}

/// A database takes a `Pii` as it is, but never a `Password`, and a `T` could be one.
#[test]
fn a_database_takes_no_value_of_an_open_type_either() {
    DB.assert_mistakes(vec![(
        "function void load<T>(T value) { store.run(\"insert\", «value»)? }",
        leaves("T", "load"),
        "function void load(string value) { store.run(\"insert\", value)? }",
    )]);
}

/// "Anything that arrives from another place", "where the decoding happens inside the generic code".
#[test]
fn a_value_of_a_package_is_never_read_as_an_open_type() {
    GENERIC.assert_mistakes(vec![
        (
            "function Result<T, JsError> draw<T>(Chart chart) { return Ok(«chart.raw(\"width\")?») }",
            decoded("chart.raw", "T", "draw"),
            "function Result<number, JsError> draw(Chart chart) { return Ok(chart.raw(\"width\")?) }",
        ),
        (
            "function Result<List<T>, JsError> draw<T>(Chart chart) { return Ok(«chart.raw(\"labels\")?») }",
            decoded("chart.raw", "List<T>", "draw"),
            "function Result<List<string>, JsError> draw(Chart chart) { return Ok(chart.raw(\"labels\")?) }",
        ),
        // The caller reads the value, and the generic function gets it with its type.
        (
            "\
function Result<T, JsError> draw<T>(Chart chart) {
  T value = «chart.raw(\"width\")?»
  return Ok(value)
}",
            decoded("chart.raw", "T", "draw"),
            "\
function T larger<T>(T a, T b) where T is Comparable { return if (a.compare(b) > 0) a else b }
function Result<number, JsError> draw(Chart chart) {
  number value = chart.raw(\"width\")?
  return Ok(larger(value, 1))
}",
        ),
        // One that's in a variable already has the variable's name.
        (
            "\
function Result<T, JsError> draw<T>(Chart chart) {
  JsValue width = chart.raw(\"width\")?
  T value = «width»
  return Ok(value)
}",
            decoded("width", "T", "draw"),
            "\
function Result<number, JsError> draw(Chart chart) {
  JsValue width = chart.raw(\"width\")?
  number value = width
  return Ok(value)
}",
        ),
    ]);
    DB.assert_mistakes(vec![(
        "function T load<T>(string name) { return «store.one(\"select\", name)?» }",
        decoded("store.one", "T", "load"),
        "function Price load(string name) { return store.one(\"select\", name)? }",
    )]);
}
