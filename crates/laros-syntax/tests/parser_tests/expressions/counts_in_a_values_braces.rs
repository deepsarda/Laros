//! JavaScript's `++` and `--` in braces where a value goes, as in `on:click=@{{ ++count }}`: before what
//! they count, inside a statement of the block, and where their own value is used. "Each of them is one
//! compile error" (Language specification → Lexical structure → Operators and punctuation), and the braces
//! are read as a lambda's block, so nothing else is said of them. See
//! [`statements_in_a_values_braces`](super::statements_in_a_values_braces) for a count alone.

use laros_diagnostics::words::Place::Behind;
use laros_syntax::SyntaxKind;

use super::statements_in_a_values_braces::every_place;
use super::statements_in_an_arguments_braces::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, of_word};

/// Braces with `¦` before their operator, and the same block as Laros has it.
const IN_FRONT: [(&str, &str); 6] = [
    ("{ ¦++n }", "{ n += 1 }"),
    ("{ ¦--n }", "{ n -= 1 }"),
    ("{ ¦++a.b; save() }", "{ a.b += 1; save() }"),
    ("{ ¦--a[0] }", "{ a[0] -= 1 }"),
    ("{ save(); ¦++n }", "{ save(); n += 1 }"),
    ("{¦++n}", "{n += 1}"),
];

const IN_A_STATEMENT: [(&str, &str); 8] = [
    ("{ if (a) { n¦++ } }", "{ if (a) { n += 1 } }"),
    (
        "{ if (a) { ¦++n } else { save() } }",
        "{ if (a) { n += 1 } else { save() } }",
    ),
    (
        "{ while (a) { n¦++; break } }",
        "{ while (a) { n += 1; break } }",
    ),
    (
        "{ for (Todo t of ts) { t.n¦-- }; save() }",
        "{ for (Todo t of ts) { t.n -= 1 }; save() }",
    ),
    ("{ save(\"a++\"); n¦++ }", "{ save(\"a++\"); n += 1 }"),
    (
        "{ n¦++; if (n > 3) { save() } }",
        "{ n += 1; if (n > 3) { save() } }",
    ),
    ("{n¦++}", "{n += 1}"),
    // An arm holds an assignment only in braces.
    (
        "{ match (s) { A => n¦++; _ => save() } }",
        "{ match (s) { A => { n += 1 }; _ => save() } }",
    ),
];

/// The place of the `¦` in `marked`, the operator behind it, and the text without the sign.
fn operator_in(marked: &str) -> (usize, &str, String) {
    let at = marked.find('¦').expect("the operator's place");
    let operator = &marked[at + '¦'.len_utf8()..][..2];
    (at, operator, marked.replace('¦', ""))
}

/// The error at the `operator` that starts at `start`.
fn count(start: usize, operator: &str) -> Diag {
    of_word(operator, Behind, start..start + operator.len())
}

#[test]
fn a_count_in_front_or_in_a_statement_is_one_error_in_a_lambdas_block() {
    let mut wrong = Vec::new();
    for place in every_place() {
        for (marked, block) in IN_FRONT.into_iter().chain(IN_A_STATEMENT) {
            let (at, op, written) = operator_in(marked);
            let lambda = format!("() => {block}");
            wrong.extend(differs(place, &written, &lambda, |start| {
                count(start + at, op)
            }));
        }
    }
    let all = every_place().count() * (IN_FRONT.len() + IN_A_STATEMENT.len());
    assert_none(&wrong, all);
}

/// An assignment may stand first where a function is wanted.
#[test]
fn a_count_below_an_assignment_in_an_arguments_braces_is_the_one_error() {
    let mut wrong = Vec::new();
    for place in PLACES {
        let (written, lambda) = ("{ n = 1; i++ }", "() => { n = 1; i += 1 }");
        wrong.extend(differs(place, written, lambda, |start| {
            count(start + "{ n = 1; i".len(), "++")
        }));
    }
    assert_none(&wrong, PLACES.len());
}

#[test]
fn a_count_whose_value_is_used_or_that_stands_over_lines_is_one_error_in_a_lambdas_block() {
    let mut wrong = Vec::new();
    let rows = [
        ("{ return n¦++ }", "() => { return n }"),
        ("{ n¦++ + 1 }", "() => { n += 1 }"),
        (
            "{ if (n¦++ > 3) { save() } }",
            "() => { if (n > 3) { save() } }",
        ),
        ("{\n    n¦++\n    save()\n  }", "() => { n += 1; save() }"),
        (
            "{\n    save(\"a++\")\n    ¦++n\n  }",
            "() => { save(\"a++\"); n += 1 }",
        ),
        ("{ n¦++\n  }", "() => { n += 1 }"),
    ];
    for place in every_place() {
        for (marked, right) in rows {
            let (at, op, written) = operator_in(marked);
            wrong.extend(differs(place, &written, right, |start| {
                count(start + at, op)
            }));
        }
    }
    assert_none(&wrong, every_place().count() * rows.len());
}

/// The same as an argument of a call, where a function is wanted.
#[test]
fn a_count_given_to_a_call_in_an_arguments_braces_is_one_error_in_a_lambdas_block() {
    let mut wrong = Vec::new();
    for place in PLACES {
        let right = "() => { save(n) }";
        wrong.extend(differs(place, "{ save(n++) }", right, |start| {
            count(start + "{ save(n".len(), "++")
        }));
    }
    assert_none(&wrong, PLACES.len());
}

/// "Each of them is one compile error", so the second one shows its own on another line.
#[test]
fn the_tree_of_two_counts_in_an_arguments_braces_has_both_in_a_lambda() {
    let input = concat!(
        "component C() {\n",
        "  mut number a = 0\n",
        "  mut number b = 0\n",
        "  <button on:click=@{{ a++; --b }}>x</button>\n",
        "  <button on:click=@{{ a++;\n",
        "    --b }}>x</button>\n",
        "}\n",
        "record R { string s }\n",
    );
    let first = |nth| count(at(input, "++", nth).start, "++");
    let checked = assert_parse(
        "two_counts_in_an_arguments_braces",
        Entry::File,
        input,
        &[first(0), first(1), count(at(input, "--", 1).start, "--")],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}
