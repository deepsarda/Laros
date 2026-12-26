//! `<Card title=@{t body=@{b} />`, whose first hole lacks its `}`: one error at that hole, since "a tree
//! of the whole file, an error node where the text breaks off, and everything around it intact" is
//! what a mistake leaves (Compiler → 10. The front end → The parser → Recovery). A name with a `=`
//! and a value behind it is the next attribute, and no part of the hole's code, and a `/>` is the
//! tag's own. Holes that are closed, with code that looks like an attribute, are in
//! `closed_holes_with_attributes_in_their_code`.

use laros_diagnostics::messages::S021;
use laros_syntax::SyntaxKind;

use super::hole_left_open;
use crate::around::{around, assert_none, differs};
use crate::correct_holes::left_open::never_closed;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, check, diag};

/// Code of a hole.
const CODES: [&str; 8] = [
    "t",
    "t.name",
    "f(t)",
    "f(t, 1)",
    "l[0]",
    "a + b",
    "() => save(1)",
    "if (a) b else c",
];

/// A hole with no code in it yet, and ones whose code starts on a line below the `@{`.
const EMPTY_OR_BELOW: [&str; 7] = [
    "",
    " ",
    "\n    t",
    "\n    f(t)",
    "\r\n    t.name",
    "\n\n    a + b",
    "\n    () => save(1)",
];

/// An attribute with its value, after a hole that's left open.
const ATTRIBUTES: [&str; 10] = [
    "body=@{b}",
    "body=@{f(\"x\", 1)}",
    "body=\"b\"",
    "body=\"b @{c}\"",
    // This brace is text, and closes nothing.
    "body=\"b } c\"",
    "aria-label=\"b\"",
    "on:click=@{save}",
    "on:click=@{() => {\n    save()\n  }}",
    "class:on=@{b}",
    "body=@{b} id=\"c\" open",
];

