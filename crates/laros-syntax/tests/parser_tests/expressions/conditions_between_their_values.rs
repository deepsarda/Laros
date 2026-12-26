//! Python's `"a" if n == 1 else "b"`, with its condition between the two values. Laros has the
//! condition first, in parentheses: "`if (c) a else b`" (Language specification → Lexical structure
//! → Operators and punctuation). It's one error at the `if`, and what stands around it stays. Where else it
//! stands is tested in
//! [`operators_of_other_languages_in_every_place`](super::operators_of_other_languages_in_every_place).

use laros_diagnostics::words::Place::Between;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, of_word};

#[test]
fn the_tree_of_conditions_between_their_values_keeps_what_stands_around_them() {
    let input = concat!(
        "function string f(number n) { return \"a\" if n == 1 else \"b\" }\n",
        "function void g(number n) {\n",
        "  save(1, \"a\" if n == 1 else \"b\", id: 2)\n",
        "  number m = 1 if (n > 1) else 2\n",
        "  h()\n",
        "}\n",
        "record R { string s }\n",
    );
    let expected = [0, 1, 2].map(|nth| of_word("if", Between, at(input, "if", nth)));
    let checked = assert_parse(
        "conditions_between_their_values",
        Entry::File,
        input,
        &expected,
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// An `if` at the start of a line is a statement of its own, whatever value stands above it, and
/// one after a value's operator is that value's right side.
#[test]
fn an_if_below_a_value_or_as_a_value_has_no_error() {
    let input = concat!(
        "x = a\n",
        "if (b) { g() } else { h() }\n",
        "x = \"a\"\n",
        "if (n == 1) {\n",
        "  g()\n",
        "}\n",
        "x = 1 + if (b) 1 else 2\n",
        "x = [if (b) 1 else 2, 3]\n",
    );
    let checked = assert_parse("ifs_below_a_value_and_as_one", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 4);
}
