//! `Hello, @{name}!` at the top level of a body is text in the wrong place, "once for the whole line",
//! and the advice is to "put it inside a tag, or write it as a string" (Language specification →
//! Markup → Text, rule 2). In a string a value stands in `${ }`, so there it's `"Hello, ${name}!"`,
//! which shows what the tag does. A text that no string holds as it's written has the tag alone.

use laros_diagnostics::Code;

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

/// The error over `text`, with `advice` for its fix.
fn in_the_wrong_place(start: usize, text: &str, advice: &str) -> Diag {
    diag(
        Code::S024,
        start..start + text.len(),
        text,
        &format!("`{text}` is text in the wrong place: a body's top level is code"),
        advice,
    )
}

#[test]
fn text_with_a_value_is_told_the_tag_and_the_string_that_show_it() {
    let texts = [
        ("Hello, @{name}!", "Hello, ${name}!"),
        ("Hello there, @{user.name}", "Hello there, ${user.name}"),
        ("Welcome back @{ name }", "Welcome back ${ name }"),
        (
            "You have @{count} items, @{name}.",
            "You have ${count} items, ${name}.",
        ),
        // A keyword among the words of a text is one of them.
        ("Total for @{n}", "Total for ${n}"),
        ("No match for @{q}", "No match for ${q}"),
        (
            "Total for @{f(a, b)} and @{l[0]}",
            "Total for ${f(a, b)} and ${l[0]}",
        ),
        (
            "Hello there, @{if (a) b else c}!",
            "Hello there, ${if (a) b else c}!",
        ),
        ("It's @{name}'s turn", "It's ${name}'s turn"),
        // "A `$` counts only when no `{` follows it", and the one before a hole has a `$` after it.
        ("It costs $@{price} now", "It costs $${price} now"),
        ("It costs $5 now", "It costs $5 now"),
        // "Any other `@` … is text" (Modes → Back to code with @, rule 3).
        ("Write to bob@match.com now", "Write to bob@match.com now"),
        ("Write to us @@home", "Write to us @@home"),
        ("Hello there, @@{name}", "Hello there, @${name}"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (text, string) in texts {
            let (tag, string) = (format!("<p>{text}</p>"), format!("\"{string}\""));
            let advice =
                format!("Put it inside a tag, like {tag}, or write it as a string: {string}.");
            for right in [tag, string] {
                wrong.extend(differs(place, text, &right, |start| {
                    in_the_wrong_place(start, text, &advice)
                }));
            }
        }
    }
    assert_none(&wrong, 2 * PLACES.len() * texts.len());
}

/// A tag, a `"`, a `\` and a `${` are something else in a string, and `&amp;`, which shows `&` in a tag, shows
/// as it's written.
#[test]
fn text_that_no_string_holds_as_it_is_is_told_the_tag_alone() {
    let texts = [
        "Hello <b>there</b>",
        "Hello there <br> @{name}",
        "Hello there, @{<b>x</b>}!",
        "They say \"hi\" to @{name}",
        "Hello there, @{f(\"x\")}!",
        "The files are in C:\\temp",
        "It costs $\\{price\\} now",
        "Hello there, $\\{name\\} and @{other}",
        "Fish &amp; chips",
        "Less than 5&nbsp;kg, @{name}",
        "It&#39;s @{name} again",
        "Hello there, \\@\\{name\\}",
        "Hello there, \\@{name}",
        "The files are in C:\\\\@{dir}",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for text in texts {
            let tag = format!("<p>{text}</p>");
            wrong.extend(differs(place, text, &tag, |start| {
                in_the_wrong_place(start, text, &format!("Put it inside a tag, like {tag}."))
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
                in_the_wrong_place(start, text, "Put it inside a tag, like <p>…</p>.")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * texts.len());
}

/// Each code that the advice of an S024 shows: a tag, and a string where it has one.
fn shown_in(fix: &str) -> Vec<&str> {
    let codes = fix
        .strip_prefix("Put it inside a tag, like ")
        .and_then(|codes| codes.strip_suffix('.'))
        .expect("the advice for text in the wrong place");
    codes.split(", or write it as a string: ").collect()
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
/// (`markup/tags_in_a_row.rs`). An advice may write the text, or the whole line with the element in
/// it. Whichever it is, put in place it has no error and shows the same.
#[test]
fn text_after_an_element_on_its_line_is_told_what_can_stand_there() {
    let element = "<b>x</b>";
    for text in ["hello", "hello there", "hello, my friend"] {
        let line = format!("{element} {text}");
        let input = |line: &str| format!("component C() {{\n  {line}\n  <p>hi</p>\n}}\n");
        let found = check(Entry::File, &input(&line)).diags;
        let [error] = &found[..] else {
            panic!("{line:?}: {found:?}");
        };
        assert_eq!((error.code, &*error.text), (Code::S024, text), "{line:?}");
        for code in shown_in(&error.fix) {
            let put = if code.contains(element) {
                code.to_owned()
            } else {
                format!("{element} {code}")
            };
            assert_eq!(check(Entry::File, &input(&put)).diags, [], "{put:?}");
            assert_eq!(text_of(&put), text_of(&line), "{put:?}");
        }
    }
}
