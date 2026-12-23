//! No file is wrong in silence: when anything in its tree is wrong, by the tree alone
//! ([`crate::wrong_parts`]), it has an error. Checked on every random text, and here on texts
//! with one mistake or two, since in a text with many the error of one hides that another has
//! none: well-formed text broken once or twice, and a few tokens of any kind in each place code
//! can stand.

use laros_diagnostics::Diagnostic;
use laros_syntax::{SyntaxElement, SyntaxNode, validate};
use laros_test_support::fuzz::generate::few_tokens;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng, mutate};

use crate::invariants::{ENTRIES, entry_named, file, parse};
use crate::well_formed::well_formed;
use crate::wrong_parts::wrong_part;

/// Cases per run, each sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides
/// them.
const BROKEN_CASES: usize = 3_000;
const FEW_TOKENS_CASES: usize = 2_000;

/// How many texts of a few tokens one case holds: each is so short that a thread for it alone
/// costs more than its check.
const TEXTS_IN_A_CASE: usize = 10;

/// The places a few tokens are put: the text before them, and after.
#[rustfmt::skip]
const PLACES: &[(&str, &str)] = &[
    ("", "\n"),
    ("number x = 1 ", "\nnumber y = 2\n"),
    ("function void f() {\n  ", "\n}\n"),
    ("function void f() {\n  number x = 30 ", "\n}\n"),
    ("function void f() {\n  g() ", "\n  h()\n}\n"),
    ("function void f() {\n  g(1 ", ")\n}\n"),
    ("function void f() {\n  if (a ", ") { g() }\n}\n"),
    ("function void f() {\n  match (a) {\n    A => 1 ", "\n    _ => 2\n  }\n}\n"),
    ("function void f(number a ", ") {}\n"),
    ("function void f() ", " {}\n"),
    ("record R {\n  string a ", "\n  string b\n}\n"),
    ("union U = A ", " | B\n"),
    ("interface I {\n  function void f() ", "\n}\n"),
    ("import { a ", " } from \"~/a\"\n"),
    ("store S {\n  mut number x = 1 ", "\n}\n"),
    ("tokens {\n  color {\n    a: \"red\" ", "\n  }\n}\n"),
    ("config {\n  a: 1 ", "\n}\n"),
    ("component C() {\n  ", "\n}\n"),
    ("component C() {\n  <p>a</p> ", "\n}\n"),
    ("component C() {\n  <p class=\"a\" ", ">b</p>\n}\n"),
    ("component C() {\n  <p>a ", "</p>\n}\n"),
    ("component C() {\n  <p>@{a ", "}</p>\n}\n"),
    ("component C() {\n  <p class=@{a ", "}>b</p>\n}\n"),
    ("component C() {\n  <p>@if (a) { <i>b</i> ", " }</p>\n}\n"),
    ("component C() {\n  style { p { color: red ", "; } }\n}\n"),
    // Inside a declaration's head.
    ("import ", "\n"),
    ("import { a } ", "\n"),
    ("export ", "\n"),
    ("function ", "\n"),
    ("function ", " g() {}\n"),
    ("function void ", "\n"),
    ("function void f", "\n"),
    ("function void f() ", "\n"),
    ("record ", "\n"),
    ("record R ", "\n"),
    ("union ", "\n"),
    ("union U ", "\n"),
    ("union U = ", "\n"),
    ("type ", "\n"),
    ("type T ", "\n"),
    ("type T = ", "\n"),
    ("interface I ", "\n"),
    ("impl I ", "\n"),
    ("component ", "\n"),
    ("component C", "\n"),
    ("component C() ", "\n"),
    ("store S ", "\n"),
    ("collection C ", "\n"),
    ("mut ", "\n"),
    ("number x ", "\n"),
    ("number x = ", "\n"),
];

