//! `effect(a) { … }`, `mount() { … }` and `cleanup() { … }`, as a function of another framework takes
//! its code. `EffectDecl = "effect" Block [ "cleanup" Block ]`, and "there's no `mount { … }`: code that
//! runs once in the browser and keeps nothing is an `effect`" (Language specification → Declarations →
//! Values, and ref, mount and effect, rule 3), so none of the three has parentheses. Each is one error
//! at its word, and its block is read.
//!
//! The last test is the other way round: each of the three as Laros has it has no error.

use laros_diagnostics::{NoteId, messages::S020, words::Place::CalledWord};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// Texts with `§` for a statement.
const PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "§\ny = 2\n"),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component A() {\n  mut number n = 1\n  §\n  effect { b() }\n  <p>a</p>\n}\n",
    ),
    (Entry::File, "page P() {\n  <p>a</p>\n  §\n}\n"),
];

const BLOCKS: [&str; 4] = [
    "{ g(1) }",
    "{\n    g(1)\n    h()\n  }",
    "{\n    if (a) { return }\n    g(1)\n  }",
    "{ }",
];

const PARENTHESES: [&str; 7] = [
    "()", " ()", "(a)", " (a)", "(a, b.c)", "([a, b])", "(\"a\")",
];

/// The error at `word`, which starts at `start` and has parentheses behind it.
fn no_function(start: usize, word: &str) -> Diag {
    of_word(word, CalledWord, start..start + word.len())
}

#[test]
fn an_effect_or_a_mount_with_parentheses_is_one_error_at_its_word() {
    let words = ["effect", "mount"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for parentheses in PARENTHESES {
                for block in BLOCKS {
                    let written = format!("{word}{parentheses} {block}");
                    let right = format!("effect {block}");
                    wrong.extend(differs(place, &written, &right, |start| {
                        no_function(start, word)
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * words.len() * PARENTHESES.len() * BLOCKS.len();
    assert_none(&wrong, all);
}

/// Its `cleanup` belongs to the `effect` that's meant, so it's no mistake of its own.
#[test]
fn an_effect_or_a_mount_with_parentheses_keeps_its_cleanup() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in ["effect", "mount"] {
            for before in [" ", "\n  "] {
                let blocks = format!("{{ g(1) }}{before}cleanup {{ h() }}");
                let (written, right) = (format!("{word}(a) {blocks}"), format!("effect {blocks}"));
                wrong.extend(differs(place, &written, &right, |start| {
                    no_function(start, word)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 2 * 2);
}

/// Behind an `effect` or a `mount`, on its line or below it, the `cleanup` belongs to it.
#[test]
fn a_cleanup_with_parentheses_is_one_error_at_its_word() {
    let owners = ["effect { a() }", "mount Chart c = Chart(e)"];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for owner in owners {
            for before in [" ", "\n  "] {
                let text = text.replace('§', &format!("{owner}{before}§"));
                for parentheses in PARENTHESES {
                    let written = format!("cleanup{parentheses} {{ g(1) }}");
                    wrong.extend(differs(
                        (entry, &text),
                        &written,
                        "cleanup { g(1) }",
                        |start| no_function(start, "cleanup"),
                    ));
                }
            }
        }
    }
    let all = PLACES.len() * owners.len() * 2 * PARENTHESES.len();
    assert_none(&wrong, all);
}

/// "`cleanup` belongs to the `effect` or the `mount` right before it", so with neither above it the
/// parentheses aren't what's wrong.
#[test]
fn a_cleanup_with_parentheses_and_nothing_above_it_is_one_error_that_never_writes_its_block() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for parentheses in PARENTHESES {
            let written = format!("cleanup{parentheses} {{ g(1) }}");
            wrong.extend(differs(place, &written, "effect { g(1) }", |start| {
                diag(
                    S020::Leftover {
                        found: NoteId::Quoted.with(["cleanup"]),
                    },
                    start..start + "cleanup".len(),
                    "cleanup",
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * PARENTHESES.len());
}

#[test]
fn the_trees_of_blocks_with_parentheses() {
    let input = concat!(
        "component A(number a) {\n",
        "  effect(a) { g(1) }\n",
        "  mount () {\n",
        "    h()\n",
        "  }\n",
        "  effect { g(2) } cleanup() { h() }\n",
        "  <p>a</p>\n",
        "}\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "blocks_with_parentheses",
        Entry::File,
        input,
        &[
            no_function(start("effect(a)"), "effect"),
            no_function(start("mount ()"), "mount"),
            no_function(start("cleanup()"), "cleanup"),
        ],
    );
}

/// `MountDecl = "mount" Type identifier "=" Expression [ "cleanup" Block ]`: a `mount` always names the
/// value it keeps. "The clause words and `cleanup` are ordinary names anywhere else" (Lexical structure).
#[test]
fn an_effect_a_mount_and_a_cleanup_as_laros_writes_them_have_no_error() {
    assert_parse(
        "effects_and_mounts_as_laros_writes_them",
        Entry::File,
        concat!(
            "component A(number a) {\n",
            "  effect { g(a) }\n",
            "  effect {\n",
            "    g(a)\n",
            "  } cleanup { h() }\n",
            "  effect { g(a) }\n",
            "  cleanup {\n",
            "    h()\n",
            "  }\n",
            "  mount Chart chart = Chart(a)\n",
            "  mount Chart other = Chart(a) cleanup { other.stop() }\n",
            "  mount Chart third = Chart(a)\n",
            "  cleanup { third.stop() }\n",
            "  function void f() {\n",
            "    cleanup(a)\n",
            "    if (a > 1) { cleanup(a) }\n",
            "  }\n",
            "  <p>a</p>\n",
            "}\n",
        ),
        &[],
    );
}