/// Tags with `§` for the attribute whose hole is left open, and `¶` for what follows it.
const TAGS: [(Entry, &str); 10] = [
    (Entry::Content, "<Card § ¶ />\n<i>z</i>\n"),
    (Entry::Content, "<Card § ¶>x</Card>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<p lang=\"a\" § ¶>x <b>y</b></p>\n<i>z</i>\n",
    ),
    (Entry::Content, "<Card\n  §\n  ¶\n/>\n<i>z</i>\n"),
    (Entry::Content, "<p §\n  ¶>x</p>\n<i>z</i>\n"),
    (Entry::Content, "<Card\r\n  §\r\n  ¶\r\n/>\r\n<i>z</i>\r\n"),
    (Entry::Content, "<p §\r\n  ¶>x</p>\r\n<i>z</i>\r\n"),
    // The hole after it is another tag's, and closed.
    (
        Entry::Content,
        "<Card § ¶ /> <i>y</i> <Card title=@{t} />\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "component C() {\n  <Card § ¶ />\n  <p>x</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <Card § ¶ />\ny = 1\n"),
];

/// What's wrong with a `title` whose hole holds `code` and lacks its `}`, in the `§` of `text`:
/// anything but one error at its `@{`, and the tree that the closed hole gives around it.
fn hole_differs((entry, text): (Entry, &str), code: &str) -> Option<String> {
    let written = format!("title=@{{{code}");
    let right = if code.trim().is_empty() {
        "title=@{t}".to_owned()
    } else {
        format!("{written}}}")
    };
    differs((entry, text), &written, &right, |start| {
        hole_error(start + "title=".len())
    })
}

/// The error at the `@{` of an attribute's value, which stands at `start`.
fn hole_error(start: usize) -> Diag {
    diag(S021::Value {}, start..start + "@{".len(), "@{")
}

#[test]
fn a_hole_left_open_before_another_attribute_is_one_error_and_the_attribute_is_read() {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        for attribute in ATTRIBUTES {
            let text = tag.replace('¶', attribute);
            for code in CODES.iter().chain(&EMPTY_OR_BELOW) {
                wrong.extend(hole_differs((entry, &text), code));
            }
        }
    }
    let codes = CODES.len() + EMPTY_OR_BELOW.len();
    assert_none(&wrong, TAGS.len() * ATTRIBUTES.len() * codes);
}

/// The `/>` ends the tag, and isn't a division and a comparison in the hole.
#[test]
fn a_hole_left_open_before_the_slash_of_its_tag_leaves_the_tag_its_end() {
    let tags = [
        (Entry::Content, "<Card § />\n<i>z</i>\n"),
        (Entry::Content, "<Card §/>\n<i>z</i>\n"),
        (Entry::Content, "<Card id=\"a\" § />\n<i>z</i>\n"),
        (Entry::Content, "<Card\n  §\n/>\n<i>z</i>\n"),
        (Entry::Content, "<Card\r\n  §\r\n/>\r\n<i>z</i>\r\n"),
        (
            Entry::Content,
            "<p>\n  <Card § /> and\n  more\n</p>\n<i>z</i>\n",
        ),
        (
            Entry::Content,
            "<Card § /> <i>y</i> <Card title=@{t} />\n<i>z</i>\n",
        ),
        (
            Entry::File,
            "component C() {\n  <Card § />\n  <p>x</p>\n}\nrecord R { string s }\n",
        ),
        (Entry::Body, "x = <Card § />\ny = 1\n"),
    ];
    let mut wrong = Vec::new();
    for tag in tags {
        for code in CODES.iter().chain(&EMPTY_OR_BELOW) {
            wrong.extend(hole_differs(tag, code));
        }
    }
    assert_none(&wrong, tags.len() * (CODES.len() + EMPTY_OR_BELOW.len()));
}

/// Names alone, like `disabled`: whether one is the next attribute or a word too many in the hole,
/// it's part of the hole's one error, and what stands after it is the tag's.
const NAMES: [&str; 3] = ["disabled", "aria-hidden", "disabled open"];

#[test]
fn a_hole_left_open_before_a_name_alone_is_one_error_and_the_tag_goes_on() {
    let tags = [
        (Entry::Content, "<Card § />\n<i>z</i>\n"),
        (Entry::Content, "<Card § id=\"c\" />\n<i>z</i>\n"),
        (Entry::Content, "<p § id=\"c\">x</p>\n<i>z</i>\n"),
        (Entry::Content, "<p\n  §\n  id=@{c}\n>x</p>\n<i>z</i>\n"),
        (
            Entry::File,
            "component C() {\n  <Card § />\n  <p>x</p>\n}\nrecord R { string s }\n",
        ),
        (Entry::Body, "x = <Card § />\ny = 1\n"),
    ];
    let mut wrong = Vec::new();
    for tag in tags {
        for code in CODES {
            for name in NAMES {
                let written = format!("title=@{{{code} {name}");
                let right = format!("title=@{{{code}}} {name}");
                wrong.extend(differs(tag, &written, &right, |start| {
                    hole_error(start + "title=".len())
                }));
            }
        }
    }
    assert_none(&wrong, tags.len() * CODES.len() * NAMES.len());
}

/// Before the tag's `>`, a name could be compared with the text after it, as in
/// `a_closing_tag_ends_an_attribute_insertion_left_open` in `attributes`. So here it's the lines
/// below that are asserted.
#[test]
fn a_hole_left_open_before_a_name_and_the_end_of_its_tag_is_one_error_on_its_line() {
    let mut wrong = Vec::new();
    for (entry, before, after) in [
        (Entry::Content, "", "<i>z</i>\n@{y}\n"),
        (
            Entry::File,
            "component C() {\n  ",
            "  <i>z</i>\n}\nrecord R { string s }\n",
        ),
    ] {
        for code in CODES {
            for name in NAMES {
                let line = format!("{before}<p title=@{{{code} {name}>x</p>\n");
                let meant = format!("{before}<p title=@{{{code}}} {name}>x</p>\n");
                let input = format!("{line}{after}");
                let checked = check(entry, &input);
                let right = check(entry, &format!("{meant}{after}"));
                assert_eq!(right.diags, [], "{meant:?}");
                let expected = hole_error(before.len() + "<p title=".len());
                let same = around(&checked.root(), &(before.len()..line.len()))
                    == around(&right.root(), &(before.len()..meant.len()));
                if checked.diags != [expected] || !same {
                    wrong.push(format!("{input:?}, same: {same}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, 2 * CODES.len() * NAMES.len());
}

/// Content has no attributes, so all of it is the hole's code, up to the closing tag. The `}` closes
/// the inner `@{`, and the outer one is the one left open.
#[test]
fn a_hole_left_open_in_content_before_what_looks_like_an_attribute_is_one_error() {
    let texts = [
        (Entry::Content, "<p>§</p>\n<i>z</i>\n"),
        (Entry::Content, "<p>a <b>§</b> c</p>\n<i>z</i>\n"),
        (
            Entry::File,
            "component C() {\n  <p>§</p>\n  <i>z</i>\n}\nrecord R { string s }\n",
        ),
        (Entry::Body, "x = <p>§</p>\ny = 1\n"),
    ];
    let codes = ["t b=@{b}", "t b=\"c\"", "f(t) b=@{b}", "b=@{b}"];
    let mut wrong = Vec::new();
    for text in texts {
        for code in codes {
            let written = format!("@{{{code}");
            wrong.extend(differs(text, &written, "@{t}", |start| {
                never_closed(start, "@{")
            }));
        }
    }
    assert_none(&wrong, texts.len() * codes.len());
}

/// Each lacks a `}` of its own. A line shows the first of its holes.
#[test]
fn holes_left_open_one_after_another_are_a_mistake_each() {
    for (input, holes) in [
        ("<Card title=@{t body=@{b />\n<i>z</i>\n", 2),
        ("<Card title=@{t body=@{b>x</Card>\n<i>z</i>\n", 2),
        ("<Card title=@{f(t) body=@{b.c foot=@{d />\n<i>z</i>\n", 3),
        ("<Card title=@{t\n  body=@{b />\n<i>z</i>\n", 2),
        (
            "<Card title=@{f(t)\n  body=@{b.c foot=@{d />\n<i>z</i>\n",
            3,
        ),
        ("<Card\n  title=@{t\n  body=@{b\n/>\n<i>z</i>\n", 2),
        ("<Card title=@{ body=@{ />\n<i>z</i>\n", 2),
    ] {
        let expected: Vec<Diag> = (0..holes).map(|nth| hole_left_open(input, nth)).collect();
        let checked = check(Entry::Content, input);
        assert_eq!(mistakes(&checked), expected, "{input:?}");
        let shown = one_for_each_line(input, expected);
        assert_eq!(checked.diags, shown, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::TAG_ATTRIBUTE), holes, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 2, "{input:?}");
    }
}
