//! `cleanup` belongs to the `effect` or the `mount` right before it, and has its block in braces
//! (Language specification → Declarations → ref, mount and effect). Anywhere else it's a name
//! (Contextual keywords), so its line is one that can't be read, and what it was meant for is
//! still read.

use laros_diagnostics::{
    NoteId,
    messages::{S022, S067, S077},
};

use crate::{Diag, Entry, assert_parse, at, diag};

/// `cleanup` on the line of what it follows, with no `{` that would make it a part of it.
fn another(input: &str) -> Diag {
    diag(
        S067::AnotherItem {
            word: "cleanup",
            what: NoteId::AnotherStatement,
        },
        at(input, "cleanup", 0),
        "cleanup",
    )
}

#[test]
fn without_an_effect_or_a_mount_above_it_it_starts_nothing() {
    let input = "a()\ncleanup { c() }\nend()\n";
    assert_parse(
        "cleanup_alone",
        Entry::Body,
        input,
        &[diag(
            S077 { found: "cleanup" },
            at(input, "cleanup", 0),
            "cleanup",
        )],
    );
}

#[test]
fn after_an_effect_and_before_its_block_is_typed_it_is_a_name_of_its_own() {
    let input = "effect { a() } cleanup\nb()\n";
    assert_parse(
        "typed_cleanup_of_an_effect",
        Entry::Body,
        input,
        &[another(input)],
    );
}

/// The `}` whose `{` is missing closes nothing: "one error of its own" (Compiler → 10. The front
/// end → The parser → Recovery, item 2).
#[test]
fn without_its_opening_brace_it_is_an_error_and_so_is_its_closing_one() {
    let input = "mount Chart c = Chart(e) cleanup c.destroy()\n}\nb()\n";
    assert_parse(
        "cleanup_without_its_opening_brace",
        Entry::Body,
        input,
        &[
            another(input),
            diag(
                S022 {
                    close: "}",
                    open: "{",
                },
                at(input, "}", 0),
                "}",
            ),
        ],
    );
}
