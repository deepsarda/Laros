//! What the error of a refused attribute value (`S120`) says to write is right as it stands: read
//! back, with a value for each `…` that stands for one, it has no error. Checked on every random
//! text, and here on values written every way but Laros's.

use laros_diagnostics::{Code, Diagnostic};
use laros_syntax::{Parse, validate};
use laros_test_support::fuzz::generate::few_tokens;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::invariants::{errors_in_place, file, parse};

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
fn advised<'a>(error: &Diagnostic, fix: &'a str) -> Option<&'a str> {
    if error.code != Code::S120 {
        return None;
    }
    let attribute = fix
        .strip_prefix("Write `")
        .and_then(|f| f.strip_suffix("`."));
    Some(attribute.unwrap_or_else(|| panic!("the fix of S120 isn't one attribute: {fix}")))
}

/// Whether the attribute's name has a letter outside ASCII, which has an error of its own.
fn has_foreign_letter(attribute: &str) -> bool {
    let name = attribute.split('=').next().unwrap_or_default();
    !name.is_ascii()
}

/// The attribute that `error`, whose fix line is `fix`, says to write parses with no error.
pub(crate) fn check_attribute_advice(error: &Diagnostic, fix: &str) -> Result<(), Failure> {
    let Some(attribute) = advised(error, fix).filter(|a| !has_foreign_letter(a)) else {
        return Ok(());
    };
    let written = format!("<x {}/>", attribute.replace('…', "x"));
    let errors = errors_in_place("content", &written);
    let Some((code, message, _)) = errors.first() else {
        return Ok(());
    };
    Err(Failure::new(
        "an attribute that an error says to write has no error",
        format!("{code:?} in it"),
        format!("{fix}\n{written}\n{message}"),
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
        let parsed: Parse = parse(entry, &file(), text);
        let mut errors = parsed.errors().to_vec();
        errors.extend(validate(&file(), &parsed.syntax()));
        for error in &errors {
            let fix = error.code.fix_in(&error.args, &parsed);
            check_attribute_advice(error, &fix)?;
            if let Some(attribute) = advised(error, &fix) {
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
