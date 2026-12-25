//! A `new()` is of the type that stands right before the name on its line. Below a tag that breaks off,
//! or a string left open, what was read before the name is a piece of text. It's no type, whatever its
//! characters would be as code: a blank before the name, or the start of a comment that ends behind the
//! `new`. So the advice has a `…` for the class, and the error of the line above stands beside it.

use laros_diagnostics::Code;

use super::{Advice, Call, Write, no_new};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What's wrong with the line above the `new`.
#[derive(Debug, Clone, Copy)]
enum Above {
    Nothing,
    /// These characters stand in a start tag, and are no attribute.
    InTheTag(&'static str),
    /// The first `<b` has no closing tag.
    TagLeftOpen,
    /// The first `"` starts a string that isn't closed.
    StringLeftOpen,
}

use Above::{InTheTag, Nothing, StringLeftOpen, TagLeftOpen};

impl Above {
    fn error(self, input: &str) -> Option<Diag> {
        match self {
            Nothing => None,
            InTheTag(written) => Some(diag(
                Code::S078,
                at(input, written, 0),
                written,
                &format!("`{written}` can't stand among a tag's attributes"),
                "Remove it, or write an attribute: name=\"text\" or name=@{value}.",
            )),
            TagLeftOpen => Some(diag(
                Code::S082,
                at(input, "<b", 0),
                "<b",
                "<b> is never closed",
                "Close it with `</b>`.",
            )),
            StringLeftOpen => Some(diag(
                Code::S007,
                at(input, "\"", 0),
                "\"",
                "this string isn't closed before the end of its line",
                "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
            )),
        }
    }
}

/// The error at the first `(` of `input`, which nothing closes.
fn never_closed(input: &str) -> Diag {
    diag(
        Code::S021,
        at(input, "(", 0),
        "(",
        "this `(` is never closed",
        "Close it with `)`.",
    )
}

/// The error behind the `*` of `input`'s `*/`, which closes no comment: no value follows the sign.
fn no_value_after_the_star(input: &str) -> Diag {
    let behind = at(input, "*/", 0).start + 1;
    diag(
        Code::S065,
        behind..behind,
        "",
        "a value is missing after `*`",
        "Write the value, or remove the `*`.",
    )
}

/// Asserts that `input` has the error of the line `above`, then `others`, and none besides.
#[track_caller]
fn assert_errors(input: &str, above: Above, others: impl IntoIterator<Item = Diag>) {
    let expected: Vec<Diag> = above.error(input).into_iter().chain(others).collect();
    assert_eq!(check(Entry::Body, input).diags, expected, "{input:?}");
}

/// The shortest one behind a tag. The parser once took the name for its own type, and panicked.
#[test]
fn a_new_left_open_below_a_broken_tag_has_an_error_beside_the_tags() {
    let input = "<b{ \nx=new(";
    let of_the_tag = InTheTag("{").error(input).expect("an error");
    assert_parse(
        "new_left_open_below_a_broken_tag",
        Entry::Body,
        input,
        &[of_the_tag, never_closed(input)],
    );
}

#[test]
fn a_new_left_open_has_its_error_whatever_is_wrong_with_the_line_above() {
    for (input, above) in [
        ("<b{ \nX=new(", InTheTag("{")),
        ("<b{ \n\nx = new(", InTheTag("{")),
        ("<b{ \nTodo x=new(", InTheTag("{")),
        ("<b{ =\nx=new(", InTheTag("{ =")),
        ("<b{ y=\nx=new(", InTheTag("{ y=")),
        ("y = 1\n<b{ \nx=new(", InTheTag("{")),
        ("y = <b{ \nx=new(", InTheTag("{")),
        ("<b{ }>a</b>\nx=new(", InTheTag("{ }")),
        ("<b{ >a</b>\nx=new(", InTheTag("{ >a</b>")),
        ("<b>a</b>\nx=new(", Nothing),
        ("\" \nx=new(", StringLeftOpen),
        ("\"//\nx=new(", StringLeftOpen),
        ("y = \"a \nx=new(", StringLeftOpen),
        ("y = \"Todo \nx=new(", StringLeftOpen),
        ("y = \"a\"\nx=new(", Nothing),
    ] {
        assert_errors(input, above, [never_closed(input)]);
    }
}

/// With no line break before it, the `new` is part of what's wrong already.
#[test]
fn a_new_on_the_line_that_breaks_off_has_no_error_of_its_own() {
    for (input, above) in [
        ("<b{ x=new(", InTheTag("{ x=new(")),
        ("<b{ x=new Todo(", InTheTag("{ x=new Todo(")),
        ("<b{ Todo x=new(", InTheTag("{ Todo x=new(")),
        ("<b{ x=new()\nz = 1\n", InTheTag("{ x=new()")),
        ("y = \" x=new(", StringLeftOpen),
        ("y = \" x=new Todo()\nz = 1\n", StringLeftOpen),
    ] {
        assert_errors(input, above, []);
    }
}

#[test]
fn an_object_below_a_line_that_breaks_off_is_of_the_type_on_its_own_line_alone() {
    let open = Write("… { a: 1 }");
    let cases: [(&str, Above, Advice<'_>); 14] = [
        ("<b{ \nx=new() { a: 1 }\nz = 1\n", InTheTag("{"), open),
        // The name starts as a type does, and is none.
        ("<b{ \nX=new() { a: 1 }\nz = 1\n", InTheTag("{"), open),
        ("Todo y = a\n<b{ \nX=new() { a: 1 }\n", InTheTag("{"), open),
        ("y = \" \nX=new() { a: 1 }\nz = 1\n", StringLeftOpen, open),
        ("y = \"Todo \nx=new() { a: 1 }\n", StringLeftOpen, open),
        ("y = \"Todo\nx=new() { a: 1 }\n", StringLeftOpen, open),
        (
            "<b{ \nTodo x=new() { a: 1 }\nz = 1\n",
            InTheTag("{"),
            Write("Todo { a: 1 }"),
        ),
        (
            "<b{ \nui.Todo x=new() { a: 1 }\n",
            InTheTag("{"),
            Write("ui.Todo { a: 1 }"),
        ),
        (
            "y = \" \nTodo x=new() { a: 1 }\n",
            StringLeftOpen,
            Write("Todo { a: 1 }"),
        ),
        (
            "<b{ \nx=new() { 1, 2 }\nz = 1\n",
            InTheTag("{"),
            Write("[1, 2]"),
        ),
        (
            "<b{ \nList<number> x=new() { 1, 2 }\n",
            InTheTag("{"),
            Write("[1, 2]"),
        ),
        ("<b{ \nx=new Todo()\nz = 1\n", InTheTag("{"), Call("Todo()")),
        (
            "<b{ \nTodo x=new Todo()\nz = 1\n",
            InTheTag("{"),
            Call("Todo()"),
        ),
        (
            "y = \" \nx=new Todo()\nz = 1\n",
            StringLeftOpen,
            Call("Todo()"),
        ),
    ];
    for (input, above, advice) in cases {
        assert_errors(input, above, [no_new(input, 0, advice)]);
    }
}

/// Laros has no `/* */`, so a `*/` further down closes nothing. The parser once looked for the type behind
/// it, and panicked, since that's behind the name too.
#[test]
fn a_comment_that_starts_in_text_and_ends_behind_the_new_hides_nothing() {
    for (input, above) in [
        ("<b>/*\n.T x=new()\n*/ Y", TagLeftOpen),
        ("<b{ /*\n.T x=new()\n*/ Y", InTheTag("{ /*")),
        ("<b>/*</b>\n.T x=new()\n*/ Y", Nothing),
        ("\"/*\n.T x=new()\n*/ Y", StringLeftOpen),
        ("y = \"/*\n.T x=new()\n*/ Y\n", StringLeftOpen),
    ] {
        assert_errors(input, above, [no_value_after_the_star(input)]);
    }
    let input = "y = \"/*\n.T x=new() { a: 1 }\n*/ Y\n";
    assert_errors(
        input,
        StringLeftOpen,
        [
            no_new(input, 0, Write("T { a: 1 }")),
            no_value_after_the_star(input),
        ],
    );
}
