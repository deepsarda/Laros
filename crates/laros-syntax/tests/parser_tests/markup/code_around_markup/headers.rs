//! The parentheses of an `@if`, an `if` or a `for` broken off right after they open, or before.
//! "One that's never closed is reported at that bracket", and the condition that isn't there is
//! that same one mistake, as is a loop where a value goes (Compiler → 10. The front end → The
//! parser → Recovery).

use laros_diagnostics::{NoteId, messages::S020};

use super::super::left_open;
use crate::recovery::behind_the_token_before;
use crate::{Entry, assert_parse, diag};

macro_rules! one_paren_left_open {
    ($($name:ident: $entry:ident, $input:literal, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::$entry,
                input,
                &[left_open(input, "(", $nth, NoteId::Quoted.with([")"]))],
            );
        }
    )*};
}

one_paren_left_open! {
    an_at_ifs_paren_left_open_before_a_closing_tag:
        File, "component C(boolean x) {\n  <p>@if (</p>\n  <b>y</b>\n}\n", 1;
    an_at_ifs_paren_left_open_after_its_condition:
        File, "component C(boolean x) {\n  <p>@if (x</p>\n  <b>y</b>\n}\n", 1;
    an_ifs_paren_left_open_at_the_end_of_a_body:
        File, "component C(boolean x) {\n  if (\n}\n", 1;
}

/// A loop can't be the value an insertion holds, and this one isn't whole either: only where it
/// breaks is reported.
#[test]
fn a_keyword_alone_in_an_insertion_is_one_error_after_it() {
    for (name, input) in [
        ("for_alone_in_an_insertion", "<p>@{for}</p>\n"),
        ("if_alone_in_an_insertion", "<p>@{if}</p>\n"),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[diag(
                S020 {
                    expected: NoteId::Quoted.with(["("]),
                    found: NoteId::Quoted.with(["}"]),
                    fix: NoteId::AddHere.with([NoteId::Quoted.with(["("])]),
                },
                behind_the_token_before(input, "}", 0),
                "",
            )],
        );
    }
}
