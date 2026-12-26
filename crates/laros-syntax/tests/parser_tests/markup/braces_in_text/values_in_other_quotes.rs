//! A value in single quotes, curly quotes or backticks with a name in braces, like `class='{name}'` or
//! `title='Hello {name}'`. The error is the quotes', since a value "in single quotes or backticks" is "one
//! error, over the whole value" (Language specification → Markup → Attributes). But double quotes alone would be
//! the next mistake, since a name in braces is an error there too (Markup → Text, rule 1). So the message says
//! where the value goes, and then how to keep the braces, which may have been meant. No quick fix is safe.

use laros_diagnostics::Message;
use laros_diagnostics::messages::S120;

use super::attribute_values::{TAGS, VALUES};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// The quotes that a value can't have, and what the message calls them.
const QUOTES: [([&str; 2], &str); 4] = [
    (["'", "'"], "single quotes"),
    (["“", "”"], "curly quotes"),
    (["‘", "’"], "curly quotes"),
    (["`", "`"], "backticks"),
];

/// The error over `value`, which starts at byte `start`.
fn refused(start: usize, value: &str, message: impl Into<Message>) -> Diag {
    diag(message, start..start + value.len(), value)
}

#[test]
fn a_name_in_braces_in_other_quotes_is_one_error_that_shows_how_its_value_is_written() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for ([open, close], words) in QUOTES {
            for (_, braces, right) in VALUES {
                let value = format!("{open}{braces}{close}");
                let name = braces.trim_matches(['{', '}', ' ']);
                wrong.extend(differs(tag, &value, right, |start| {
                    refused(start, &value, S120::NameInSingleQuotes { words, name }).not_safe(right)
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * VALUES.len());
}

/// "Or with a `${ }` in it": the `$` may be a dollar sign, or part of a template string's braces.
#[test]
fn a_dollar_sign_before_the_braces_in_other_quotes_leaves_no_quick_fix() {
    let mut wrong = Vec::new();
    let values = [
        ("${count}", "\"@{count}\""),
        ("a ${count}", "\"a @{count}\""),
        ("${count} {b}", "\"@{count} @{b}\""),
        ("${f(count)}", "\"@{f(count)}\""),
    ];
    for tag in TAGS {
        for ([open, close], _) in QUOTES {
            for (text, right) in values {
                let value = format!("{open}{text}{close}");
                wrong.extend(differs(tag, &value, right, |start| {
                    refused(start, &value, S120::ValueInAText {})
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * values.len());
}

/// JSX's `{"…"}` is a string, and its text has the braces in it. Laros writes that as an insertion, and the
/// string's own braces are right in there: only an `@{` inserts something.
#[test]
fn a_string_in_braces_of_its_own_keeps_the_braces_in_its_text() {
    let (value, right) = ("{\"{count}\"}", "@{\"{count}\"}");
    let mut wrong = Vec::new();
    for tag in TAGS {
        wrong.extend(differs(tag, value, right, |start| {
            refused(start, value, S120::Braces {}).safe(right)
        }));
    }
    assert_none(&wrong, TAGS.len());
}

/// `class:done`, `key` and the like take only code, so there's no text to keep, and the message is another one.
#[test]
fn a_name_in_braces_in_the_other_quotes_of_an_attribute_that_takes_only_code_goes_without_them() {
    let mut wrong = Vec::new();
    let tags = [
        ("<b class:done=§>x</b>", "class:done"),
        ("<li key=§>x</li>", "key"),
        ("<input field=§>", "field"),
        ("<div ref=§>x</div>", "ref"),
        ("<b on:click=§>x</b>", "on:click"),
        ("<Card on:save=§ />", "on:save"),
    ];
    let values = [
        ("{save}", "@{save}"),
        ("{ a.save }", "@{a.save}"),
        ("{{ save }}", "@{save}"),
    ];
    for (tag, name) in tags {
        for ([open, close], words) in QUOTES {
            for (braces, right) in values {
                let value = format!("{open}{braces}{close}");
                wrong.extend(differs((Entry::Content, tag), &value, right, |start| {
                    refused(start, &value, S120::CodeInQuotes { name, words }).not_safe(right)
                }));
            }
        }
    }
    assert_none(&wrong, tags.len() * QUOTES.len() * values.len());
}

/// Each name goes between the double quotes as its value.
#[test]
fn a_name_beside_other_text_in_other_quotes_is_written_as_it_goes_in_double_ones() {
    let texts = [
        ("Use {name} here", "Use @{name} here"),
        ("{first} {last}", "@{first} @{last}"),
        ("{first}{last}", "@{first}@{last}"),
        ("/users/{id}", "/users/@{id}"),
        ("{ user.id }/edit", "@{user.id}/edit"),
        ("{0} {{a}}", "{0} @{a}"),
        ("@{b} {a}", "@{b} @{a}"),
    ];
    let mut wrong = Vec::new();
    for tag in TAGS {
        for ([open, close], _) in QUOTES {
            for (text, meant) in texts {
                let (value, right) = (format!("{open}{text}{close}"), format!("\"{meant}\""));
                wrong.extend(differs(tag, &value, &right, |start| {
                    refused(start, &value, S120::ValueInAText {}).not_safe(&right)
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * texts.len());
}

/// With a `"` inside, the value would end there.
#[test]
fn a_name_in_other_quotes_with_a_double_quote_beside_it_has_no_quick_fix() {
    let (value, right) = ("'Say \"{name}\"'", "\"Say &quot;@{name}&quot;\"");
    let mut wrong = Vec::new();
    for tag in TAGS {
        wrong.extend(differs(tag, value, right, |start| {
            refused(start, value, S120::ValueInAText {})
        }));
    }
    assert_none(&wrong, TAGS.len());
}

/// Braces with anything but one name in them are text in double quotes, and so are those behind a `\`. So
/// these are as certain as any other text in single ones.
#[test]
fn any_other_braces_in_other_quotes_stay_text_with_a_safe_quick_fix() {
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
        for ([open, close], words) in QUOTES {
            for text in texts {
                let (value, right) = (format!("{open}{text}{close}"), format!("\"{text}\""));
                wrong.extend(differs(tag, &value, &right, |start| {
                    refused(start, &value, S120::SingleQuotes { words }).safe(&right)
                }));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * QUOTES.len() * texts.len());
}
