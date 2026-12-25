//! What stands after an attribute's `=`: text in double quotes, or `@{ }` when it's code. "A value
//! written any other way is one error, over the whole value: with no quotes, in single quotes or
//! backticks, or as `{…}`, `${…}` or `#{…}`. An unquoted value runs to the next white space, `>`
//! or `/>`, and none of those ends it inside brackets that close on the same line, as in
//! `class=[a, b]`. One exception keeps HTML's paths whole: on an element that isn't a void one, a
//! value that is `/`, or that has another `/` in it, ends at the `>` alone, so in
//! `<a href=/>Home</a>` the value is `/`, and in `<a href=/x/>` it's `/x/`" (Language specification → Markup → Attributes). The rest of the tag, and the element,
//! read as if the value were well written. A value left out is the missing value of Recovery's
//! worked case `<input type= />` (Compiler → 10. The front end → The parser → Recovery). JSX's
//! `{…}` has its own cases in `attributes`.

use laros_diagnostics::Code;

use super::bad_value;
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_parse, at, diag};

macro_rules! one_bad_value {
    ($($(#[$note:meta])* $name:ident: $input:literal, $value:literal, $fix:literal $(, safe $safe:literal)?;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[bad_value(input, $value, $fix)$(.safe($safe))?],
            );
        }
    )*};
}

// In quotes Laros's text doesn't take.
one_bad_value! {
    a_value_in_single_quotes: "<p class='a b' id=\"c\">x</p>\n", "'a b'",
        "class=\"a b\"", safe "\"a b\"";
    /// A `"` can't stand in text between `"`s, so the fix writes it as HTML's text does.
    a_value_in_single_quotes_holding_double_ones: "<p class='a \"b\" c'>x</p>\n", "'a \"b\" c'",
        "class=\"a &quot;b&quot; c\"";
    a_value_in_backticks: "<p class=`a b`>x</p>\n", "`a b`", "class=\"a b\"";
    /// JavaScript's `${x}` is `@{x}` in an attribute's text.
    a_value_in_backticks_with_a_hole: "<p class=`a ${x} b`>x</p>\n", "`a ${x} b`",
        "class=\"a @{x} b\"";
    a_value_in_typographic_quotes: "<p class=“a b”>x</p>\n", "“a b”",
        "class=\"a b\"", safe "\"a b\"";
    a_value_in_typographic_single_quotes: "<p class=‘a b’>x</p>\n", "‘a b’",
        "class=\"a b\"", safe "\"a b\"";
    /// It ends at the white space, as a value with no quotes does: the `'` closes nowhere.
    a_value_whose_single_quote_is_never_closed: "<p class='a id=\"c\">x</p>\n", "'a",
        "class=\"a\"";
}

// Code in other languages' brackets.
one_bad_value! {
    a_value_in_a_dollar_hole: "<p class=${x} id=\"c\">x</p>\n", "${x}", "class=@{x}";
    a_value_in_a_hash_hole: "<p class=#{x} id=\"c\">x</p>\n", "#{x}", "class=@{x}";
    a_value_of_an_at_sign_and_a_name: "<p class=@x id=\"c\">x</p>\n", "@x", "class=@{x}";
    /// The fix's code is the person's own, whole: the lambda's `}` is no closer of the value's.
    a_handler_whose_code_ends_in_a_brace: "<button on:click={() => { save() }}>x</button>\n",
        "{() => { save() }}", "on:click=@{() => { save() }}";
    /// The outer braces are the value's, and the inner ones the map's.
    a_map_in_braces: "<Card data={{ \"a\": 1 }} />\n", "{{ \"a\": 1 }}",
        "data=@{{ \"a\": 1 }}";
    an_empty_pair_of_braces_as_a_value: "<p class={} id=\"c\">x</p>\n", "{}", "class=@{…}";
}

