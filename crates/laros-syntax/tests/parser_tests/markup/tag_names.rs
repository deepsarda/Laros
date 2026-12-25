//! What may stand as a tag's name: `tag_name = name_start { letter | decimal_digit | "_" | "-" }`
//! (Language specification → Markup → Tags). A name with a `:` or a `.` in it, as XML and JSX
//! write them, is one error over the name, and the element reads as usual, whether its closing tag
//! has the name as it was written or as the fix writes it. `<>` and `</>`, JSX's fragment, is one error at the `<>`: a body, a block and an element
//! hold any number of children side by side (rule 6: "a body may have several root elements").

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn no_tag_name(input: &str, written: &str, fix: &str) -> Diag {
    diag(
        Code::S121,
        at(input, written, 0),
        written,
        &format!(
            "`{written}` can't name a tag: a tag's name is made of letters, digits, `_` and `-`"
        ),
        &format!("Write one name, like <{fix}>."),
    )
}

macro_rules! no_name {
    ($($name:ident: $input:literal, $written:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[no_tag_name(input, $written, $fix)],
            );
        }
    )*};
}

no_name! {
    a_tag_with_a_colon: "<svg:rect id=\"a\">x</svg:rect>\n", "svg:rect", "rect";
    a_tag_with_a_colon_that_closes_itself: "<svg:rect />\n", "svg:rect", "rect";
    a_tag_with_a_dot: "<Card.Header id=\"a\">x</Card.Header>\n", "Card.Header", "CardHeader";
    a_tag_with_a_dot_that_closes_itself: "<Card.Header />\n", "Card.Header", "CardHeader";
    a_tag_with_two_dots: "<Ui.Card.Header>x</Ui.Card.Header>\n", "Ui.Card.Header", "UiCardHeader";
    a_tag_with_a_dot_closed_by_the_name_the_fix_writes:
        "<Card.Header>a</CardHeader>\n", "Card.Header", "CardHeader";
    a_tag_with_a_colon_closed_by_the_name_the_fix_writes:
        "<svg><svg:rect>a</rect></svg>\n", "svg:rect", "rect";
}

/// A digit can't start a tag's name, so the `<` is the stray one of a text (Markup → Text, rule
/// 1), and the `</1a>` written for it is part of that mistake.
#[test]
fn a_name_that_starts_with_a_digit_is_one_error_at_its_first_bracket() {
    let input = "<p>b <1a>x</1a> c</p>\n";
    assert_parse(
        "tag_name_that_starts_with_a_digit",
        Entry::Content,
        input,
        &[diag(
            Code::S015,
            at(input, "<", 1),
            "<",
            "a < in text always starts a tag or a comment, and this one starts neither",
            "Write &lt; for the character: b &lt;1a.",
        )
        .safe("&lt;")],
    );
}

fn no_name_at_all(input: &str, nth: usize) -> Diag {
    diag(
        Code::S124,
        at(input, "<>", nth),
        "<>",
        "a tag needs a name, and `<>` has none",
        "Remove it and its `</>`: markup holds any number of children side by side.",
    )
}

macro_rules! one_fragment {
    ($($(#[$note:meta])* $name:ident: $entry:ident, $input:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(stringify!($name), Entry::$entry, input, &[no_name_at_all(input, 0)]);
        }
    )*};
}

// Its `</>` is the other half of the same mistake, whatever stands between them.
one_fragment! {
    a_fragment_at_the_top_of_some_markup: Content, "<>a</>\n";
    a_fragment_around_an_element: Content, "<>\n  <p>a</p>\n</>\n<b>c</b>\n";
    a_fragment_with_nothing_in_it: Content, "<p>a <></> b</p>\n";
    a_fragment_in_an_ifs_block: Content, "<p>@if (a) { <>b</> } else { c }</p>\n";
}

// Where code stands around it: a body, a value, and an arm's value.
one_fragment! {
    /// JSX's own shape: a component's elements in one fragment.
    a_fragment_around_a_components_body:
        File, "component C() {\n  <><p>a</p></>\n}\nnumber b = 1\n";
    a_fragment_a_function_returns:
        File, "function Markup f() {\n  return <>a</>\n}\nnumber b = 1\n";
    a_fragment_as_a_constants_value: File, "Markup m = <>a <b>c</b></>\nnumber b = 1\n";
    a_fragment_as_an_arms_value: MatchArms, "1 => <>a</>\n_ => <b>c</b>\n";
}

#[test]
fn a_fragment_in_a_fragment_is_an_error_of_its_own() {
    let input = "<>\n  <>a</> b</>\n";
    assert_parse(
        "fragment_in_a_fragment",
        Entry::Content,
        input,
        &[no_name_at_all(input, 0), no_name_at_all(input, 1)],
    );
}

#[test]
fn a_fragment_is_one_error_at_its_opening_tag() {
    let input = "<div><><b>a</b> c</></div>\n";
    assert_parse(
        "fragment_in_an_element",
        Entry::Content,
        input,
        &[no_name_at_all(input, 0)],
    );
}

#[test]
fn two_fragments_are_one_error_each() {
    let input = "<div>\n  <>a</>\n  <>b</>\n</div>\n";
    assert_parse(
        "two_fragments_in_an_element",
        Entry::Content,
        input,
        &[no_name_at_all(input, 0), no_name_at_all(input, 1)],
    );
}

#[test]
fn a_fragment_never_closed_is_the_same_one_error() {
    let input = "<div><>a</div>\n";
    assert_parse(
        "fragment_never_closed",
        Entry::Content,
        input,
        &[no_name_at_all(input, 0)],
    );
}

/// Every name the grammar allows, and text that only looks like a tag.
#[test]
fn names_the_grammar_allows_are_clean() {
    assert_parse(
        "tag_names_the_grammar_allows",
        Entry::Content,
        concat!(
            "<h1>a</h1><my-widget>b</my-widget><CardHeader>c</CardHeader><Card_2 />\n",
            "svg:rect, Card.Header &lt;> e\n",
        ),
        &[],
    );
}
