//! Texts with signs, backslashes and values, written out one by one: what each shows on a page, in a quoted
//! attribute value and in a string, or which error it has there.

use laros_diagnostics::Code;

use super::model::{Kind, Mistake, Shown, read};
use super::{STRINGS_FOLLOW_THE_RULES, Seen, places};
use crate::around::assert_none;
use crate::markup::bare;
use crate::{Entry, assert_parse, at, check};

/// Correct texts, and what every place shows for them: `«name»` is the value of `name`.
const SAME_EVERYWHERE: [(&str, &str); 26] = [
    ("@{name}", "«name»"),
    ("Hello @{name}!", "Hello «name»!"),
    ("@{ user.name }", "«user.name»"),
    ("@{a}@{b}", "«a»«b»"),
    ("\\@{name}", "@{name}"),
    ("@\\{name\\}", "@{name}"),
    ("\\@\\{name\\}", "@{name}"),
    ("\\@{a} and @{b}", "@{a} and «b»"),
    ("\\@{a @{b} c}", "@{a «b» c}"),
    ("\\@{a", "@{a"),
    ("@@{name}", "@«name»"),
    ("\\@@{name}", "@«name»"),
    ("$@{price}", "$«price»"),
    ("$\\{name\\}", "${name}"),
    ("$5 and 5$", "$5 and 5$"),
    ("deep@example.com", "deep@example.com"),
    ("@deep and @ deep", "@deep and @ deep"),
    ("a@@b", "a@@b"),
    ("\\@if (x) \\{ y \\}", "@if (x) { y }"),
    ("[0-9]\\{4\\}", "[0-9]{4}"),
    ("a@\\{2\\}", "a@{2}"),
    ("\\\\@{dir}", "\\«dir»"),
    ("C:\\\\@{dir}", "C:\\«dir»"),
    ("C:\\@{dir}", "C:@{dir}"),
    ("C:\\\\\\@{dir}", "C:\\@{dir}"),
    ("C:\\\\\\\\@{dir}", "C:\\\\«dir»"),
];

