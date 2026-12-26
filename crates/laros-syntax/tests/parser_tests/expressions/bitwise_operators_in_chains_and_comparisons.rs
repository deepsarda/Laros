//! `&` and `|` in a chain, and beside a comparison: each is one error of its own, and what stands around it
//! is read as if `&&` or `||` stood there (Language specification → Lexical structure → Operators and
//! punctuation).

use laros_diagnostics::words::Place::Between;

use super::operators_of_javascript_with_the_codes_own_names::{Mistake, assert_told};
use super::operators_of_other_languages_in_every_place::PLACES;
use crate::{Entry, check, of_word};

/// A line shows the first one.
#[test]
fn each_bitwise_operator_of_a_chain_is_an_error_of_its_own() {
    for (written, ops) in [
        ("a | b | c", ["|", "|"]),
        ("a & b & c", ["&", "&"]),
        ("a & b | c", ["&", "|"]),
        ("a | b & c", ["|", "&"]),
    ] {
        let over_lines = format!("{}\n{}", &written[..5], &written[6..]);
        for text in [
            "known = §\nclose()\n",
            "if (§) { close() }\n",
            "save(§, 1)\n",
        ] {
            let start = text.find('§').expect("a place");
            // Each operator stands behind a name of one letter and a space or a line break.
            let both = [0, 1].map(|nth| {
                let at = start + 2 + nth * 4;
                of_word(ops[nth], Between, at..at + 1)
            });
            let on_one_line = check(Entry::Body, &text.replace('§', written));
            assert_eq!(on_one_line.found, both, "{written:?} in {text:?}");
            assert_eq!(on_one_line.diags, both[..1], "{written:?} in {text:?}");
            let over_lines = check(Entry::Body, &text.replace('§', &over_lines));
            assert_eq!(over_lines.diags, both, "{written:?} in {text:?}");
        }
    }
}

#[test]
fn a_bitwise_operator_beside_a_comparison_is_one_error() {
    let mut mistakes = Vec::new();
    for (op, logical) in [("&", "&&"), ("|", "||")] {
        for (left, right) in [
            ("flags", "READ == 0"),
            ("flags", "READ != 0"),
            ("todo.flags", "MASK == MASK"),
            ("a > 0", "b == 0"),
        ] {
            let written = format!("{left} {op} {right}");
            let right = format!("{left} {logical} {right}");
            mistakes.push(Mistake::of_sign(written, op, Between, right));
        }
    }
    let in_code = PLACES.iter().filter(|(_, text)| !text.contains("c()\n§"));
    assert_told(in_code, &mistakes);
}
