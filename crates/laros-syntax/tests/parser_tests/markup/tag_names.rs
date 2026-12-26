//! What may stand as a tag's name: `tag_name = name_start { letter | decimal_digit | "_" | "-" }`
//! (Language specification → Markup → Tags). A name with a `:` or a `.` in it, as XML and JSX
//! write them, is one error over the name, and the element reads as usual, whether its closing tag
//! has the name as it was written or as the fix writes it. `<>` and `</>`, JSX's fragment, is one error at the `<>`: a body, a block and an element
//! hold any number of children side by side (rule 6: "a body may have several root elements").

use laros_diagnostics::{
    Message,
    messages::{S015, S121},
    words::Place,
};

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag, of_word};

/// The error over the name `written` of a tag, for the first sign in it that no name has.
fn no_tag_name(input: &str, written: &str) -> Diag {
    let error = if written.contains(':') {
        S121::Colon {}.into()
    } else {
        Message::from(S121::Dot {})
    };
    diag(error, at(input, written, 0), written)
}

macro_rules! no_name {
    ($($name:ident: $input:literal, $written:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::Content,
                input,
                &[no_tag_name(input, $written)],
            );
        }
    )*};
}

no_name! {
    a_tag_with_a_colon: "<svg:rect id=\"a\">x</svg:rect>\n", "svg:rect";
    a_tag_with_a_colon_that_closes_itself: "<svg:rect />\n", "svg:rect";
    a_tag_with_a_dot: "<Card.Header id=\"a\">x</Card.Header>\n", "Card.Header";
    a_tag_with_a_dot_that_closes_itself: "<Card.Header />\n", "Card.Header";
    a_tag_with_two_dots: "<Ui.Card.Header>x</Ui.Card.Header>\n", "Ui.Card.Header";
    a_tag_with_a_dot_closed_by_the_name_the_fix_writes:
        "<Card.Header>a</CardHeader>\n", "Card.Header";
    a_tag_with_a_colon_closed_by_the_name_the_fix_writes:
        "<svg><svg:rect>a</rect></svg>\n", "svg:rect";
}

/// A digit can't start a tag's name, so the `<` is the stray one of a text (Markup → Text, rule
/// 1). The `</1a>` behind it closes nothing, and its line shows the first error.
#[test]
fn a_name_that_starts_with_a_digit_is_one_error_at_its_first_bracket() {
    let input = "<p>b <1a>x</1a> c</p>\n";
    assert_parse(
        "tag_name_that_starts_with_a_digit",
        Entry::Content,
        input,
        &[diag(S015::Sign {}, at(input, "<", 1), "<").safe("&lt;")],
    );
}

/// The error at the `nth` `<>` of `input`. The quick fix takes it out, and the `</>` that belongs to it, the
/// one called `closer`, which leaves what's between them.
pub(crate) fn no_name_at_all(input: &str, nth: usize, closer: usize) -> Diag {
    let (open, close) = (at(input, "<>", nth), at(input, "</>", closer));
    of_word("<>", Place::MarkupWord, open.clone())
        .safe_over(open.start..close.end, &input[open.end..close.start])
}

macro_rules! one_fragment {
    ($($(#[$note:meta])* $name:ident: $entry:ident, $input:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(Entry::$entry, input, &[no_name_at_all(input, 0, 0)]);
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

// Where code stands around it.
one_fragment! {
    /// JSX's own shape: a component's elements in one fragment.
    a_fragment_around_a_components_body:
        File, "component C() {\n  <><p>a</p></>\n}\nnumber b = 1\n";
}

/// A value has to stay one thing, and without the two tags it may be several.
#[test]
fn a_fragment_as_a_value_is_one_error_with_no_quick_fix() {
    let returned = "function Markup f() {\n  return <>a</>\n}\nnumber b = 1\n";
    let of_an_arm = "1 => <>a</>\n_ => <b>c</b>\n";
    for (entry, input) in [(Entry::File, returned), (Entry::MatchArms, of_an_arm)] {
        let error = of_word("<>", Place::MarkupWord, at(input, "<>", 0));
        assert_errors(entry, input, &[error]);
    }
}

#[test]
fn a_fragment_in_a_fragment_is_an_error_of_its_own() {
    let input = "<>\n  <>a</> b</>\n";
    assert_errors(
        Entry::Content,
        input,
        &[no_name_at_all(input, 0, 1), no_name_at_all(input, 1, 0)],
    );
}

#[test]
fn a_fragment_is_one_error_at_its_opening_tag() {
    let input = "<div><><b>a</b> c</></div>\n";
    assert_errors(Entry::Content, input, &[no_name_at_all(input, 0, 0)]);
}

#[test]
fn two_fragments_are_one_error_each() {
    let input = "<div>\n  <>a</>\n  <>b</>\n</div>\n";
    assert_errors(
        Entry::Content,
        input,
        &[no_name_at_all(input, 0, 0), no_name_at_all(input, 1, 1)],
    );
}

#[test]
fn a_fragment_never_closed_is_the_same_one_error() {
    let input = "<div><>a</div>\n";
    assert_parse(
        "fragment_never_closed",
        Entry::Content,
        input,
        &[of_word("<>", Place::MarkupWord, at(input, "<>", 0)).safe("")],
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

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_tag_names() {
    for (name, entry, input) in [
        (
            "a_tag_with_a_colon",
            Entry::Content,
            "<svg:rect id=\"a\">x</svg:rect>\n",
        ),
        (
            "a_tag_with_two_dots",
            Entry::Content,
            "<Ui.Card.Header>x</Ui.Card.Header>\n",
        ),
        (
            "a_fragment_at_the_top_of_some_markup",
            Entry::Content,
            "<>a</>\n",
        ),
        (
            "a_fragment_as_an_arms_value",
            Entry::MatchArms,
            "1 => <>a</>\n_ => <b>c</b>\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
