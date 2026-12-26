//! The word at the start of a statement, in every kind of body.

use laros_test_support::fuzz::generate::OF_OTHER_LANGUAGES;

use super::forms::{ALL_OF_CODE, ALL_OF_MARKUP, CONSTANTS, SETUP, USES, VALUES};
use super::words::contextual_keywords;
use super::{Form, WORD, assert_ordinary_names};

/// The forms of `parts` in a body between `before` and `after`, each before a line break and
/// another statement.
fn in_a_body(place: &'static str, before: &str, after: &str, parts: &[&[&str]]) -> Vec<Form> {
    let file = |form: &str| format!("{before}\n    {form}\n    g()\n  {after}");
    each_form(place, parts, file)
}

/// The same forms, each last in its body, on one line with its braces.
fn before_a_brace(place: &'static str, before: &str, after: &str, parts: &[&[&str]]) -> Vec<Form> {
    let file = |form: &str| format!("{before} g(); {form} {after}");
    each_form(place, parts, file)
}

fn each_form(place: &'static str, parts: &[&[&str]], file: impl Fn(&str) -> String) -> Vec<Form> {
    let forms = parts.iter().copied().flatten();
    forms
        .map(|form| Form {
            place,
            form: (*form).to_owned(),
            file: file(form),
        })
        .collect()
}

/// Nothing is a keyword in any of a body's forms: none has a type and a name, `mut`, `response` or
/// a `{` straight after the word, which is what makes it one.
const fn never(_: &str, _: &Form) -> bool {
    false
}

#[test]
fn in_a_functions_body() {
    let (place, before) = ("a function's body", "function void f() {");
    let mut forms = in_a_body(place, before, "}\n", ALL_OF_CODE);
    forms.extend(before_a_brace(place, before, "}\n", ALL_OF_CODE));
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn words_of_other_languages() {
    let mut forms = in_a_body(
        "a function's body",
        "function void f() {",
        "}\n",
        ALL_OF_CODE,
    );
    let place = "a component's body";
    forms.extend(in_a_body(place, "component C() {", "}\n", ALL_OF_MARKUP));
    let words: Vec<String> = OF_OTHER_LANGUAGES
        .iter()
        .map(|word| (*word).to_owned())
        .collect();
    assert_ordinary_names(&words, &forms, never);
}

#[test]
fn in_a_stores_function() {
    let (before, after) = ("store S {\n  function void f() {", "}\n}\n");
    let forms = in_a_body("a store's function", before, after, ALL_OF_CODE);
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_a_lambdas_body() {
    let (before, after) = ("function void f() {\n  g(() => {", "})\n}\n");
    let place = "a lambda's body";
    let mut forms = in_a_body(place, before, after, ALL_OF_CODE);
    forms.extend(before_a_brace(place, before, after, ALL_OF_CODE));
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_a_handler_in_markup() {
    let (before, after) = ("component C() {\n  <p on:click=@{() => {", "}}>a</p>\n}\n");
    let forms = in_a_body("a handler in markup", before, after, ALL_OF_CODE);
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_the_blocks_of_a_component_that_hold_code() {
    let mut forms = Vec::new();
    for (place, before) in [
        ("an `effect`", "effect {"),
        ("an `effect`'s `cleanup`", "effect { a } cleanup {"),
    ] {
        let before = format!("component C() {{\n  {before}");
        forms.extend(in_a_body(place, &before, "}\n}\n", ALL_OF_CODE));
    }
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_a_test() {
    let mut forms = in_a_body("a test", "test \"a\" {", "}\n", ALL_OF_CODE);
    let (before, after) = ("test \"a\" {\n  g(() => {", "})\n}\n");
    forms.extend(in_a_body("a lambda in a test", before, after, ALL_OF_CODE));
    // Anywhere inside a `test` the three words are read as its statements, a lambda's block
    // included (Statements → Statements in a test, rule 1).
    let is_a_keyword = |word: &str, _: &Form| matches!(word, "assert" | "mock" | "provide");
    assert_ordinary_names(&contextual_keywords(), &forms, is_a_keyword);
}

#[test]
fn in_a_match_arm() {
    let (before, after) = ("function void f() {\n  match (a) { A => {", "} }\n}\n");
    let mut forms = in_a_body("a `match` arm's block", before, after, ALL_OF_CODE);
    // An arm with no braces is a value, or an `if` or a `for` (Patterns → Grammar).
    for form in [VALUES, USES].concat() {
        for file in [
            format!("function void f() {{ match (a) {{\n    A => {form}\n    _ => {form} }} }}\n"),
            format!(
                "component C() {{\n  <p>@match (a) {{\n    A => {form}\n    _ => 1\n  }}</p>\n}}\n"
            ),
        ] {
            forms.push(Form {
                place: "a `match` arm",
                form: form.to_owned(),
                file,
            });
        }
    }
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_the_bodies_that_produce_markup() {
    let (place, before) = ("a component's body", "component C() {");
    let mut forms = before_a_brace(place, before, "}\n", ALL_OF_MARKUP);
    for (place, before, after) in [
        (place, before, "}\n"),
        ("an `@if`", "component C() {\n  <p>@if (a) {", "}</p>\n}\n"),
        (
            "a branch of an `if` in markup",
            "component C() {\n  if (a) {",
            "}\n}\n",
        ),
    ] {
        forms.extend(in_a_body(place, before, after, ALL_OF_MARKUP));
    }
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn in_an_insertion() {
    let mut forms = Vec::new();
    // An `@{ }` holds constants and then its value (Markup → Attributes, `Insertion`).
    for form in [VALUES, USES].concat() {
        for file in [
            format!("component C() {{\n  <p>@{{{form}}}</p>\n}}\n"),
            format!("component C() {{\n  <p>@{{\n    Todo x = {form}\n    {form}\n  }}</p>\n}}\n"),
            format!("component C() {{\n  <p class=@{{{form}}}>a</p>\n}}\n"),
        ] {
            forms.push(Form {
                place: "an `@{ }`",
                form: form.to_owned(),
                file,
            });
        }
    }
    for form in CONSTANTS {
        forms.push(Form {
            place: "an `@{ }`",
            form: (*form).to_owned(),
            file: format!("component C() {{\n  <p>@{{ {form}; {WORD} }}</p>\n}}\n"),
        });
    }
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}

#[test]
fn at_a_files_top_level() {
    let mut forms = Vec::new();
    for form in SETUP {
        for file in [
            format!("{form}\n"),
            format!("import a from \"a\"\n\n{form}\nTodo x = 1\n{form}\n"),
        ] {
            forms.push(Form {
                place: "a file's top level",
                form: (*form).to_owned(),
                file,
            });
        }
    }
    assert_ordinary_names(&contextual_keywords(), &forms, never);
}
