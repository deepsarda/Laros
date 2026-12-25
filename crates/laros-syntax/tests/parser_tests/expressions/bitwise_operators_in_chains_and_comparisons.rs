//! `&` and `|` in a chain, and beside a comparison: "Each error of a chain has both forms, as in
//! `a | b | c`. In `flags & READ == 0`, JavaScript compares first, often against what was meant, so the
//! advice has both there too: `math.bitAnd(flags, READ) == 0`, or `flags && READ == 0`" (Language
//! specification → Lexical structure → Operators and punctuation).

use laros_diagnostics::Code;

use super::operators_of_javascript_with_the_codes_own_names::{Mistake, assert_told, bitwise};
use super::operators_of_other_languages_in_every_place::PLACES;
use crate::{Diag, Entry, at, check, diag};

/// "Write … for whole numbers, or … for booleans."
fn both(number: &str, boolean: &str) -> String {
    format!("Write {number} for whole numbers, or {boolean} for booleans.")
}

#[test]
fn each_bitwise_operator_of_a_chain_is_told_both_forms_of_what_stands_before_it() {
    for (written, ops, first, second) in [
        (
            "a | b | c",
            ["|", "|"],
            ["math.bitOr(a, b)", "a || b"],
            ["math.bitOr(math.bitOr(a, b), c)", "a || b || c"],
        ),
        (
            "a & b & c",
            ["&", "&"],
            ["math.bitAnd(a, b)", "a && b"],
            ["math.bitAnd(math.bitAnd(a, b), c)", "a && b && c"],
        ),
        (
            "a & b | c",
            ["&", "|"],
            ["math.bitAnd(a, b)", "a && b"],
            ["math.bitOr(math.bitAnd(a, b), c)", "a && b || c"],
        ),
    ] {
        let over_lines = format!("{}\n{}", &written[..5], &written[6..]);
        for text in [
            "known = §\nclose()\n",
            "if (§) { close() }\n",
            "save(§, 1)\n",
        ] {
            let start = text.find('§').expect("a place");
            // Each operator stands behind a name of one letter and a space or a line break.
            let told = |nth: usize, [number, boolean]: [&str; 2]| -> Diag {
                let at = start + 2 + nth * 4;
                let (message, _) = bitwise(ops[nth]);
                diag(
                    Code::S058,
                    at..at + 1,
                    ops[nth],
                    &message,
                    &both(number, boolean),
                )
            };
            let on_one_line = text.replace('§', written);
            let found = check(Entry::Body, &on_one_line).diags;
            assert_eq!(found, [told(0, first)], "{on_one_line:?}");
            let over_lines = text.replace('§', &over_lines);
            let found = check(Entry::Body, &over_lines).diags;
            assert_eq!(found, [told(0, first), told(1, second)], "{over_lines:?}");
            for followed in second {
                let followed = text.replace('§', followed);
                assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");
            }
        }
    }
}

#[test]
fn a_bitwise_operator_before_a_comparison_is_told_both_things_it_may_have_meant() {
    let mut mistakes = Vec::new();
    for (op, logical) in [("&", "&&"), ("|", "||")] {
        let (message, function) = bitwise(op);
        for (left, right, test) in [
            ("flags", "READ", "== 0"),
            ("flags", "READ", "!= 0"),
            ("todo.flags", "MASK", "== MASK"),
        ] {
            let number = format!("math.{function}({left}, {right}) {test}");
            let boolean = format!("{left} {logical} {right} {test}");
            let fix = both(&number, &boolean);
            mistakes.push(Mistake::of_forms(
                format!("{left} {op} {right} {test}"),
                op,
                vec![number, boolean],
                Code::S058,
                (&message, &fix),
            ));
        }
    }
    let in_code = PLACES.iter().filter(|(_, text)| !text.contains("c()\n§"));
    assert_told(in_code, &mistakes);
}

/// "Where a side is a boolean without doubt", it's the logical operator alone.
#[test]
fn a_bitwise_operator_between_two_comparisons_is_told_the_logical_one() {
    for (op, logical) in [("&", "&&"), ("|", "||")] {
        let input = format!("if (a > 0 {op} b == 0) {{ close() }}\n");
        let (message, _) = bitwise(op);
        let fix = format!("Write a > 0 {logical} b == 0.");
        let expected = diag(Code::S058, at(&input, op, 0), op, &message, &fix);
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}