#[derive(Debug)]
enum Reads {
    Shows(&'static str),
    /// The one error, and where in the text it starts.
    Wrong(Code, usize),
}
use Reads::{Shows, Wrong};

/// Texts that aren't the same everywhere: on a page, in an attribute, in a string.
const DIFFERENT: [(&str, [Reads; 3]); 17] = [
    (
        "{name}",
        [Wrong(Code::S191, 0), Wrong(Code::S191, 0), Shows("{name}")],
    ),
    (
        "Hello {name}!",
        [
            Wrong(Code::S191, 6),
            Wrong(Code::S191, 6),
            Shows("Hello {name}!"),
        ],
    ),
    (
        "${name}",
        [
            Wrong(Code::S193, 0),
            Wrong(Code::S193, 0),
            Wrong(Code::S193, 0),
        ],
    ),
    (
        "\\\\${name}",
        [
            Wrong(Code::S193, 2),
            Wrong(Code::S193, 2),
            Wrong(Code::S193, 2),
        ],
    ),
    // A `$` needs no `\`, so in a string `\$` is an escape that there isn't.
    (
        "\\${name}",
        [
            Wrong(Code::S193, 1),
            Wrong(Code::S193, 1),
            Wrong(Code::S009, 0),
        ],
    ),
    (
        "for \\$5",
        [Shows("for \\$5"), Shows("for \\$5"), Wrong(Code::S009, 4)],
    ),
    (
        "{open: true}",
        [
            Wrong(Code::S191, 0),
            Shows("{open: true}"),
            Shows("{open: true}"),
        ],
    ),
    (
        "[0-9]{4}",
        [Wrong(Code::S191, 5), Shows("[0-9]{4}"), Shows("[0-9]{4}")],
    ),
    // The `\` is only for the `@`, so the braces are still bare. The `@` is there, so nobody is told to
    // write one.
    (
        "\\@if (x) { y z }",
        [
            Wrong(Code::S191, 9),
            Shows("@if (x) { y z }"),
            Shows("@if (x) { y z }"),
        ],
    ),
    (
        "\\@for (a in b) { y z }",
        [
            Wrong(Code::S191, 15),
            Shows("@for (a in b) { y z }"),
            Shows("@for (a in b) { y z }"),
        ],
    ),
    (
        "\\@{a {b} c}",
        [
            Wrong(Code::S191, 5),
            Wrong(Code::S191, 5),
            Shows("@{a {b} c}"),
        ],
    ),
    (
        "\\@{a} b}",
        [Wrong(Code::S191, 7), Shows("@{a} b}"), Shows("@{a} b}")],
    ),
    // Outside strings, a `\` that has no sign behind it is text.
    (
        "C:\\dir",
        [Shows("C:\\dir"), Shows("C:\\dir"), Wrong(Code::S009, 2)],
    ),
    ("\\d+", [Shows("\\d+"), Shows("\\d+"), Wrong(Code::S009, 0)]),
    (
        "\\\\server",
        [Shows("\\\\server"), Shows("\\\\server"), Shows("\\server")],
    ),
    (
        "C:\\\\dir",
        [Shows("C:\\\\dir"), Shows("C:\\\\dir"), Shows("C:\\dir")],
    ),
    ("a\\nb", [Shows("a\\nb"), Shows("a\\nb"), Shows("a\nb")]),
];

impl Kind {
    /// What a text of [`DIFFERENT`] reads as here.
    fn of(self, [page, quoted, string]: &[Reads; 3]) -> &Reads {
        match self {
            Self::Page => page,
            Self::Quoted => quoted,
            Self::String => string,
        }
    }
}

/// What's shown, as one text.
fn as_text(shown: &[Shown]) -> String {
    let piece = |piece: &Shown| match piece {
        Shown::Text(text) => text.clone(),
        Shown::Value(name) => format!("«{name}»"),
    };
    shown.iter().map(piece).collect()
}

fn reads(seen: &Seen, expected: &Reads) -> bool {
    match (expected, &seen.diags[..]) {
        (Shows(text), []) => as_text(&seen.shown) == *text,
        (Wrong(code, at), [error]) => seen.is_at(error, *code, *at),
        _ => false,
    }
}

fn told(seen: &Seen, expected: &Reads) -> String {
    let shown = as_text(&seen.shown);
    format!(
        "{:?}: {expected:?}\n  shows {shown:?}\n  {:?}",
        seen.input, seen.diags
    )
}

#[test]
fn a_text_with_signs_values_and_escapes_shows_the_same_in_every_place() {
    let mut wrong = Vec::new();
    for (text, shown) in SAME_EVERYWHERE {
        for place in places() {
            let seen = place.see(text);
            if !reads(&seen, &Shows(shown)) {
                wrong.push(told(&seen, &Shows(shown)));
            }
        }
    }
    assert_none(&wrong, SAME_EVERYWHERE.len() * places().len());
}

#[test]
fn a_text_that_is_a_mistake_in_one_place_only_reads_as_that_place_says() {
    let mut wrong = Vec::new();
    for (text, expected) in &DIFFERENT {
        for place in places() {
            let expected = place.kind.of(expected);
            let seen = place.see(text);
            if !reads(&seen, expected) {
                wrong.push(told(&seen, expected));
            }
        }
    }
    assert_none(&wrong, DIFFERENT.len() * places().len());
}

/// The model that every short text is compared with gives what's written out here, so it's the same rules.
#[test]
fn the_model_reads_each_text_as_it_is_written_here() {
    for kind in [Kind::Page, Kind::Quoted, Kind::String] {
        for (text, shown) in SAME_EVERYWHERE {
            let read = read(kind, text).map(|read| as_text(&read));
            assert_eq!(read, Ok(shown.to_owned()), "{text:?} as {kind:?}");
        }
        for (text, expected) in &DIFFERENT {
            let expected = match *kind.of(expected) {
                Shows(shown) => Ok(shown.to_owned()),
                Wrong(code, at) => Err(Mistake::Of(code, at)),
            };
            let read = read(kind, text).map(|read| as_text(&read));
            assert_eq!(read, expected, "{text:?} as {kind:?}");
        }
    }
}

/// Such a path is common on Windows. In a string, the `\` would write the quote.
#[test]
fn a_path_may_end_in_a_backslash_on_a_page_and_before_the_quote_of_an_attribute() {
    for place in places() {
        if place.kind != Kind::String {
            let seen = place.see("C:\\dir\\");
            assert!(
                reads(&seen, &Shows("C:\\dir\\")),
                "{}",
                told(&seen, &Shows("C:\\dir\\"))
            );
        }
    }
}

/// Each correct text once more, in the `§` of `code`, for its whole tree.
fn each_correct_text_in(code: &str) -> String {
    SAME_EVERYWHERE
        .iter()
        .map(|(text, _)| code.replace('§', text) + "\n")
        .collect()
}

#[test]
fn a_page_whose_texts_have_signs_values_and_escapes() {
    assert_parse(
        "texts_with_signs_values_and_escapes_on_a_page",
        Entry::Content,
        &each_correct_text_in("<p>§</p>"),
        &[],
    );
}

#[test]
fn attributes_with_signs_values_and_escapes_between_their_quotes() {
    assert_parse(
        "texts_with_signs_values_and_escapes_in_attributes",
        Entry::Content,
        &each_correct_text_in("<img alt=\"§\" />"),
        &[],
    );
}

#[test]
fn strings_with_signs_values_and_escapes() {
    if STRINGS_FOLLOW_THE_RULES {
        let input = each_correct_text_in("x = \"§\"") + "Regex twice = regex(\"a@\\{2\\}\")\n";
        assert_parse(
            "texts_with_signs_values_and_escapes_in_strings",
            Entry::Body,
            &input,
            &[],
        );
    }
}

#[test]
fn a_value_in_a_string_in_the_value_of_an_attribute() {
    if STRINGS_FOLLOW_THE_RULES {
        assert_parse(
            "a_value_in_a_string_in_the_value_of_an_attribute",
            Entry::Content,
            "<p title=\"a @{f(\"b @{c} \\@{d}\")} \\@{e}\">z</p>\n",
            &[],
        );
    }
}

/// An `@` before a real `@if` is only a sign.
#[test]
fn a_block_right_behind_an_at_sign_and_one_whose_signs_are_all_escaped() {
    assert_parse(
        "a_block_behind_an_at_sign_and_one_written_as_text",
        Entry::Content,
        "<p>@@if (x) { <b>y</b> }</p>\n<p>\\@if (x) \\{ <b>y</b> \\}</p>\n",
        &[],
    );
}

/// The `}` that closes a `\@{` may stand behind other elements, and is text there.
#[test]
fn an_escaped_insertion_around_an_element() {
    assert_parse(
        "an_escaped_insertion_around_an_element",
        Entry::Content,
        "<p>\\@{<b>x</b>}</p>\n<p>\\@{a <b>@{b}</b> <i>\\@{c}</i> d}</p>\n",
        &[],
    );
}

/// Only the text of the element that has the `\@{` closes it. A `}` anywhere else is as bare as without.
#[test]
fn an_escaped_insertion_is_not_closed_by_a_brace_in_another_element() {
    for (input, brace) in [
        ("<p>\\@{<b>}</b></p>\n", 0),
        ("<p>\\@{<b>x}</b>}</p>\n", 0),
        ("<div><p>\\@{a</p> }</div>\n", 0),
        ("<div>\\@{<p>a} b</p> c}</div>\n", 0),
        ("<p>\\@{a}}</p>\n", 1),
    ] {
        let expected = [bare(input, at(input, "}", brace))];
        assert_eq!(check(Entry::Content, input).diags, expected, "{input:?}");
    }
}
