//! `cleanup` belongs to the `effect` or the `mount` right before it, and has its block in braces
//! (Language specification → Declarations → ref, mount and effect). Anywhere else it's a name
//! (Contextual keywords), so its line is one that can't be read, and what it was meant for is
//! still read. With a block and nothing to belong to, it has the error that says where it goes.

use laros_diagnostics::{
    messages::{S022, S067},
    words::Place::CalledWord,
};

use crate::{Entry, assert_errors, at, diag, of_word};

#[test]
fn without_an_effect_or_a_mount_above_it_it_says_where_it_goes() {
    let input = "a()\ncleanup { c() }\nend()\n";
    assert_errors(
        Entry::Body,
        input,
        &[of_word("cleanup", CalledWord, at(input, "cleanup", 0))],
    );
}

#[test]
fn after_an_effect_and_before_its_block_is_typed_it_is_a_name_of_its_own() {
    let input = "effect { a() } cleanup\nb()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(S067::TwoThings {}, at(input, "cleanup", 0), "cleanup")
            .not_safe_over(at(input, " ", 3), "\n")],
    );
}

/// The `}` whose `{` is missing closes nothing: "one error of its own" (Compiler → 10. The front
/// end → The parser → Recovery, item 2).
#[test]
fn without_its_opening_brace_it_is_an_error_and_so_is_its_closing_one() {
    let input = "mount Chart c = Chart(e) cleanup c.destroy()\n}\nb()\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            diag(S067::TwoThings {}, at(input, "cleanup", 0), "cleanup")
                .not_safe_over(at(input, " ", 4), "\n"),
            diag(
                S022 {
                    close: "}",
                    open: "{",
                },
                at(input, "}", 0),
                "}",
            )
            .not_safe(""),
        ],
    );
}
