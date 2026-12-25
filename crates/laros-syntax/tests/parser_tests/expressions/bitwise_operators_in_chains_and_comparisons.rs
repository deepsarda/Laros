//! `&` and `|` in a chain, and beside a comparison: "Each error of a chain has both forms, as in
//! `a | b | c`. In `flags & READ == 0`, JavaScript compares first, often against what was meant, so the
//! advice has both there too: `math.bitAnd(flags, READ) == 0`, or `flags && READ == 0`" (Language
//! specification → Lexical structure → Operators and punctuation).

use laros_diagnostics::{Message, NoteId, messages::S058};

use super::operators_of_javascript_with_the_codes_own_names::{Mistake, assert_told, bitwise};
use super::operators_of_other_languages_in_every_place::PLACES;
use crate::{Diag, Entry, at, check, diag};

/// What's said of `op`, which is `number` between whole numbers and `boolean` between booleans.
fn both(op: &str, number: &str, boolean: &str) -> Message {
    let (what, _) = bitwise(op);
    let fix = NoteId::WriteTheCallOrTheTest.with([number, boolean]);
    S058 {
        sign: op,
        what,
        fix,
    }
    .into()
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
                diag(both(ops[nth], number, boolean), at..at + 1, ops[nth])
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
        let (_, function) = bitwise(op);
        for (left, right, test) in [
            ("flags", "READ", "== 0"),
            ("flags", "READ", "!= 0"),
            ("todo.flags", "MASK", "== MASK"),
        ] {
            let number = format!("math.{function}({left}, {right}) {test}");
            let boolean = format!("{left} {logical} {right} {test}");
            let message = both(op, &number, &boolean);
            mistakes.push(Mistake::of_forms(
                format!("{left} {op} {right} {test}"),
                op,
                vec![number, boolean],
                message,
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
        let (what, _) = bitwise(op);
        let fix = NoteId::WriteTheCode.with([format!("a > 0 {logical} b == 0")]);
        let message = S058 {
            sign: op,
            what,
            fix,
        };
        let expected = diag(message, at(&input, op, 0), op);
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}