// With no quotes: to the next white space, `>` or `/>`.
one_bad_value! {
    a_value_with_no_quotes: "<p class=big id=\"c\">x</p>\n", "big", "class=\"big\"";
    a_path_with_no_quotes_before_the_tags_slash: "<img src=/a.png/>\n", "/a.png", "src=\"/a.png\"";
    a_path_with_no_quotes_before_a_space_and_the_slash: "<img src=/a.png />\n", "/a.png",
        "src=\"/a.png\"";
    /// The `//` is the address's, not a comment.
    an_address_with_no_quotes: "<img src=//cdn.x.y/a.png id=\"c\">\n", "//cdn.x.y/a.png",
        "src=\"//cdn.x.y/a.png\"";
    a_value_with_no_quotes_holding_an_equals_sign: "<a href=/?a=1&b=2>x</a>\n", "/?a=1&b=2",
        "href=\"/?a=1&b=2\"";
    a_value_with_no_quotes_holding_an_insertion: "<a href=/blog/@{slug}/edit>x</a>\n",
        "/blog/@{slug}/edit", "href=\"/blog/@{slug}/edit\"";
    a_value_with_no_quotes_holding_a_dollar_hole: "<a href=/blog/${slug}>x</a>\n",
        "/blog/${slug}", "href=\"/blog/@{slug}\"";
    a_value_with_no_quotes_holding_a_single_quote: "<p title=don't id=\"c\">x</p>\n", "don't",
        "title=\"don't\"";
    /// The `"` inside would end the text the fix writes, so it's written as HTML's text does.
    a_value_with_no_quotes_holding_a_double_one: "<p title=5\"x id=\"c\">x</p>\n", "5\"x",
        "title=\"5&quot;x\"";
    /// On an HTML element a number is text. On a component it's code: see below.
    a_number_on_an_element: "<input size=10 disabled>\n", "10", "size=\"10\"";
    a_number_on_a_component: "<Field size=10 open />\n", "10", "size=@{10}";
    a_boolean_on_a_component: "<Field open=true size=@{10} />\n", "true", "open=@{true}";
    a_word_on_a_component: "<Field label=Name open />\n", "Name", "label=\"Name\"";
    white_space_before_the_equals_sign_changes_nothing: "<p class =big id=\"c\">x</p>\n", "big",
        "class=\"big\"";
    /// The `>` of a `=>` is the handler's, and doesn't close the tag.
    a_handler_with_no_braces: "<button on:click=()=>save()>x</button>\n", "()=>save()",
        "on:click=@{()=>save()}";
}

// Braces with a part of the value outside them, or with only the closing one.
one_bad_value! {
    a_value_with_a_closing_brace_alone: "<Card a=b}/>\n<i>c</i>\n", "b}", "a=@{b}";
    a_value_in_braces_with_a_letter_after_them: "<Card a={b}x />\n<i>c</i>\n", "{b}x",
        "a=\"@{b}x\"";
}

// A list or a call in brackets is one value, white space and all, so the fix writes all of it, and a
// comment that stands where the value should is one too: nothing in it is an attribute with a
// mistake of its own.
one_bad_value! {
    a_list_with_no_braces: "<Card items=[a, b] id=\"c\">x</Card>\n", "[a, b]",
        "items=@{[a, b]}";
    a_list_in_a_list_on_a_component: "<Card items=[a, [b, c]] open />\n", "[a, [b, c]]",
        "items=@{[a, [b, c]]}";
    a_call_with_two_arguments: "<Card size=f(a, b) open />\n", "f(a, b)", "size=@{f(a, b)}";
    /// Brackets that don't close on their line hold no value together, so the value is the `[`.
    /// What's left of the list is still no attribute with a mistake of its own.
    a_list_over_lines: "<Card items=[\n  a,\n  b\n] open />\n", "[", "items=@{…}";
    a_list_in_parentheses_over_lines: "<Card items=([\n  a,\n  b\n]) open />\n", "([",
        "items=@{…}";
    /// A `>` in the brackets doesn't end the tag either.
    a_comparison_in_a_list: "<Card items=[a > b] id=\"c\">x</Card>\n", "[a > b]",
        "items=@{[a > b]}";
    a_javascript_comment_as_a_value: "<p class=/* a */>hi</p>\n", "/* a */", "class=\"…\"";
    a_javascript_comment_before_another_attribute: "<p class=/* a b */ id=\"c\">hi</p>\n",
        "/* a b */", "class=\"…\"";
    /// With a value after it, it's a comment: see `comments_of_javascript_in_a_tag`.
    a_javascript_comment_before_the_slash_of_its_tag: "<img alt=/* a */ />\n<i>c</i>\n", "/* a */",
        "alt=\"…\"";
    a_javascript_comment_right_before_the_slash_of_its_tag: "<img alt=/* a *//>\n<i>c</i>\n",
        "/* a */", "alt=\"…\"";
    a_javascript_comment_after_a_space_and_before_the_end_of_its_tag: "<p a= /* x */>z</p>\n<i>c</i>\n",
        "/* x */", "a=\"…\"";
    a_javascript_comment_before_the_end_of_the_tag_on_the_next_line:
        "<p class=/* a */\n>hi</p>\n", "/* a */", "class=\"…\"";
}

