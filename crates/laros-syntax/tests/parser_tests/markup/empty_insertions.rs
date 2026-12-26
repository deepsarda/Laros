//! An `@{ }` with no value in it is one error over it, wherever one may stand: in an element's
//! content, as an attribute's value, and in the text of one (Language specification → Markup →
//! Attributes: `Insertion = "@{" { ConstDecl end } Expression "}"`, whose value is never left
//! out). White space and comments are no value. Where code stands already, the `@{` is the one
//! mistake, empty or not (Markup → Modes → Back to code with @, rule 6).

use laros_diagnostics::messages::{S062, S065};

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

fn empty(input: &str, written: &str) -> Diag {
    diag(S065::ValueInPage {}, at(input, written, 0), written).with_its_edit(Entry::Content, input)
}

macro_rules! one_empty_insertion {
    ($($name:ident: $input:literal, $written:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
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

/// An arm takes the value itself, and the quick fix has none to leave there.
#[test]
fn an_empty_insertion_as_an_arms_value_is_one_error_with_no_quick_fix() {
    for (entry, input) in [
        (Entry::MatchArms, "1 => @{}\n_ => \"b\"\n"),
        (
            Entry::Content,
            "<p>@match (a) {\n  1 => @{}\n  _ => \"b\"\n}</p>\n",
        ),
    ] {
        assert_errors(entry, input, &[diag(S062 {}, at(input, "@{", 0), "@{")]);
    }
}

#[test]
fn an_insertion_with_a_value_and_real_braces_beside_it_are_clean() {
    assert_parse(
        "insertions_that_hold_a_value",
        Entry::Content,
        "<p class=\"a {} @{b}\" id=@{c}>@{\"\"} \\@{} \\{\\} @{ <!-- d --> e }</p>\n",
        &[],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_empty_insertions() {
    for (name, entry, input) in [
        (
            "an_insertion_holding_a_space",
            Entry::Content,
            "<p>@{ }</p>\n",
        ),
        (
            "empty_insertion_as_an_arms_value",
            Entry::MatchArms,
            "1 => @{}\n_ => \"b\"\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
