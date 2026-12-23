//! Parsing takes time linear in the text: each construct of the language, nested as deep as it
//! may, past that, and written many times in a row, well formed and broken.

use laros_base::FilePath;
use laros_syntax::{parse_file, validate};
use laros_test_support::fuzz::growth::{assert_linear, pairs, shapes};

/// Lexes, parses and checks the structure of `text`, and drops the tree.
fn parse_and_validate(text: &str) {
    let file = FilePath::new("components/a.component.lr").expect("a valid path");
    let parsed = parse_file(&file, text);
    let _ = validate(&file, &parsed.syntax());
}

#[test]
fn parsing_takes_time_linear_in_every_shape_of_text() {
    assert_linear("parsing", &shapes(), parse_and_validate);
}

/// A text of one shape is read in one pass, and one of two may still not be.
#[test]
fn parsing_takes_time_linear_in_pairs_of_shapes() {
    assert_linear("parsing", &pairs(200), parse_and_validate);
}