// Before a `/>`, which closes the tag, so the `x` after it is no content of the element's.
one_bad_value! {
    a_number_before_the_slash_of_a_component: "<Card count=5/>x\n", "5", "count=@{5}";
    a_word_before_the_slash_of_a_component: "<Card label=Name/>x\n", "Name", "label=\"Name\"";
    a_handler_before_the_slash: "<Card on:save=()=>save()/>x\n", "()=>save()",
        "on:save=@{()=>save()}";
    /// Only the last `/` stands before the `>`, and the others are the path's.
    a_path_that_ends_in_a_slash: "<img src=/a/b//>x\n", "/a/b/", "src=\"/a/b/\"";
    a_path_with_an_insertion_before_the_slash: "<Card to=/a/@{b}/>x\n", "/a/@{b}",
        "to=\"/a/@{b}\"";
    a_value_in_braces_before_the_slash: "<Card a={b}/>x\n", "{b}", "a=@{b}";
    a_value_in_single_quotes_before_the_slash: "<Card a='b'/>x\n", "'b'",
        "a=\"b\"", safe "\"b\"";
    a_single_quote_left_open_before_the_slash: "<Card a='b/>x\n", "'b", "a=\"b\"";
    /// A `/` with no `>` after it is part of the value.
    a_relative_path_with_no_quotes: "<a href=a/b/c>x</a>\n", "a/b/c", "href=\"a/b/c\"";
    a_path_before_the_slash_of_a_component: "<Card link=/x/>y\n", "/x", "link=\"/x\"";
    a_path_before_the_slash_of_a_void_element: "<img src=/a/logo.png/>y\n", "/a/logo.png",
        "src=\"/a/logo.png\"";
    /// There's no other `/` in it, so it's no path, and the tag closes itself.
    a_word_before_the_slash_of_an_element: "<p class=big/>x\n", "big", "class=\"big\"";
    /// A `/` inside braces divides, and is no path's.
    a_division_in_braces_before_the_slash_of_an_element: "<a href={y/2}/>x\n", "{y/2}",
        "href=@{y/2}";
}

// On an element that isn't a void one, a path keeps the `/` it ends in, and the `>` after it only
// ends the start tag: the element goes on to its closing tag.
one_bad_value! {
    a_slash_alone_on_an_element: "<a href=/>Home</a>\n", "/", "href=\"/\"";
    a_path_that_ends_in_a_slash_on_an_element: "<a href=/x/>y</a>\n", "/x/", "href=\"/x/\"";
    a_path_that_ends_in_a_slash_after_another_attribute:
        "<p><a id=\"c\" href=/a/b/>y</a> z</p>\n", "/a/b/", "href=\"/a/b/\"";
    an_address_that_ends_in_a_slash: "<a href=https://x.y/>z</a>\n", "https://x.y/",
        "href=\"https://x.y/\"";
    a_path_with_an_insertion_that_ends_in_a_slash: "<a href=/x/@{b}/>y</a>\n", "/x/@{b}/",
        "href=\"/x/@{b}/\"";
    a_path_that_ends_in_a_slash_on_a_custom_element: "<my-link to=/x/>y</my-link>\n", "/x/",
        "to=\"/x/\"";
    /// The `/>` was most likely meant to close the `<div>`, so the missing `</div>` is part of this
    /// mistake, and what's after the tag is no content of the element's.
    a_path_that_ends_in_a_slash_on_an_element_with_no_closing_tag: "<div data=a/b/>\n<p>c</p>\n",
        "a/b/", "data=\"a/b/\"";
    a_path_that_ends_in_a_slash_at_the_end_of_an_element: "<p>c <b id=a/b/></p>\n<i>d</i>\n",
        "a/b/", "id=\"a/b/\"";
}

/// "Runs to the next white space": the value is the `()`. The `>` of the `=>` after it, a word of
/// its own, then ends the tag, and none of what's left of the handler is a second mistake. The fix
/// writes a handler's form, since `()` alone is no code.
#[test]
fn a_handler_with_no_braces_and_spaces_in_it_is_one_error() {
    let input = "<button on:click=() => save() disabled>x</button>\n";
    assert_parse(
        "a_handler_with_no_braces_and_spaces_in_it",
        Entry::Content,
        input,
        &[bad_value(input, "()", "on:click=@{() => …}")],
    );
}

