//! An `@{ }` with no value in it is one error over it, wherever one may stand: in an element's
//! content, as an attribute's value, and in the text of one (Language specification → Markup →
//! Attributes: `Insertion = "@{" { ConstDecl end } Expression "}"`, whose value is never left
//! out). White space and comments are no value. Where code stands already, the `@{` is the one
//! mistake, empty or not (Markup → Modes → Back to code with @, rule 6).

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn empty(input: &str, written: &str) -> Diag {
    diag(
        Code::S125,
        at(input, written, 0),
        written,
        "this @{ } is empty, and it inserts the value written in it",
        "Write a value between its braces, or remove it.",
    )
}

macro_rules! one_empty_insertion {
    ($($name:ident: $input:literal, $written:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[empty(input, $written)],
            );
        }
    )*};
}

one_empty_insertion! {
    an_empty_insertion_in_text: "<p>a @{} b</p>\n", "@{}";
    an_insertion_holding_a_space: "<p>@{ }</p>\n", "@{ }";
    an_insertion_holding_a_line_break: "<p>@{\n}</p>\n", "@{\n}";
    an_insertion_holding_a_comment: "<p>@{ <!-- c --> } b</p>\n", "@{ <!-- c --> }";
    an_empty_insertion_as_an_attributes_value: "<p class=@{} id=\"c\">x</p>\n", "@{}";
    an_empty_insertion_in_an_attributes_text: "<p class=\"a @{} b\">x</p>\n", "@{}";
}

/// An arm takes the value itself, and there's none of the person's own to write in the fix.
#[test]
fn an_empty_insertion_as_an_arms_value_is_one_error_whose_fix_leaves_the_value_open() {
    for (name, entry, input) in [
        (
            "empty_insertion_as_an_arms_value",
            Entry::MatchArms,
            "1 => @{}\n_ => \"b\"\n",
        ),
        (
            "empty_insertion_as_an_arms_value_in_markup",
            Entry::Content,
            "<p>@match (a) {\n  1 => @{}\n  _ => \"b\"\n}</p>\n",
        ),
    ] {
        assert_parse(
            name,
            entry,
            input,
            &[diag(
                Code::S023,
                at(input, "@{", 0),
                "@{",
                "an arm's value is code already, so @{ } isn't needed here",
                "Write the value itself: 1 => ….",
            )],
        );
    }
}

#[test]
fn an_insertion_with_a_value_and_real_braces_beside_it_are_clean() {
    assert_parse(
        "insertions_that_hold_a_value",
        Entry::Content,
        "<p class=\"a {} @{b}\" id=@{c}>@{\"\"} @@\\{\\} \\{\\} @{ <!-- d --> e }</p>\n",
        &[],
    );
}
