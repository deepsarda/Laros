//! `Hello, @{name}!` at the top level of a body is text in the wrong place, "once for the whole line",
//! and the advice is to "put it inside a tag, or write it as a string" (Language specification →
//! Markup → Text, rule 2). "A string uses `@{ }` like markup", so the same text shows the same in both. One
//! that would show something else in a string has the tag alone.

use laros_diagnostics::{Arg, NoteId, messages::S024};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, diag};

/// Bodies that show their markup, with `§` for a line.
const PLACES: [(Entry, &str); 5] = [
    (
        Entry::File,
        "component C() {\n  §\n  <p>hi</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "page P() {\n  <p>hi</p>\n  §\n}\n"),
    (
        Entry::File,
        "layout L(Markup children) {\n  string s = \"b\"\n  §\n  <p>@{children}</p>\n}\n",
    ),
    (
        Entry::File,
        "component C(boolean a) {\n  if (a) {\n    §\n  } else {\n    <p>hi</p>\n  }\n}\n",
    ),
    (
        Entry::File,
        "component C(Status s) {\n  match (s) {\n    A => §\n    _ => <p>hi</p>\n  }\n}\n",
    ),
];

/// The error over `text`, with the advice `fix`.
fn in_the_wrong_place(start: usize, text: &str, fix: Arg) -> Diag {
    diag(S024 { text, fix }, start..start + text.len(), text)
}

#[test]
fn text_with_a_value_is_told_the_tag_and_the_string_that_show_it() {
    let texts = [
        "Hello, @{name}!",
        "Hello there, @{user.name}",
        "Welcome back @{ name }",
        "You have @{count} items, @{name}.",
        // A keyword among the words of a text is one of them.
        "Total for @{n}",
        "No match for @{q}",
        "Total for @{f(a, b)} and @{l[0]}",
        "Hello there, @{if (a) b else c}!",
        "It's @{name}'s turn",
        // "Any other `$` is text" (Lexical structure → Literals → Strings, rule 2).
        "It costs $@{price} now",
        "It costs $5 now",
        // "Any other `@` … is text" (Modes → Back to code with @, rule 3).
        "Write to bob@match.com now",
        "Write to us @@home",
        "Hello there, @@{name}",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for text in texts {
            let (tag, string) = (format!("<p>{text}</p>"), format!("\"{text}\""));
            for right in [tag, string] {
                wrong.extend(differs(place, text, &right, |start| {
                    let fix = NoteId::PutInATagOrAString.with([text, text]);
                    in_the_wrong_place(start, text, fix)
                }));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * texts.len());
}

/// A tag, a `"` and most of what's behind a `\` are something else in a string, and `&amp;`, which shows `&`
/// in a tag, shows as it's written.
#[test]
fn text_with_signs_that_a_string_reads_in_its_own_way_is_told_the_tag_alone() {
    let texts = [
        "Hello <b>there</b>",
        "Hello there <br> @{name}",
        "Hello there, @{<b>x</b>}!",
        "They say \"hi\" to @{name}",
        "Hello there, @{f(\"x\")}!",
        "The files are in C:\\temp",
        "Fish &amp; chips",
        "Less than 5&nbsp;kg, @{name}",
        "It&#39;s @{name} again",
        // These escapes are the same in both. The tag shows the text as well as a string would.
        "It costs $\\{price\\} now",
        "Hello there, $\\{name\\} and @{other}",
        "Hello there, \\@\\{name\\}",
        "Hello there, \\@{name}",
        "The files are in C:\\\\@{dir}",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for text in texts {
            let tag = format!("<p>{text}</p>");
            wrong.extend(differs(place, text, &tag, |start| {
                in_the_wrong_place(start, text, NoteId::PutInATag.with([text, "p"]))
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * texts.len());
}

/// In a tag, bare braces are a mistake of their own (Markup → Text, rule 1). So the advice doesn't show the
/// line in one as it's written, and shows no string, which would have the braces on the page.
#[test]
fn text_with_bare_braces_is_told_a_tag_without_its_words() {
    let texts = [
        ("Hello there, {name}!", "Hello there, @{name}!"),
        ("Hello there, {user.name}", "Hello there, @{user.name}"),
        ("It costs ${price} now", "It costs @{price} now"),
        (
            "Hello there, ${name} and @{other}",
            "Hello there, @{name} and @{other}",
        ),
        ("You have {count + 1} items", "You have @{count + 1} items"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (text, right) in texts {
            wrong.extend(differs(place, text, &format!("<p>{right}</p>"), |start| {
                in_the_wrong_place(start, text, NoteId::PutInATag.with(["…", "p"]))
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * texts.len());
}

/// What `code`, tags and strings with no holes, shows.
fn text_of(code: &str) -> String {
    let after_tags = code.split('<').map(|part| match part.split_once('>') {
        Some((_, text)) => text,
        None => part,
    });
    after_tags.collect::<String>().replace('"', "")
}

/// An element ends no statement on its own line, so what stands behind it there is a second one
/// (`markup/tags_in_a_row.rs`). The advice writes the whole line in a tag, with the element in it: put in
/// place it has no error and shows the same.
#[test]
fn text_after_an_element_on_its_line_is_told_what_can_stand_there() {
    let element = "<b>x</b>";
    for text in ["hello", "hello there", "hello, my friend"] {
        let line = format!("{element} {text}");
        let input = |line: &str| format!("component C() {{\n  {line}\n  <p>hi</p>\n}}\n");
        let found = check(Entry::File, &input(&line)).diags;
        let start = "component C() {\n  <b>x</b> ".len();
        let fix = NoteId::PutInATag.with([&*line, "p"]);
        assert_eq!(found, [in_the_wrong_place(start, text, fix)], "{line:?}");
        let put = format!("<p>{line}</p>");
        assert_eq!(check(Entry::File, &input(&put)).diags, [], "{put:?}");
        assert_eq!(text_of(&put), text_of(&line), "{put:?}");
    }
}