/// `root`, the tree of a text read through `entry`, has nothing wrong in it unless there are
/// `errors`.
pub(crate) fn check_not_silent(
    entry: &str,
    root: &SyntaxNode,
    errors: &[Diagnostic],
) -> Result<(), Failure> {
    if !errors.is_empty() {
        return Ok(());
    }
    let Some((what, at)) = wrong_part(root, entry != "file") else {
        return Ok(());
    };
    let text = match &at {
        SyntaxElement::Node(node) => node.text().to_string(),
        SyntaxElement::Token(token) => token.text().to_owned(),
    };
    Err(Failure::new(
        "a file with something wrong in its tree has an error",
        what,
        format!("{:?} at {:?}: {text:?}", at.kind(), at.text_range()),
    ))
}

/// Well-formed text with one or two edits.
fn broken_once_or_twice(rng: &mut Rng) -> Input {
    let mut input = well_formed(rng);
    let count = rng.between(1, 2);
    for (_, text) in &mut input.files {
        *text = mutate(rng, text, count);
    }
    input
}

/// [`TEXTS_IN_A_CASE`] texts, each with one to three tokens in one of [`PLACES`].
fn few_tokens_somewhere(rng: &mut Rng) -> Input {
    let files = (0..TEXTS_IN_A_CASE).map(|_| {
        let (before, after) = *rng.pick(PLACES);
        let count = rng.between(1, 3);
        let tokens = few_tokens(rng, count);
        ("file".to_owned(), format!("{before}{tokens}{after}"))
    });
    Input {
        files: files.collect(),
    }
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let parsed = parse(entry, &file(), text);
        let root = parsed.syntax();
        let mut errors = parsed.errors().to_vec();
        errors.extend(validate(&file(), &root));
        check_not_silent(entry, &root, &errors)?;
        exercised.push(entry_named(entry));
        if wrong_part(&root, entry != "file").is_some() {
            exercised.push("something wrong in the tree");
        }
        if errors.len() == 1 {
            exercised.push("one error");
        }
    }
    Ok(exercised)
}

#[test]
fn well_formed_text_broken_once_or_twice_is_never_wrong_in_silence() {
    let summary =
        Fuzz::new("nearly well-formed syntax", BROKEN_CASES).run(broken_once_or_twice, check);
    for entry in ENTRIES {
        summary.assert_share(entry, 30);
    }
    summary.assert_share("something wrong in the tree", 3);
    summary.assert_share("one error", 5);
}

#[test]
fn a_few_tokens_anywhere_are_never_wrong_in_silence() {
    let summary =
        Fuzz::new("a few tokens anywhere", FEW_TOKENS_CASES).run(few_tokens_somewhere, check);
    // Each is counted once a text, so at least one text in ten.
    summary.assert_share("something wrong in the tree", 1);
    summary.assert_share("one error", 1);
}

/// A piece of a file on its own is held to what separates its items in the braces it stands in: a
/// `,` or a line break in the config, a line break or a `;` between arms and between a file's items.
#[test]
fn items_on_their_own_are_separated_as_they_are_in_braces() {
    let separated = [
        ("config", "a: 1, b: 2,"),
        ("config", "a: 1\nb: 2"),
        ("config", "g { d: [] },\n"),
        ("match arms", "A => 1; B => 2"),
        ("file", "Todo a = 1; Todo b = 2;"),
    ];
    let wrong = [
        ("config", ", a: 1"),
        ("config", "a: 1,, b: 2"),
        ("config", "a: 1 b: 2"),
        ("config", ","),
        ("match arms", "A => 1;; B => 2"),
        ("match arms", "; A => 1"),
        ("file", "Todo a = 1;; Todo b = 2"),
        ("file", "; Todo a = 1"),
    ];
    let is_wrong = |entry: &str, text: &str| {
        let root = parse(entry, &file(), text).syntax();
        wrong_part(&root, entry != "file").is_some()
    };
    let mistaken = |is: bool, cases: &[(&'static str, &'static str)]| -> Vec<_> {
        let of = cases
            .iter()
            .filter(|(entry, text)| is_wrong(entry, text) == is);
        of.copied().collect()
    };
    assert_eq!(mistaken(true, &separated), []);
    assert_eq!(mistaken(false, &wrong), []);
}
