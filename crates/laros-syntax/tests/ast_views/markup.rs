//! What markup's and a timer's contextual words say: which timer (`TimerExpr`, Language
//! specification → Statements → Grammar, and `everyFrame`, API reference → Timers), an
//! attribute's name, its prefix and its `=` (`TagAttribute`, Markup → Attributes; the bindings,
//! API reference → 14.4), and the text a piece of content stands for (`\@`, Markup → Back to
//! code with @; `\{`, Markup → Text).

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::ast::{AttrPrefix, TagAttribute, TextPiece, TimerExpr, TimerKind};
use laros_syntax::{Parse, SyntaxKind};

use crate::{all, at, behind, clean_body, errors, parse_body_snippet, text};

#[test]
fn a_timers_word_is_its_kind() {
    let parse = clean_body(concat!(
        "after (5s) { shown = false }\n",
        "Timer poll = every(30s) { refresh() }\n",
        "everyFrame <!-- 60 a second --> (Duration step) { move(step) }\n",
    ));
    let timers: Vec<(Option<TimerKind>, String)> = all::<TimerExpr>(&parse)
        .iter()
        .map(|timer| (timer.kind(), text(timer)))
        .collect();
    assert_eq!(
        timers,
        [
            (
                Some(TimerKind::After),
                "after (5s) { shown = false }".to_owned()
            ),
            (
                Some(TimerKind::Every),
                "every(30s) { refresh() }".to_owned()
            ),
            (
                Some(TimerKind::EveryFrame),
                "everyFrame <!-- 60 a second --> (Duration step) { move(step) }".to_owned()
            ),
        ]
    );
}

/// An attribute, by its name token's range and text, whether it's written with `=`, its name's
/// prefix, and the rest of its name.
#[derive(Debug, PartialEq, Eq)]
struct Attribute {
    at: Range<usize>,
    name: String,
    has_eq: bool,
    prefix: AttrPrefix,
    rest: String,
}

/// Every attribute of `parse`, in written order.
fn attributes(parse: &Parse) -> Vec<Attribute> {
    all::<TagAttribute>(parse)
        .iter()
        .map(|attribute| {
            let name = attribute.name_token().expect("a name");
            assert_eq!(name.kind(), SyntaxKind::ATTR_NAME);
            let range = name.text_range();
            let (prefix, rest) = AttrPrefix::split(name.text());
            Attribute {
                at: range.start().into()..range.end().into(),
                name: name.text().to_owned(),
                has_eq: attribute.has_eq(),
                prefix,
                rest: rest.to_owned(),
            }
        })
        .collect()
}

#[test]
fn an_attributes_name_is_one_token_whose_prefix_says_what_it_binds() {
    let src = concat!(
        "<button class=\"a\" disabled href=@{h} on:click=@{() => go()}\n",
        "  class:done=@{d} style:--level=@{l} aria-label = \"b\" xlink:href=\"c\">Go</button>\n",
    );
    let attr = |name: &str, has_eq: bool, prefix: AttrPrefix, rest: &str| Attribute {
        at: at(src, name, 0),
        name: name.to_owned(),
        has_eq,
        prefix,
        rest: rest.to_owned(),
    };
    assert_eq!(
        attributes(&clean_body(src)),
        [
            attr("class", true, AttrPrefix::Plain, "class"),
            attr("disabled", false, AttrPrefix::Plain, "disabled"),
            attr("href", true, AttrPrefix::Plain, "href"),
            attr("on:click", true, AttrPrefix::On, "click"),
            attr("class:done", true, AttrPrefix::Class, "done"),
            attr("style:--level", true, AttrPrefix::Style, "--level"),
            attr("aria-label", true, AttrPrefix::Plain, "aria-label"),
            attr("xlink:href", true, AttrPrefix::Plain, "xlink:href"),
        ]
    );
}

