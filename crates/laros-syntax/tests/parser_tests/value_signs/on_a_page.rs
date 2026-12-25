//! JavaScript's `${` in the text of a page. The hole is read as an `@{`, as in a string (Language
//! specification → Lexical structure → Literals → Strings, rule 2). In JSX the `$` of a `${price}` shows up
//! on the page, so one of the meanings that the help lists is a `$` in front of the value.

use super::{Sentence, assert_read_as_with_the_right_signs};
use crate::around::assert_none;
use crate::markup::braces_in_text::PLACES;
use crate::recovery::mistakes;
use crate::{Entry, assert_parse, at, check};

/// Texts of a page with `§{` for the wrong sign.
const CLOSED: [&str; 34] = [
    "§{name}",
    "Hello §{name}!",
    "§{a}§{b}",
    "§{a} and @{b}",
    "@{a} and §{b}",
    "§{user.name}",
    "§{user?.name}",
    "§{xs[0]}",
    "§{ name }",
    "§{count + 1}",
    "§{format(price)}",
    // Quotes, braces and tags in the hole belong to its code.
    "§{f(\"}\")}",
    "§{a ?? \"b\"}",
    "§{f({ a: 1 })}",
    "§{if (a) \"b\" else \"c\"}",
    "§{xs.map((string x) => <b>@{x}</b>)}",
    "§{xs.map((string x) => <b>§{x}</b>)}",
    "§{\n  a\n}",
    // A string in the hole has values of its own.
    "§{\"a @{b}\"}",
    // Right behind a sign that's text, or an escape.
    "$§{price}",
    "US$§{price}",
    "$5 and §{price}",
    "me@§{x}",
    "\\@§{x}",
    "\\{§{x}\\}",
    "\\@{a} §{b}",
    "$\\{a\\} §{b}",
    // Beside other text: quotes don't make a string here.
    "\"§{x}\"",
    "'§{x}'",
    "`§{x}`",
    "it's §{x}",
    "<b>§{a}</b> <i>§{b}</i>",
    "<b title=\"@{a}\">§{b}</b>",
    "§{a} <!-- ${b} --> c",
];

#[test]
fn a_dollar_sign_before_a_hole_is_one_error_and_the_hole_is_read_as_with_an_at_sign() {
    let mut texts = Vec::new();
    for (entry, page) in PLACES {
        for text in CLOSED {
            texts.push((entry, page.replace('§', text)));
        }
    }
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 0);
}

#[test]
fn the_tree_of_a_page_with_the_wrong_sign() {
    let input = concat!(
        "<p>Hello ${user.name}, $5</p>\n",
        "<p>costs $${price} $\\{a\\} @{b}</p>\n",
        "<ul>${xs.map((string x) => <li>@{x}</li>)}</ul>\n",
    );
    let sign = |nth| Sentence::DollarSign.at(at(input, "${", nth).start);
    assert_parse(
        "page_text_with_the_wrong_sign",
        Entry::Content,
        input,
        &[sign(0), sign(1), sign(2)],
    );
}

/// Pages with `§{` for a wrong sign whose hole is never closed.
const LEFT_OPEN: [(Entry, &str); 9] = [
    (Entry::Content, "<p>a §{name</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>a §{user.name</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>a §{</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>a §{f(x)</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>a §{f(\"x\")</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>$§{price</p>\n<i>b</i>\n"),
    (Entry::Content, "<p>@{a} §{b</p>\n<i>b</i>\n"),
    (
        Entry::Content,
        "<div>\n  <p>§{name</p>\n  <b>c</b>\n</div>\n",
    ),
    (
        Entry::File,
        "component C(string s) {\n  <p>§{s</p>\n}\nrecord Below { string s }\n",
    ),
];

/// "It has had its error, so a missing `}` gives no second one" (Compiler → 10. The front end → The parser
/// → Recovery): both are found at the sign, and its line shows the sign's. With the right sign, the missing
/// `}` is the one error.
#[test]
fn a_hole_with_the_wrong_sign_that_is_left_open_shows_the_error_of_its_sign_alone() {
    let texts = LEFT_OPEN.map(|(entry, page)| (entry, page.to_owned()));
    for (entry, page) in &texts {
        let right = page.replace('§', "@");
        assert_eq!(mistakes(&check(*entry, &right)).len(), 1, "{right:?}");
    }
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 1);
}

#[test]
fn the_tree_of_a_page_with_the_wrong_sign_left_open() {
    let input = "<p>a ${b</p>\n<p>c</p>\n<p>${</p>\n<p>d</p>\n";
    let sign = |nth| Sentence::DollarSign.at(at(input, "${", nth).start);
    assert_parse(
        "page_text_with_the_wrong_sign_left_open",
        Entry::Content,
        input,
        &[sign(0), sign(1)],
    );
}

/// "Any other `$` is text", so a price needs nothing, and neither does a `$` in front of a value.
#[test]
fn a_dollar_sign_that_opens_no_hole_is_text_of_a_page() {
    let texts = [
        "$",
        "$5",
        "5$",
        "US$ 5",
        "$5.99 and $6",
        "$$",
        "$name",
        "$(a)",
        "$[a]",
        "$_",
        "$@",
        "@$",
        "$@{price}",
        "$ @{price}",
        "$$@{price}",
        "US$@{price}",
        "$\\{name\\}",
        "$\\{",
        "$<b>5</b>",
        "<b>$</b>@{price}",
        "@{\"$\"}@{price}",
        "@{\"$5\"}",
        "@{\"$@{price}\"}",
        "$ <!-- a { b -->",
        "costs $5, and @{name} pays $@{price}",
        "`$name`",
        "\"$5\"",
    ];
    let mut wrong = Vec::new();
    for (entry, page) in PLACES {
        for text in texts {
            let input = page.replace('§', text);
            let found = check(entry, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * texts.len());
}

/// Neither a comment nor what's in a `<style>` or a `<script>` is text of the page, and JavaScript has its
/// own strings there.
#[test]
fn a_dollar_sign_before_a_hole_is_no_error_where_no_page_text_stands() {
    for input in [
        "<!-- ${a} --><p>b</p>\n",
        "<p>a <!-- ${b --> c</p>\n",
        "<style>p::after { content: \"${b}\"; }</style>\n",
        "<script>const a = `b ${c}`;</script>\n",
    ] {
        assert_eq!(check(Entry::Content, input).diags, [], "{input:?}");
    }
}

#[test]
fn a_hole_that_is_left_open_behind_a_backslash_shows_the_error_of_its_sign_alone() {
    for input in ["<p>a \\${b</p>\n<i>c</i>\n", "<p>\\${</p>\n<i>c</i>\n"] {
        let sign = Sentence::DollarSignBehindABackslash.at(at(input, "${", 0).start);
        assert_eq!(check(Entry::Content, input).diags, [sign], "{input:?}");
    }
}
