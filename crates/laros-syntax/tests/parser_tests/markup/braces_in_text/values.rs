//! A value in braces without their `@`. Where the braces hold a name, or a path of names, it's clear
//! what was meant, so the quick fix writes the `@`. It isn't a safe one: "the program does something
//! else after the edit" (Compiler → Diagnostics → What a diagnostic is, the table of `safe`), since the
//! page shows the value then and showed the braces before.

use super::{assert_in_every_place, fixed, told};

#[test]
fn a_name_in_braces_is_one_error_whose_quick_fix_writes_its_at() {
    assert_in_every_place(&[
        fixed("«{name}»", &[Some("@{name}")], "@{name}"),
        fixed("Hello «{name}»!", &[Some("@{name}")], "Hello @{name}!"),
        fixed("«{x}»", &[Some("@{x}")], "@{x}"),
        fixed("«{ name }»", &[Some("@{name}")], "@{name}"),
        fixed("(«{name}»)", &[Some("@{name}")], "(@{name})"),
        fixed("a«{name}»b", &[Some("@{name}")], "a@{name}b"),
        // Two `\` write one, so none is left for the `@`.
        fixed("\\\\«{name}»", &[Some("@{name}")], "\\\\@{name}"),
    ]);
}

#[test]
fn a_member_in_braces_is_one_error_whose_quick_fix_writes_its_at() {
    assert_in_every_place(&[
        fixed("«{user.name}»", &[Some("@{user.name}")], "@{user.name}"),
        fixed(
            "by «{post.author.name}», today",
            &[Some("@{post.author.name}")],
            "by @{post.author.name}, today",
        ),
        fixed("«{ user.name }»", &[Some("@{user.name}")], "@{user.name}"),
    ]);
}

/// The `{{ name }}` of Vue, Angular and Handlebars. What's between the outermost braces is the value,
/// and none of them is left on the page.
#[test]
fn a_name_in_two_pairs_of_braces_loses_them_both() {
    assert_in_every_place(&[
        fixed("«{{ name }}»", &[Some("@{name}")], "@{name}"),
        fixed("«{{name}}»", &[Some("@{name}")], "@{name}"),
        fixed("«{{ user.name }}»", &[Some("@{user.name}")], "@{user.name}"),
    ]);
}

/// In React's `${price}` the `$` is a dollar sign, and in a template string's it belongs to the braces.
/// So the error is over it too, and only the writer knows what's meant.
#[test]
fn a_dollar_sign_right_before_the_braces_leaves_no_quick_fix() {
    assert_in_every_place(&[
        told("«${name}»", "@{name}"),
        told("«${price}»", "$@{price}"),
        told("costs «${ user.price }» now", "costs $@{user.price} now"),
        told("«${{ price }}»", "$@{price}"),
        told("$«${price}»", "$@{price}"),
        // This `$` stands by itself.
        fixed("$ «{price}»", &[Some("@{price}")], "$ @{price}"),
    ]);
}

/// Their line shows the first, and the next one once that's mended.
#[test]
fn several_names_on_one_line_are_a_mistake_each() {
    assert_in_every_place(&[
        fixed(
            "«{first}» «{last}»",
            &[Some("@{first}"), Some("@{last}")],
            "@{first} @{last}",
        ),
        fixed(
            "«{first}»«{last}»",
            &[Some("@{first}"), Some("@{last}")],
            "@{first}@{last}",
        ),
        fixed(
            "«{user.name}» has «{{ count }}» of «{limit}»",
            &[Some("@{user.name}"), Some("@{count}"), Some("@{limit}")],
            "@{user.name} has @{count} of @{limit}",
        ),
        // One of them is right already.
        fixed("@{first} «{last}»", &[Some("@{last}")], "@{first} @{last}"),
        fixed("\\{«{last}»\\}", &[Some("@{last}")], "\\{@{last}\\}"),
        fixed(
            "<b>«{first}»</b> <i>«{last}»</i>",
            &[Some("@{first}"), Some("@{last}")],
            "<b>@{first}</b> <i>@{last}</i>",
        ),
    ]);
}

/// Code in the braces may be a value, but as likely a piece of text with braces in it, like JSON. So
/// the error is there at the first brace, and it's for the writer to say which.
#[test]
fn a_calculation_or_a_call_in_braces_is_one_error_at_its_first_brace() {
    assert_in_every_place(&[
        told("«{»count + 1}", "@{count + 1}"),
        told("«{»items[0].name}", "@{items[0].name}"),
        told("«{»format(price)}", "@{format(price)}"),
        told("«{»a < b}", "@{a < b}"),
        told("«{»!done}", "@{!done}"),
        told("«{»\" \"}", "@{\" \"}"),
        told("«{»\"a } b\"}", "@{\"a } b\"}"),
        told("«{»1}", "@{1}"),
        // A keyword is no value.
        told("«{»if}", "\\{if\\}"),
        told("«{»\n  count + 1\n}", "@{\n  count + 1\n}"),
    ]);
}

/// "Text with many braces, like a piece of code, goes in a string": it's one error, not one for each
/// brace.
#[test]
fn text_with_braces_in_braces_is_one_error() {
    assert_in_every_place(&[
        told("«{»\"a\": 1}", "\\{\"a\": 1\\}"),
        told(
            "«{»\"a\": {\"b\": {}}}",
            "@{\"\"\"\n{\"a\": {\"b\": {}}}\n\"\"\"}",
        ),
        told("a «{» color: red }", "a \\{ color: red \\}"),
        told(
            "function f() «{» return { a: 1 } }",
            "function f() \\{ return \\{ a: 1 \\} \\}",
        ),
        told("«{»}", "\\{\\}"),
        told("«{» }", "\\{ \\}"),
    ]);
}

#[test]
fn a_brace_alone_is_an_error_that_shows_how_that_brace_is_written() {
    assert_in_every_place(&[
        told("«{»", "\\{"),
        told("«}»", "\\}"),
        told("a «{» b", "a \\{ b"),
        told("a «}» b", "a \\} b"),
        told(":-«}»", ":-\\}"),
        // Two `\` before a brace write one, and leave it bare.
        told("\\\\«{»", "\\\\\\{"),
        told("\\\\«}»", "\\\\\\}"),
        // The `{` is a real one, so this `}` closes none.
        told("\\{name«}»", "\\{name\\}"),
        told("@\\{name«}»", "@\\{name\\}"),
        told("@@\\{name«}»", "@@\\{name\\}"),
    ]);
}