/// A `@{ }` in a quoted value closes on its line, so the tag inside it ends there too, and what's on
/// the next line is the value's text up to its `"`. The line shows the `@{` left open on it, which comes
/// before the tag left open in it, and that one's value with no quotes.
#[test]
fn a_bracket_left_open_in_a_tag_inside_a_quoted_value_is_one_error() {
    let input = "<u v=\"@{<p a=f(.\n)/>}\">t</u>\n<i>z</i>\n";
    let hole = diag(
        Code::S046,
        at(input, "@{", 0),
        "@{",
        "this `@{` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    );
    let tag = diag(
        Code::S021,
        at(input, "<p", 0).start..at(input, "<p", 0).start + 1,
        "<",
        "this `<p` is never closed",
        "Close it with `>` or `/>`.",
    );
    assert_the_first_is_shown(
        "bracket_left_open_in_a_tag_inside_a_quoted_value",
        Entry::Content,
        input,
        &[hole, tag, bad_value(input, "f(.", "a=@{…}")],
    );
}

#[test]
fn two_attributes_with_bad_values_are_one_error_each() {
    let input = "<img src=a.png\n  alt='A cat'>\n";
    assert_parse(
        "two_attributes_with_bad_values",
        Entry::Content,
        input,
        &[
            bad_value(input, "a.png", "src=\"a.png\""),
            bad_value(input, "'A cat'", "alt=\"A cat\"").safe("\"A cat\""),
        ],
    );
}

/// What's never closed is marked at its `<div`, and not over its whole tag: the mistakes on the tag's
/// other lines are mistakes of their own, and each line shows its error.
#[test]
fn a_tag_over_lines_that_nothing_closes_keeps_the_errors_of_its_other_lines() {
    let input = "<div\n  class=big\n  id='b'>\n  <p>x</p>\n";
    assert_parse(
        "tag_over_lines_that_nothing_closes",
        Entry::Content,
        input,
        &[
            diag(
                Code::S082,
                at(input, "<div", 0),
                "<div",
                "<div> is never closed",
                "Close it with `</div>`.",
            ),
            bad_value(input, "big", "class=\"big\""),
            bad_value(input, "'b'", "id=\"b\"").safe("\"b\""),
        ],
    );
}

/// The error behind the first `=` of `input`, which has no value.
fn value_missing(input: &str) -> Diag {
    let end = at(input, "=", 0).end;
    diag(
        Code::S065,
        end..end,
        "",
        "a value is missing after `=`",
        "Write the value, or remove the `=`.",
    )
}

#[test]
fn a_value_left_out_is_missing_behind_the_equals_sign() {
    for (name, input) in [
        ("value_left_out_before_the_slash", "<input type= />\n"),
        ("value_left_out_right_before_the_slash", "<Card count=/>x\n"),
        ("value_left_out_before_the_gt", "<p class=>x</p>\n"),
    ] {
        assert_parse(name, Entry::Content, input, &[value_missing(input)]);
    }
}

/// "A value missing at a line's end is one error there": the next line's name is an attribute of
/// its own, not the value.
#[test]
fn a_value_left_out_at_a_lines_end_is_missing_there() {
    let input = "<input type=\n  disabled>\n";
    assert_parse(
        "value_left_out_at_a_lines_end",
        Entry::Content,
        input,
        &[value_missing(input)],
    );
}

/// None of these is refused: white space around the `=`, quotes, signs and braces of every kind inside
/// the text, an insertion in it, `@{ }` alone, a name alone, and names with a `:` or a `-`.
#[test]
fn every_well_written_value_is_clean() {
    let input = concat!(
        "<a class = \"a\" title= \"it's `b` {3} $d #{5} 'f'\"\n",
        "  href=\"/a/@{b}/c?d=1&e=2\" id=@{f} data-g=\"\" hidden\n",
        "  class:done=@{h} on:click=@{() => i()}>x</a>\n",
    );
    assert_parse("every_well_written_value", Entry::Content, input, &[]);
}

#[test]
fn a_well_written_value_right_before_the_slash_is_clean() {
    assert_parse(
        "well_written_values_before_the_slash",
        Entry::Content,
        "<Card count=@{5}/><Card label=\"a\"/><Card open/><br/>x\n",
        &[],
    );
}
