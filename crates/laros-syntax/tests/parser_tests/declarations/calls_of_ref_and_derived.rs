//! `ref` and `derived`, two words of Laros's own, called as the value of a `const`, a `let` or a
//! `var`, as Vue and Svelte have them: `const count = ref(0)`. "Both together are one error, whose
//! advice is the Laros form" (API reference → 3.10 JavaScript globals and what replaces them): a `mut`
//! for a value that's kept, `ref T x` for an element and `derived T x = …` for a value that's worked
//! out. Laros has both words, so no error says that it has none, and each is at the word before the
//! name.

use laros_syntax::SyntaxKind;

use super::calls_brought_from_react::{assert_one_error, no_word};
use crate::{Entry, assert_parse, at, check};

/// What a `ref` is given, and the declaration in Laros, where the code tells it. `…` stands
/// where it doesn't.
const REF: [(&str, &str); 16] = [
    ("ref(0)", "mut number a = 0"),
    ("ref(-1.5)", "mut number a = -1.5"),
    ("ref(\"b\")", "mut string a = \"b\""),
    ("ref('b')", "mut string a = \"b\""),
    ("ref(true)", "mut boolean a = true"),
    ("ref([])", "mut List<…> a = []"),
    ("ref(start)", "mut … a = start"),
    ("ref<number>(0)", "mut number a = 0"),
    ("ref<string[]>([])", "mut List<string> a = []"),
    ("ref<string | null>(null)", "mut string? a = null"),
    ("ref<HTMLDivElement>(null)", "ref dom.HTMLDivElement a"),
    (
        "ref<HTMLInputElement | null>(null)",
        "ref dom.HTMLInputElement a",
    ),
    ("ref<HTMLDivElement>()", "ref dom.HTMLDivElement a"),
    (
        "ref<HTMLDivElement | undefined>(undefined)",
        "ref dom.HTMLDivElement a",
    ),
    ("ref(null!)", ""),
    ("ref()", ""),
];

/// The same for `derived`.
const DERIVED: [(&str, &str); 11] = [
    ("derived(() => b + c)", "derived … a = …"),
    ("derived(() => 1)", "derived number a = 1"),
    ("derived(() => 'x')", "derived string a = \"x\""),
    ("derived(() => { return 1 })", "derived number a = …"),
    ("derived<number>(() => b)", "derived number a = b"),
    ("derived<number>(() => b + c)", "derived number a = …"),
    // The value itself.
    ("derived(b + c)", "derived … a = …"),
    ("derived(1)", "derived number a = 1"),
    ("derived(b)", "derived … a = b"),
    ("derived((b + c) * 2)", "derived … a = …"),
    ("derived()", ""),
];

/// "`a` for `a.value`": what Vue's `ref` keeps is in its `value`.
#[test]
fn a_ref_called_as_in_vue_is_a_mut_or_the_ref_of_an_element() {
    let written = REF.map(|(call, _)| format!("a = {call}"));
    assert_one_error(&written, |start, word, row| {
        let fix = match REF[row].1 {
            "" => String::from("Use `ref` for an element, or `mut` for a value."),
            form => format!("Write `{form}`, and `a` for `a.value`."),
        };
        no_word(start, word, &fix)
    });
}

#[test]
fn a_derived_that_is_called_is_the_declaration_of_one() {
    let written = DERIVED.map(|(call, _)| format!("a = {call}"));
    assert_one_error(&written, |start, word, row| {
        let fix = match DERIVED[row].1 {
            "" => String::from("Use a `derived` value."),
            form => format!("Write `{form}`."),
        };
        no_word(start, word, &fix)
    });
}

/// The type stands after the name in TypeScript.
#[test]
fn a_type_after_the_name_is_the_declarations() {
    let written = [
        "a: number = ref(0)",
        "a: number = derived(() => b)",
        "a: number = derived(b)",
    ]
    .map(str::to_owned);
    assert_one_error(&written, |start, word, row| {
        let fix = [
            "Write `mut number a = 0`, and `a` for `a.value`.",
            "Write `derived number a = b`.",
            "Write `derived number a = b`.",
        ];
        no_word(start, word, fix[row])
    });
}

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
        let fix = "Write `mut number c = 0`, and `c` for `c.value`.";
        assert_eq!(
            check(Entry::File, &input).diags,
            [no_word(at(&input, "const", 0).start, "const", fix)]
        );
    }
}

#[test]
fn the_trees_of_calls_of_ref_and_derived() {
    let input = concat!(
        "component A(number b) {\n",
        "  const count = ref(0)\n",
        "  const box = ref<HTMLDivElement>(null)\n",
        "  let total = derived(() => count * b)\n",
        "  var twice = derived(b * 2)\n",
        "  const none = ref()\n",
        "  <p>@{total}</p>\n",
        "}\n",
        "number n = 1\n",
    );
    let error =
        |word: &str, nth, fix: &str| no_word(at(input, &format!("{word} "), nth).start, word, fix);
    assert_parse(
        "calls_of_ref_and_derived",
        Entry::File,
        input,
        &[
            error(
                "const",
                0,
                "Write `mut number count = 0`, and `count` for `count.value`.",
            ),
            error(
                "const",
                1,
                "Write `ref dom.HTMLDivElement box`, and `box` for `box.value`.",
            ),
            error("let", 0, "Write `derived … total = …`."),
            error("var", 0, "Write `derived … twice = …`."),
            error(
                "const",
                2,
                "Use `ref` for an element, or `mut` for a value.",
            ),
        ],
    );
}