/// The spec's `<input type= />` (Compiler → The front end → Recovery): the `=` is there, so it's
/// no boolean attribute, which is written with none.
#[test]
fn an_attribute_missing_its_value_still_has_its_equals_sign() {
    let src = "<input type= />\n<input type />\n";
    let parse = parse_body_snippet(src);
    assert_eq!(errors(&parse), [(Code::S065, behind(src, "=", 0))]);
    let plain = |nth: usize, has_eq: bool| Attribute {
        at: at(src, "type", nth),
        name: "type".to_owned(),
        has_eq,
        prefix: AttrPrefix::Plain,
        rest: "type".to_owned(),
    };
    assert_eq!(attributes(&parse), [plain(0, true), plain(1, false)]);
}

#[test]
fn a_prefix_ends_at_its_colon_and_is_read_in_exact_letter_case() {
    let split = |name| AttrPrefix::split(name);
    assert_eq!(split("on:"), (AttrPrefix::On, ""));
    assert_eq!(split("on:class:a"), (AttrPrefix::On, "class:a"));
    assert_eq!(split("class:on:a"), (AttrPrefix::Class, "on:a"));
    assert_eq!(split("style"), (AttrPrefix::Plain, "style"));
    assert_eq!(split("onclick"), (AttrPrefix::Plain, "onclick"));
    assert_eq!(split("On:click"), (AttrPrefix::Plain, "On:click"));
    assert_eq!(split("bind:value"), (AttrPrefix::Plain, "bind:value"));
    assert_eq!(split(":on:click"), (AttrPrefix::Plain, ":on:click"));
}

/// Every token of `parse` that is a piece of text, by its kind, its source text and the text it
/// stands for.
fn pieces(parse: &Parse) -> Vec<(SyntaxKind, String, String)> {
    parse
        .syntax()
        .descendants_with_tokens()
        .filter_map(|element| TextPiece::cast(element.into_token()?))
        .map(|piece| {
            (
                piece.syntax().kind(),
                piece.syntax().text().to_owned(),
                piece.value().to_owned(),
            )
        })
        .collect()
}

/// `\@`, `\{` and `\}` are the sign alone, in page text and in a quoted value, and a row of `\` in front of one
/// is half as long. Any other `\` is itself, and so are an `@` that starts no construct and `@@`. A string
/// inside a hole is no piece of the element's text.
#[test]
fn an_escape_stands_for_its_second_half_and_any_other_text_for_itself() {
    let parse = clean_body(concat!(
        "<p title=\"\\@if (a) @{\"@@\"} b@c.com \\\\\\{\\\\@{z}\\\\\">",
        "me@d.io @@ \\@\\{x\\}@{y} \\ &amp; \\\\\\\\@{z}\\@{w}\\\\",
        "</p>\n",
    ));
    let piece = |kind, source: &str, value: &str| (kind, source.to_owned(), value.to_owned());
    assert_eq!(
        pieces(&parse),
        [
            piece(SyntaxKind::ATTR_TEXT, "\\@", "@"),
            piece(SyntaxKind::ATTR_TEXT, "if (a) ", "if (a) "),
            piece(SyntaxKind::ATTR_TEXT, " b@c.com ", " b@c.com "),
            piece(SyntaxKind::ATTR_TEXT, "\\\\\\{", "\\{"),
            piece(SyntaxKind::ATTR_TEXT, "\\\\", "\\"),
            piece(SyntaxKind::ATTR_TEXT, "\\\\", "\\\\"),
            piece(SyntaxKind::MARKUP_TEXT, "me@d.io @@ ", "me@d.io @@ "),
            piece(SyntaxKind::MARKUP_TEXT, "\\@", "@"),
            piece(SyntaxKind::MARKUP_TEXT, "\\{", "{"),
            piece(SyntaxKind::MARKUP_TEXT, "x", "x"),
            piece(SyntaxKind::MARKUP_TEXT, "\\}", "}"),
            piece(SyntaxKind::MARKUP_TEXT, " \\ &amp; ", " \\ &amp; "),
            piece(SyntaxKind::MARKUP_TEXT, "\\\\\\\\", "\\\\"),
            piece(SyntaxKind::MARKUP_TEXT, "\\@", "@"),
            piece(SyntaxKind::MARKUP_TEXT, "{w}\\\\", "{w}\\\\"),
        ]
    );
}
