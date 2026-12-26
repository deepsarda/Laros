//! A value taken apart after `const`, `let` or `var`.

use laros_diagnostics::{Message, messages::S108};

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

/// Parts and a value, and a declaration that's right in their place.
const VALUES: [(&str, &str, &str); 3] = [
    ("{ x, y: z }", "t", "string x = t.x"),
    ("{ x, y: z }", "await load()", "Todo todo = await load()"),
    (
        "[x, z]",
        "load(() => 1)",
        "List<string> items = load(() => 1)",
    ),
];

/// The one error of a value taken apart, over its `parts`, which start at `start`.
fn taken_apart(start: usize, parts: &str) -> Diag {
    let message: Message = if parts.starts_with('{') {
        S108::Braces {}.into()
    } else {
        S108::SquareBrackets {}.into()
    };
    diag(message, start..start + parts.len(), parts)
}

/// The `=` after the type is the declaration's, and a function type's `=>` isn't.
#[test]
fn a_type_after_the_parts_of_a_constant_adds_no_error_to_the_one_over_them() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for place in PLACES {
        // Each type has each value, and the words take turns.
        let mut words = ["const", "let", "var"].into_iter().cycle();
        for ty in types().chain([TYPE_AS_A_PARAMETER]) {
            for (parts, value, right) in VALUES {
                let word = words.next().expect("words without end");
                let written = format!("{word} {parts}: {ty} = {value}");
                wrong.extend(misread(place, &written, right, &["x", "z"], |start| {
                    taken_apart(start + word.len() + 1, parts)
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
            for (parts, value, right) in VALUES {
                let written = format!("const {parts}: {ty} = {value}");
                wrong.extend(misread(place, &written, right, &["x", "z"], |start| {
                    taken_apart(start + "const ".len(), parts)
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
            taken_apart(at(input, "{ data }", 0).start, "{ data }"),
            taken_apart(at(input, "[a, b]", 0).start, "[a, b]"),
        ],
    );
}
