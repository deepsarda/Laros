//! `function number g(number a, number b) => a + b`, a named function with the body of a lambda, as
//! in C#, Dart and Kotlin, and `= a + b` in the arrow's place. The body of a `FunctionDecl` is a
//! `Block` (Language specification → Declarations → Functions). So it's one error over the `=>` and
//! its value, which writes the block: `{ return a + b }`, or `{ g() }` for a function that returns
//! nothing. The value is the body in the tree, and what stands around it stays. Components are in
//! [`super::components_with_an_arrow_body`].

use laros_diagnostics::{
    NoteId,
    messages::{S020, S101},
    words::Place::Between,
};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, assert_tree, at, check, diag, of_word};

/// What other languages have before the value.
const SIGNS: [&str; 2] = ["=>", "="];

/// The value is read, so a mistake of its own is told too, where it isn't on the arrow's line, and the
/// advice for the arrow doesn't copy it.
#[test]
fn a_mistake_in_the_value_after_an_arrow_is_still_an_error() {
    let input = "function number g(number a) =>\n  a ** 2\nnumber n = 1\n";
    let power = of_word("**", Between, at(input, "**", 0));
    let arrow = diag(
        S020::WithAdvice {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with(["=>"]),
            fix: NoteId::WriteType.with(["{ return … }"]),
        },
        at(input, "=>", 0),
        "=>",
    );
    assert_parse(
        "mistake_in_the_value_after_a_functions_arrow",
        Entry::File,
        input,
        &[arrow, power],
    );
}

/// "An interface holds only functions" with no body (Types → Interfaces, `FunctionSig`), however
/// that's written.
#[test]
fn an_arrow_after_an_interfaces_function_is_a_body_that_it_cant_have() {
    for sign in SIGNS {
        let input = format!(
            "interface I {{\n  function number f() {sign} a + 1\n  function void g()\n}}\nnumber n = 1\n"
        );
        let checked = check(Entry::File, &input);
        let body = at(&input, "f()", 0).end..at(&input, "a + 1", 0).end;
        let expected = diag(S101::Body {}, at(&input, sign, 0), sign).safe_over(body, "");
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2, "{input:?}");
    }
}

#[test]
fn the_tree_of_functions_with_an_arrow_keeps_their_values_and_what_stands_around_them() {
    let input = concat!(
        "function number add(number a, number b) => a + b\n",
        "record R { string s }\n",
        "store S {\n",
        "  mut number n = 1\n",
        "  function void up() => n += 1\n",
        "  function number get() = n\n",
        "}\n",
        "function void g() { f(() => 1) }\n",
    );
    let checked = assert_tree("functions_with_an_arrow_body", Entry::File, input);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::STORE_DECL), 1);
}
