//! `effect(a) { … }`, `mount() { … }` and `cleanup() { … }`, as a function of another framework takes
//! its code. `EffectDecl = "effect" Block [ "cleanup" Block ]`, and "there's no `mount { … }`: code that
//! runs once in the browser and keeps nothing is an `effect`" (Language specification → Declarations →
//! Values, and ref, mount and effect, rule 3), so none of the three has parentheses. Each is one error
//! over the word and them, as in "`effect(…) { … }`" (Statements → Statements of other languages), and
//! its block is read.
//!
//! The last test is the other way round: each of the three as Laros has it has no error.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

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

/// The parentheses, and how the message writes them.
const PARENTHESES: [(&str, &str); 7] = [
    ("()", "()"),
    (" ()", "()"),
    ("(a)", "(…)"),
    (" (a)", "(…)"),
    ("(a, b.c)", "(…)"),
    ("([a, b])", "(…)"),
    ("(\"a\")", "(…)"),
];

/// The error over `written`, a word and its parentheses, which starts at `start`. `shown` is how its
/// message writes it.
fn no_parentheses(start: usize, written: &str, shown: &str, right: &str) -> Diag {
    diag(
        Code::S159,
        start..start + written.len(),
        written,
        &format!("Laros has no `{shown} {{ … }}`"),
        &format!("Write `{right} {{ … }}` instead."),
    )
}

#[test]
fn an_effect_or_a_mount_with_parentheses_is_one_error_that_writes_an_effect() {
    let words = ["effect", "mount"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for (parentheses, shown) in PARENTHESES {
                for block in BLOCKS {
                    let head = format!("{word}{parentheses}");
                    let written = format!("{head} {block}");
                    let right = format!("effect {block}");
                    wrong.extend(differs(place, &written, &right, |start| {
                        no_parentheses(start, &head, &format!("{word}{shown}"), "effect")
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * words.len() * PARENTHESES.len() * BLOCKS.len();
    assert_none(&wrong, all);
}

/// Its `cleanup` belongs to the `effect` that the advice writes, so it's no mistake of its own.
#[test]
fn an_effect_or_a_mount_with_parentheses_keeps_its_cleanup() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in ["effect", "mount"] {
            for before in [" ", "\n  "] {
                let head = format!("{word}(a)");
                let blocks = format!("{{ g(1) }}{before}cleanup {{ h() }}");
                let (written, right) = (format!("{head} {blocks}"), format!("effect {blocks}"));
                wrong.extend(differs(place, &written, &right, |start| {
                    no_parentheses(start, &head, &format!("{word}(…)"), "effect")
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 2 * 2);
}

/// Behind an `effect` or a `mount`, on its line or below it, the `cleanup` belongs to it.
#[test]
fn a_cleanup_with_parentheses_is_one_error_that_writes_it_without_them() {
    let owners = ["effect { a() }", "mount Chart c = Chart(e)"];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for owner in owners {
            for before in [" ", "\n  "] {
                let text = text.replace('§', &format!("{owner}{before}§"));
                for (parentheses, shown) in PARENTHESES {
                    let head = format!("cleanup{parentheses}");
                    let written = format!("{head} {{ g(1) }}");
                    wrong.extend(differs(
                        (entry, &text),
                        &written,
                        "cleanup { g(1) }",
                        |start| no_parentheses(start, &head, &format!("cleanup{shown}"), "cleanup"),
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
        for (parentheses, _) in PARENTHESES {
            let written = format!("cleanup{parentheses} {{ g(1) }}");
            wrong.extend(differs(place, &written, "effect { g(1) }", |start| {
                diag(
                    Code::S077,
                    start..start + "cleanup".len(),
                    "cleanup",
                    "`cleanup` can't start a statement",
                    "Remove it, or complete the statement it belongs to.",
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
            no_parentheses(start("effect(a)"), "effect(a)", "effect(…)", "effect"),
            no_parentheses(start("mount ()"), "mount ()", "mount()", "effect"),
            no_parentheses(start("cleanup()"), "cleanup()", "cleanup()", "cleanup"),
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
