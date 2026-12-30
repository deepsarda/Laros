//! Well-formed text parses with no error: files of every shape and every kind of snippet,
//! written from the Language specification's own grammar and roughened by nothing. A parser
//! that refuses a form the spec allows fails here.

use laros_syntax::SyntaxKind;
use laros_test_support::fuzz::generate::{Roughness, Shape, snippet, source};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::invariants::{ENTRIES, entry_named, errors_in_place, file, parse};
use crate::silent::check_not_silent;

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it. There are enough for
/// [`crate::words_after`]: the rarest pair it counts is in them about 15 times, so no change to the generator makes it
/// miss one by chance.
pub(crate) const CASES: usize = 5_000;

/// The name of the run, which picks its texts.
pub(crate) const NAME: &str = "well-formed syntax";

/// Every shape a well-formed file can have: soup has no grammar.
const SHAPES: [Shape; 9] = [
    Shape::Ordinary,
    Shape::Server,
    Shape::Component,
    Shape::Page,
    Shape::Layout,
    Shape::Test,
    Shape::Store,
    Shape::Tokens,
    Shape::Config,
];

pub(crate) fn well_formed(rng: &mut Rng) -> Input {
    if rng.below(10) < 7 {
        let shape = *rng.pick(&SHAPES);
        return Input::one("file", source(rng, shape, Roughness::SMOOTH));
    }
    let (entry, kind) = *rng.pick(&crate::generated::SNIPPETS);
    Input::one(entry, snippet(rng, kind, Roughness::SMOOTH))
}

/// No error at all: not from the parser, and not from the structure of what it read. And nothing in
/// the tree is wrong either, which a parser that misreads a form in silence shows. The other
/// properties are checked on well-formed text too, as part of [`crate::generated`].
pub(crate) fn check_well_formed(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        exercised.push(entry_named(entry));
        if let Some((code, message, range)) = errors_in_place(entry, text).first() {
            return Err(Failure::new(
                "well-formed text parses with no error",
                format!("{code:?}: {}", with_no_quotes(message)),
                format!(
                    "{message}\n      at {:?}\n      after {:?}",
                    &text[range.clone()],
                    &text[..range.start]
                ),
            ));
        }
        check_not_silent(entry, &parse(entry, &file(), text).syntax(), &[])?;
    }
    Ok(exercised)
}

/// `message` with the code it quotes left out, so each kind of mistake is reported once, and one
/// more of the same code isn't hidden behind the first.
pub(crate) fn with_no_quotes(message: &str) -> String {
    let parts: Vec<&str> = message.split('`').step_by(2).collect();
    parts.join("`…`")
}

#[test]
fn text_written_from_the_specs_grammar_parses_with_no_error() {
    let summary = Fuzz::new(NAME, CASES)
        .reporting_whole_inputs()
        .run(well_formed, check_well_formed);
    for entry in ENTRIES {
        summary.assert_share(entry, 20);
    }
}

/// Every kind of node the grammar has, so a form the generator doesn't write is noticed: no
/// property would be checked on it. `ERROR` is no form of the grammar.
#[test]
fn well_formed_text_holds_every_kind_of_node() {
    let mut missing = SyntaxKind::ALL_NODE_KINDS.to_vec();
    missing.retain(|kind| *kind != SyntaxKind::ERROR);
    for case in 0..CASES {
        if missing.is_empty() {
            break;
        }
        for (entry, text) in &well_formed(&mut Rng::for_case(0, case)).files {
            let root = parse(entry, &file(), text).syntax();
            for node in root.descendants() {
                missing.retain(|kind| *kind != node.kind());
            }
        }
    }
    assert_eq!(missing, []);
}
