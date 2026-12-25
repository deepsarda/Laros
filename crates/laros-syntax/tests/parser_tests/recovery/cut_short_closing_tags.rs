//! A closing tag still being typed, `</p` with no `>`: "`</` ends an element's content"
//! (Compiler → 10. The front end → The parser → Recovery, rule 1's table), so the tag closes its
//! element, and its missing `>` is the one error, at what stands in its place. That token and the
//! rest of its run are one error node of the tag, up to a token the code around it takes: a
//! list's `,`, or the line's end.

use laros_diagnostics::Code;

use super::{assert_the_first_is_shown, behind_the_token_before};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the first `found` of `input`, which stands where the closing tag's `>` goes.
fn expected_close(input: &str, found: &str) -> Diag {
    diag(
        Code::S020,
        at(input, found, 0),
        found,
        &format!("expected `>`, found `{found}`"),
        &format!("Remove `{found}`, or write `>` in its place."),
    )
}

/// The error of a declaration with no name, before its `{`.
fn no_name(input: &str) -> Diag {
    diag(
        Code::S020,
        behind_the_token_before(input, "{", 0),
        "",
        "expected a name, found `{`",
        "Add a name here.",
    )
}

fn block_never_closed(input: &str) -> Diag {
    diag(
        Code::S021,
        at(input, "{", 0),
        "{",
        "this `{` is never closed",
        "Close it with `}` where its block ends.",
    )
}

macro_rules! in_a_value {
    ($($name:ident: $input:literal, found $found:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Body,
                input,
                &[expected_close(input, $found)],
            );
        }
    )*};
}

in_a_value! {
    a_closing_tag_cut_short_at_the_end_of_a_value: "x = <p></p.\ny = 2\n", found ".";
    a_closing_tag_cut_short_in_a_list: "x = [<p></p. 2, 3]\ny = 2\n", found ".";
    a_closing_tag_cut_short_before_an_operator: "x = <p></p + 1\ny = 2\n", found "+";
}

/// The file ends inside the block too, which is a mistake of its own, as the declaration's missing name
/// is. Where they stand on one line, it shows the first: the name, which is missing right before
/// the `{`.
#[test]
fn a_closing_tag_cut_short_at_the_end_of_a_file() {
    let input = "function void f(){\n  <p></p.";
    assert_parse(
        "a_closing_tag_cut_short_in_an_open_function",
        Entry::File,
        input,
        &[block_never_closed(input), expected_close(input, ".")],
    );
    for (name, input) in [
        (
            "a_closing_tag_cut_short_in_an_open_component",
            "component{<label></label.",
        ),
        ("a_closing_tag_cut_short_in_an_open_page", "page{<p></p."),
    ] {
        assert_the_first_is_shown(
            name,
            Entry::File,
            input,
            &[
                no_name(input),
                block_never_closed(input),
                expected_close(input, "."),
            ],
        );
    }
}
