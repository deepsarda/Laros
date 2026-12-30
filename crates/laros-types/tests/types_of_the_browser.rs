//! The data behind `dom` (API reference → 12.6 The `dom` module), `types.txt`: a line for each type of the browser, with
//! its name, a tab, and what it has. A program reads only the lines that it needs, so one that's broken would show up
//! only in the project that uses it. This reads them all.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::FilePath;
use laros_oxc::js::{JsObject, JsType};
use laros_types::PackageTypes;
use serde_json::Value;

/// The types without a line that the browser's types name. TypeScript declares those of JavaScript in files of their own,
/// and a `Blob` or a `File` is Laros's `Upload`.
const WITHOUT_A_LINE: [&str; 28] = [
    "Array",
    "ArrayBuffer",
    "ArrayBufferLike",
    "ArrayBufferView",
    "ArrayIterator",
    "AsyncIteratorObject",
    "Blob",
    "BuiltinIteratorReturn",
    "Date",
    "Error",
    "File",
    "FileList",
    "Float32Array",
    "Float64Array",
    "Function",
    "Int32Array",
    "Iterable",
    "IteratorObject",
    "Map",
    "Promise",
    "PromiseLike",
    "ReadonlyArray",
    "ReadonlyMap",
    "ReadonlySet",
    "Set",
    "Uint32Array",
    "Uint8Array",
    "Uint8ClampedArray",
];

/// Each line's name and what stands behind it, in the order of the file. Two lines in front say where it's from.
fn lines() -> Vec<(&'static str, &'static str)> {
    let mut lines = include_str!("../src/packages/dom/types.txt").lines();
    assert!(lines.by_ref().take(2).all(|line| line.starts_with("# ")));
    let name_and_type = |line: &'static str| line.split_once('\t').ok_or(line);
    let lines: Result<Vec<_>, _> = lines.map(name_and_type).collect();
    lines.expect("a tab behind the name")
}

/// A name is looked up by halves, so one that's out of its order isn't found, and neither is a second line for one.
#[test]
fn the_names_are_in_their_order_and_each_is_there_once() {
    let names: Vec<_> = lines().into_iter().map(|(name, _)| name).collect();
    let in_order: Vec<_> = names
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    assert!(names.len() > 2_000, "only {} types", names.len());
    assert_eq!(names, in_order);
}

#[test]
fn every_line_is_a_type_that_a_program_can_name() {
    let is_read = |name: &str| {
        let file = FilePath::new(&format!(".laros/dom/{name}")).ok()?;
        PackageTypes::of_browser(&file)
    };
    let unread: Vec<_> = lines()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| is_read(name).is_none())
        .collect();
    assert_eq!(unread, Vec::<&str>::new());
}

/// Reading passes over a word that it doesn't know, like `rest` once that's called something else.
#[test]
fn reading_a_line_passes_over_nothing_in_it() {
    let mut passed_over = Vec::new();
    for (name, json) in lines() {
        let read = match serde_json::from_str::<JsType>(json) {
            Ok(ty) => serde_json::to_value(ty),
            Err(_) => serde_json::to_value(serde_json::from_str::<JsObject>(json).expect(name)),
        };
        let line: Value = serde_json::from_str(json).expect(name);
        if !has_all_of(&read.expect(name), &line) {
            passed_over.push(name);
        }
    }
    assert_eq!(passed_over, Vec::<&str>::new());
}

/// Whether everything in `line` is in `read` too, which also writes out what a line leaves off.
fn has_all_of(read: &Value, line: &Value) -> bool {
    match (read, line) {
        (Value::Object(read), Value::Object(line)) => line
            .iter()
            .all(|(name, it)| read.get(name).is_some_and(|read| has_all_of(read, it))),
        (Value::Array(read), Value::Array(line)) => {
            read.len() == line.len() && read.iter().zip(line).all(|(read, it)| has_all_of(read, it))
        }
        _ => read == line,
    }
}

/// Nothing would be known of a type that has no line, so a mistake with it would have no error.
#[test]
fn every_type_that_a_line_names_has_a_line_or_is_one_that_laros_knows_without_it() {
    let lines = lines();
    let mut named = BTreeMap::new();
    for &(name, json) in &lines {
        let line = serde_json::from_str(json).expect(name);
        names_in(&line, &mut |it| {
            named.entry(it.to_owned()).or_insert(name);
        });
    }
    for (name, _) in &lines {
        named.remove(*name);
    }
    let without_a_line: Vec<_> = named.keys().map(String::as_str).collect();
    assert_eq!(
        without_a_line, WITHOUT_A_LINE,
        "each, and a line that names it: {named:#?}"
    );
}

/// Hands on the `name` of each `{ "named": { "name": … } }` in `json`.
fn names_in(json: &Value, found: &mut impl FnMut(&str)) {
    match json {
        Value::Object(fields) => {
            if let Some(name) = fields.get("named").and_then(|it| it.get("name")?.as_str()) {
                found(name);
            }
            fields.values().for_each(|it| names_in(it, found));
        }
        Value::Array(items) => items.iter().for_each(|it| names_in(it, found)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
