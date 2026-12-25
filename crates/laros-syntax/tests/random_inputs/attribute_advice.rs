//! What the error of a refused attribute value (`S120`) says to write is right as it stands: read
//! back, with a value for each `…` that stands for one, it has no error. Checked on every random
//! text, and here on values written every way but Laros's.

use laros_diagnostics::{Code, Diagnostic};
use laros_test_support::fuzz::generate::few_tokens;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::invariants::{errors_in_place, errors_of};
use crate::printed::Printer;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 2_000;

/// How many texts one case holds: each is so short that a thread for it alone costs more than its
/// check.
const TEXTS_IN_A_CASE: usize = 10;

const TAGS: &[&str] = &["p", "a", "x", "input", "Card"];

/// Names that take text, code, a function or any of them, on a tag or on a component.
const NAMES: &[&str] = &[
    "a",
    "href",
    "class",
    "class:done",
    "style",
    "field",
    "key",
    "on:click",
    "onclick",
    "onClick",
    "data-a",
];

/// The attribute that `error` says to write, when it's of a refused value: `alt="…"`.
pub(crate) fn advised(error: &Diagnostic, printer: &Printer) -> Option<String> {
    if error.code() != Code::S120 {
        return None;
    }
    let mut words = error.message.words(printer);
    let right = words.find(|(hole, _)| hole == "right");
    Some(right.expect("S120 has the right attribute").1)
}

/// `attribute`, which an error says to write, with a value in the place of each `…` that stands for
/// one: all there is between the quotes, all there is in `@{ }`, what a function there does, or the
/// name behind `class:`. Any other is the reader's own and stays, like the one of `` a=`{…}` ``.
fn filled(attribute: &str) -> String {
    let (name, value) = attribute.split_once('=').unwrap_or((attribute, ""));
    let name = name.replace(":…", ":x");
    if value == "\"…\"" {
        return format!("{name}=\"x\"");
    }
    let value = value
        .replace("@{…}", "@{x}")
        .replace("@{() => …}", "@{() => x}");
    format!("{name}={value}")
}

/// Whether the attribute's name has a letter outside ASCII, which has an error of its own.
fn has_foreign_letter(attribute: &str) -> bool {
    let name = attribute.split('=').next().unwrap_or_default();
    !name.is_ascii()
}

/// The attribute `advised`, which an error says to write, parses with no error.
pub(crate) fn check_attribute_advice(advised: &str) -> Result<(), Failure> {
    let attribute = filled(advised);
    if has_foreign_letter(&attribute) {
        return Ok(());
    }
    let written = format!("<x {attribute}/>");
    let errors = errors_in_place("content", &written);
    let Some((code, message, _)) = errors.first() else {
        return Ok(());
    };
    Err(Failure::new(
        "an attribute that an error says to write has no error",
        format!("{code:?} in it"),
        format!("{advised}\n{written}\n{message}"),
    ))
}

/// A value written in no way that Laros has, or now and then in one it does.
fn value(rng: &mut Rng) -> String {
    let count = rng.between(1, 3);
    let tokens = few_tokens(rng, count);
    let (open, close) = *rng.pick(&[
        ("", ""),
        ("", ""),
        ("'", "'"),
        ("`", "`"),
        ("“", "”"),
        ("{", "}"),
        ("${", "}"),
        ("{() => ", "}"),
        ("() => ", ""),
        ("f(", ")"),
        ("[", "]"),
        ("a{", "}b"),
        ("'a @{", "}'"),
    ]);
    format!("{open}{tokens}{close}")
}

fn refused_values(rng: &mut Rng) -> Input {
    let files = (0..TEXTS_IN_A_CASE).map(|_| {
        let (tag, name, value) = (rng.pick(TAGS), rng.pick(NAMES), value(rng));
        let text = format!("component C() {{\n  <{tag} {name}={value}>b</{tag}>\n}}\n");
        ("file".to_owned(), text)
    });
    Input {
        files: files.collect(),
    }
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let (parsed, errors) = errors_of(entry, text);
        let printer = Printer::new(&parsed, text);
        for error in &errors {
            if let Some(attribute) = advised(error, &printer) {
                check_attribute_advice(&attribute)?;
                exercised.push("a refused value");
                if attribute.contains("@{") && !attribute.contains('…') {
                    exercised.push("code written out");
                }
            }
        }
    }
    Ok(exercised)
}

#[test]
fn the_attribute_that_a_refused_values_error_says_to_write_parses_with_no_error() {
    let summary = Fuzz::new("refused attribute values", CASES).run(refused_values, check);
    // Each is counted once an error, and a case holds ten texts: a tenth of them, and a twentieth.
    summary.assert_share("a refused value", 1);
    summary.assert_share("code written out", 2);
}

/// The attribute that the error of a tag with `attribute` says to write.
fn advice_of(attribute: &str) -> String {
    let text = format!("<x {attribute}/>");
    let (parsed, errors) = errors_of("content", &text);
    let refused = errors.iter().find(|error| error.code() == Code::S120);
    let refused = refused.unwrap_or_else(|| panic!("no S120 in {text:?}: {errors:?}"));
    advised(refused, &Printer::new(&parsed, &text)).expect("an attribute to write")
}

#[test]
fn a_placeholder_of_the_advice_gets_a_value_and_the_readers_own_stays() {
    for (written, right, filled_in) in [
        ("a=`{…}`", "a=\"{…}\"", "a=\"{…}\""),
        ("a='b … c'", "a=\"b … c\"", "a=\"b … c\""),
        ("a={f(\"…\")}", "a=@{f(\"…\")}", "a=@{f(\"…\")}"),
        ("a={b c}", "a=@{…}", "a=@{x}"),
        ("a=`{…} ${b c}`", "a=\"{…} @{…}\"", "a=\"{…} @{x}\""),
        (
            "on:click={b c}",
            "on:click=@{() => …}",
            "on:click=@{() => x}",
        ),
        ("class={{ a b }}", "class:…=@{…}", "class:x=@{x}"),
        ("a=`${b`", "a=\"…\"", "a=\"x\""),
    ] {
        assert_eq!(advice_of(written), right, "{written}");
        assert_eq!(filled(right), filled_in, "{written}");
        let checked = check_attribute_advice(right);
        assert!(checked.is_ok(), "{written}: {checked:?}");
    }
}

/// The check fails for an advice that can't be written as it stands, also where a `…` is at fault. One
/// that stands for a whole value in code isn't: a tag's content, read alone as an example of the spec is,
/// may leave code out that way.
#[test]
fn an_advice_that_has_an_error_is_found() {
    assert_eq!(advice_of("a='b'"), "a=\"b\"");
    for advice in [
        "a='…'",
        "a={…}",
        "a=…",
        "a=\"{ x }\"",
        "a=@{… b}",
        "a=\"b @{c …}\"",
    ] {
        let checked = check_attribute_advice(advice);
        assert!(checked.is_err(), "{advice}");
    }
}
