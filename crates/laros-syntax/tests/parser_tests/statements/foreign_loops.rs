//! A `for` whose header is another language's. `for (T x of items)` "runs the block once for each
//! item", with the item's type and one name (Language specification → Statements → for, rules 1
//! and 2), so a header that counts, or that takes its item apart, is one error, and the names it
//! declares stay known in its block.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `header`, what stands in the parentheses.
fn counts(input: &str, header: &str, name: &str) -> Diag {
    diag(
        Code::S159,
        at(input, header, 0),
        header,
        "Laros has no `for (…; …; …)`",
        &format!("Write `for (number {name} of List.range(0, 10)) {{ … }}` instead."),
    )
}

/// The error over `parts`, what stands before the `of`.
fn taken_apart(input: &str, parts: &str) -> Diag {
    diag(
        Code::S159,
        at(input, &format!("({parts} of"), 0).start + 1
            ..at(input, &format!("({parts} of"), 0).start + 1 + parts.len(),
        parts,
        &format!("Laros has no `for ({parts} of …)`"),
        "Write `for (MapEntry<string, number> e of ages.entries) { … }` instead.",
    )
}

#[test]
fn a_header_that_counts_is_one_error_over_it() {
    let input = concat!(
        "for (number i = 0; i < 3; i++) { g(i) }\n",
        "for (let j = 0; j < l.length; j += 1) {\n  g(j)\n}\n",
        "for (mut number k = 9; k > 0; k--) { g(k) }\n",
        "for (n = 0; n < 3; n++) { g(n) }\n",
        "for (;;) { g() }\n",
        "h()\n",
    );
    let checked = assert_parse(
        "for_headers_that_count",
        Entry::Body,
        input,
        &[
            counts(input, "number i = 0; i < 3; i++", "i"),
            counts(input, "let j = 0; j < l.length; j += 1", "j"),
            counts(input, "mut number k = 9; k > 0; k--", "k"),
            counts(input, "n = 0; n < 3; n++", "n"),
            counts(input, ";;", "i"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 5);
}

/// The type is another language's too, and the header as a whole is the mistake.
#[test]
fn a_header_that_counts_with_an_int_is_the_same_error() {
    let input = "for (int i = 0; i < 3; i++) { g(i) }\nh()\n";
    assert_parse(
        "for_header_that_counts_with_an_int",
        Entry::Body,
        input,
        &[counts(input, "int i = 0; i < 3; i++", "i")],
    );
}

#[test]
fn a_header_that_takes_its_item_apart_is_one_error_over_the_parts() {
    let input = concat!(
        "for ({ id, title } of todos) { g(id, title) }\n",
        "for (const { id: a, ...rest } of todos) {\n  g(a, rest)\n}\n",
        "for ([name, age] of ages) { g(name, age) }\n",
        "for (let [n, m] of ages) { g(n, m) }\n",
        "for ((t, i) of todos) { g(t, i) }\n",
        "for (Todo t, number i of todos) { g(t, i) }\n",
        "for (Todo t of todos) { g(t) }\n",
        "h()\n",
    );
    let checked = assert_parse(
        "for_headers_that_take_their_item_apart",
        Entry::Body,
        input,
        &[
            taken_apart(input, "{ id, title }"),
            taken_apart(input, "const { id: a, ...rest }"),
            taken_apart(input, "[name, age]"),
            taken_apart(input, "let [n, m]"),
            taken_apart(input, "(t, i)"),
            taken_apart(input, "Todo t, number i"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1);
}
