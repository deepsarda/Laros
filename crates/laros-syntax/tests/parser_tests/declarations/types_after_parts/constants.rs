//! A value taken apart after `const`, `let` or `var`.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

use super::{TYPE_AS_A_PARAMETER, misread, types};

/// Where a value is declared, with `§` for the declaration.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\nnumber m = 2\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "a()\n§; y = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
];

/// Parts and a value, a declaration that's right in their place, and the advice.
const VALUES: [(&str, &str, &str, &str); 4] = [
    (
        "{ x, y: z }",
        "t",
        "string x = t.x",
        "Read each field on its own, like `string x = t.x`.",
    ),
    (
        "[x, z]",
        "t.items",
        "string? x = t.items[0]",
        "Read each item on its own, like `string? x = t.items[0]`.",
    ),
    // Read part by part, `load()` would run once for each.
    (
        "{ x, y: z }",
        "await load()",
        "Todo todo = await load()",
        "Give the value a type and a name first, and read its fields from it, like `todo.id`.",
    ),
    (
        "[x, z]",
        "load(() => 1)",
        "List<string> items = load(() => 1)",
        "Give the value a type and a name first, and read its items from it, like `items[0]`.",
    ),
];

/// The one error of a declaration that starts with `word`, at `start`.
fn has_no(start: usize, word: &str, fix: &str) -> Diag {
    diag(
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

/// The `=` after the type is the declaration's, and a function type's `=>` isn't.
#[test]
fn a_type_after_the_parts_of_a_constant_is_part_of_the_one_error_at_its_word() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in PLACES {
        // Each type has each value, and the words take turns.
        let mut words = ["const", "let", "var"].into_iter().cycle();
        for ty in types().chain([TYPE_AS_A_PARAMETER]) {
            for (parts, value, right, fix) in VALUES {
                let word = words.next().expect("words without end");
                let written = format!("{word} {parts}: {ty} = {value}");
                wrong.extend(misread(place, &written, right, &["x", "z"], |start| {
                    has_no(start, word, fix)
                }));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

/// The `=` after the type is the declaration's, though the type lacks a `>` or a part.
#[test]
fn an_unfinished_type_ends_at_the_equals_sign_of_the_constant() {
    let unfinished = [
        "Props<{ a: string }",
        "Props<Map<string, A>",
        "Props<() => { a: string }",
        "Props<",
        "A |",
        "A extends B ?",
        "A extends B ? C",
        "() =>",
        "typeof",
        "keyof",
        "new",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for ty in unfinished {
            for (parts, value, right, fix) in VALUES {
                let written = format!("const {parts}: {ty} = {value}");
                wrong.extend(misread(place, &written, right, &["x", "z"], |start| {
                    has_no(start, "const", fix)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * unfinished.len() * VALUES.len());
}

#[test]
fn the_trees_of_constants_with_a_type_after_their_parts() {
    let input = concat!(
        "const { data }: Result<{ id: string }> = load()\n",
        "let [a, b]: ({ c }: { c: string }) => void = t\n",
        "record R { string s }\n",
    );
    assert_parse(
        "constants_with_types_after_their_parts",
        Entry::File,
        input,
        &[
            has_no(
                0,
                "const",
                "Give the value a type and a name first, and read its fields from it, like `todo.id`.",
            ),
            has_no(
                at(input, "let", 0).start,
                "let",
                "Read each item on its own, like `string? a = t[0]`.",
            ),
        ],
    );
}
