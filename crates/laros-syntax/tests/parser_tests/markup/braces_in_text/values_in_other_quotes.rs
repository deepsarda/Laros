//! A value in single quotes or backticks that's nothing but a name in braces, like `class='{name}'`. The
//! error is the quotes', since a value "in single quotes or backticks" is "one error, over the whole value"
//! (Language specification → Markup → Attributes). Its advice can't be `class="{name}"`, since a name in
//! braces is an error in double quotes too (Language specification → Markup → Text, rule 1). So it's
//! `class=@{name}`, and `"Hello @{name}"` with other text beside it. The braces may have been meant as text,
//! so no edit that writes a value is safe.

use laros_diagnostics::Code;

use super::attribute_values::{TAGS, VALUES, name_in};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// The kinds of quotes that a value can't have, and whether a quick fix changes a value in them. None does
/// in backticks, whatever stands there.
const QUOTES: [([&str; 2], bool); 3] =
    [(["'", "'"], true), (["“", "”"], true), (["`", "`"], false)];

/// The error over `value`, which starts at byte `start` and is written right as `attribute`.
fn refused(start: usize, value: &str, attribute: &str) -> Diag {
    diag(
        Code::S120,
        start..start + value.len(),
        value,
        "an attribute's value goes in double quotes, or in @{ } when it's code",
        &format!("Write `{attribute}`."),
    )
}

#[test]
fn a_name_in_braces_in_other_quotes_is_one_error_that_writes_its_value() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for ([open, close], has_edit) in QUOTES {
            for (_, braces, right) in VALUES {
                let value = format!("{open}{braces}{close}");
                let attribute = format!("{}={right}", name_in(tag.1));
                wrong.extend(differs(tag, &value, right, |start| {
                    let error = refused(start, &value, &attribute);
                    if has_edit {
                        error.not_safe(right)
                    } else {
                        error
                    }
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * VALUES.len());
}

/// The `$` may be a dollar sign, or part of a template string's braces.
#[test]
fn a_dollar_sign_before_the_braces_in_other_quotes_leaves_no_quick_fix() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for value in ["'${count}'", "“${count}”"] {
            let attribute = format!("{}=@{{count}}", name_in(tag.1));
            wrong.extend(differs(tag, value, "@{count}", |start| {
                refused(start, value, &attribute)
            }));
        }
        let attribute = format!("{}=\"@{{count}}\"", name_in(tag.1));
        wrong.extend(differs(tag, "`${count}`", "\"@{count}\"", |start| {
            refused(start, "`${count}`", &attribute)
        }));
    }
    assert_none(&wrong, TAGS.len() * 3);
}

/// JSX's `{"…"}` is a string, and its text has the braces in it. Laros writes that as an insertion.
#[test]
fn a_string_in_braces_of_its_own_keeps_the_braces_in_its_text() {
    let (value, right) = ("{\"{count}\"}", "@{\"{count}\"}");
    let mut wrong = Vec::new();
    for tag in TAGS {
        let attribute = format!("{}={right}", name_in(tag.1));
        wrong.extend(differs(tag, value, right, |start| {
            refused(start, value, &attribute)
        }));
    }
    assert_none(&wrong, TAGS.len());
}

/// An event takes the function itself, and `class:done` the value. A name of React's or of HTML's is
/// written another way in Laros, and an edit changes the value alone, so there's none.
#[test]
fn an_event_a_binding_and_a_name_from_elsewhere_get_the_name_as_code() {
    let mut wrong = Vec::new();
    for (tag, value, attribute, edit) in [
        (
            "<b class:done=§>x</b>",
            "'{done}'",
            "class:done=@{done}",
            Some("@{done}"),
        ),
        (
            "<li key=§>x</li>",
            "'{todo.id}'",
            "key=@{todo.id}",
            Some("@{todo.id}"),
        ),
        ("<b on:click=§>x</b>", "'{save}'", "on:click=@{save}", None),
        (
            "<b on:click=§>x</b>",
            "'{ save }'",
            "on:click=@{save}",
            None,
        ),
        ("<b onclick=§>x</b>", "'{save}'", "on:click=@{save}", None),
        ("<b onClick=§>x</b>", "`{save}`", "on:click=@{save}", None),
        ("<b className=§>x</b>", "'{name}'", "class=@{name}", None),
        ("<label htmlFor=§>x</label>", "'{id}'", "for=@{id}", None),
    ] {
        let (_, right) = attribute.split_once('=').expect("a value");
        wrong.extend(differs((Entry::Content, tag), value, right, |start| {
            let error = refused(start, value, attribute);
            match edit {
                Some(edit) => error.not_safe(edit),
                None => error,
            }
        }));
    }
    assert_none(&wrong, 8);
}

/// Each name goes between the double quotes as its value. A pattern's `\p{L}` was most likely meant as text,
/// so there it's the braces that go in, each with its `\`.
#[test]
fn a_name_beside_other_text_in_other_quotes_is_written_as_it_goes_in_double_ones() {
    let texts = [
        ("Use {name} here", "Use @{name} here"),
        ("{first} {last}", "@{first} @{last}"),
        ("{first}{last}", "@{first}@{last}"),
        ("/users/{id}", "/users/@{id}"),
        ("{ user.id }/edit", "@{user.id}/edit"),
        ("{0} {{a}}", "{0} @{a}"),
        ("\\\\{a}", "\\\\@{a}"),
        ("\\p{L}+", "\\p\\{L\\}+"),
        ("[\\p{L} ]{a}", "[\\p\\{L\\} ]@{a}"),
    ];
    let mut wrong = Vec::new();
    for tag in TAGS {
        for ([open, close], has_edit) in QUOTES {
            for (text, meant) in texts {
                let (value, right) = (format!("{open}{text}{close}"), format!("\"{meant}\""));
                let attribute = format!("{}={right}", name_in(tag.1));
                wrong.extend(differs(tag, &value, &right, |start| {
                    let error = refused(start, &value, &attribute);
                    if has_edit {
                        error.not_safe(&right)
                    } else {
                        error
                    }
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * texts.len());
}

/// Braces with anything but one name in them are text in double quotes, and so are those behind a `\`. So
/// these are as certain as any other text in single ones.
#[test]
fn any_other_braces_in_single_quotes_stay_text_with_a_safe_edit() {
    let mut wrong = Vec::new();
    let texts = [
        "{}",
        "{ }",
        "{",
        "}",
        "{a, b}",
        "{0}",
        "{a b}",
        "{ a: 1 }",
        "[0-9]{4}",
        "\\{count\\}",
        "\\{count}",
        "Hello \\{name\\}",
        "\\p\\{L\\}",
    ];
    for tag in TAGS {
        for text in texts {
            let (value, right) = (format!("'{text}'"), format!("\"{text}\""));
            let attribute = format!("{}={right}", name_in(tag.1));
            wrong.extend(differs(tag, &value, &right, |start| {
                refused(start, &value, &attribute).safe(&right)
            }));
        }
    }
    assert_none(&wrong, TAGS.len() * texts.len());
}
