//! `ref` and `derived`, two words of Laros's own that Vue and Svelte call as the value of a variable, as in
//! `const count = ref(0)`. That's an error of the `const` like any other, and what looks most like it in
//! Laros is right.

use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Entry, at, check, of_word};

/// The correct code that looks most like it: the declarations of the language, and a call of the
/// program's own function with one of the names, which is for name lookup to find.
#[test]
fn a_declaration_of_laros_or_a_plain_call_with_these_words_is_right() {
    let around = |line: &str| format!("component A(number b) {{\n  {line}\n  <p>a</p>\n}}\n");
    for right in [
        "ref dom.HTMLDivElement a",
        "ref dom.HTMLCanvasElement ref",
        "derived number a = b + 1",
        "derived number a = derived",
        "derived number derived = b",
        "mut number a = 0",
        "mut number ref = 0",
        "mut number a = ref",
        "number a = ref(0)",
        "number a = derived(b)",
        "number a = derived(() => b) + ref(0)",
        "derived number a = ref(b)",
        "mut number a = ref.value",
        "effect { a = ref(0) }",
        "effect { ref(0) }",
    ] {
        println!("{right}");
        let checked = check(Entry::File, &around(right));
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::ERROR), 0);
        // Below it a `const` is still an error.
        let input = around(&format!("{right}\n  const c = ref(0)"));
        let word = of_word("const", Place::Statement, at(&input, "const", 0));
        assert_eq!(check(Entry::File, &input).diags, [word]);
    }
}
