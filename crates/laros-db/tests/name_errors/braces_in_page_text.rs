//! Bare braces in page text are text that nobody meant (Language specification → Markup → Text, rule 1), so
//! what's in them is no code, and its names aren't looked up. Once the quick fix has written the `@`,
//! they are.

use laros_diagnostics::messages::S191;
use laros_diagnostics::{Message, words};

use crate::{Expected, assert_errors, error, unknown};

/// The error of `name` in braces, whose quick fix writes the `@`.
fn shown_for(name: &str) -> Expected {
    error(S191::Name { name }).rewritten_to_do(&format!("@{{{name}}}"))
}

/// The error of the braces around React's list, or around a tag behind a `&&`.
fn condition() -> Expected {
    let row = "{… && …}";
    let id = words::row(row, words::Place::PageText).expect("a row for it");
    error(Message::of_word(id, row))
}

/// Each file that shows markup, with `§` for some of its text, and `name` and `names` declared in it.
const FILES: [(&str, &str); 4] = [
    (
        "components/card.component.lr",
        "component Card(string name, List<string> names) {\n  <p>§</p>\n}\n",
    ),
    (
        "routes/page.lr",
        "page Home() {\n  string name = \"Ada\"\n  List<string> names = [name]\n  <div>@if (name == \"\") { <p>§</p> }</div>\n}\n",
    ),
    (
        "routes/layout.lr",
        "layout Frame(Markup children) {\n  string name = \"Ada\"\n  List<string> names = [name]\n  <p>§</p>\n  <main>@{children}</main>\n}\n",
    ),
    (
        "lib/show.lr",
        "function Markup show(string name, List<string> names) {\n  return <p>§</p>\n}\n",
    ),
];

#[track_caller]
fn assert_text(text: &str, expected: &[Expected]) {
    for (path, file) in FILES {
        assert_errors(&[(path, &file.replace('§', text))], expected);
    }
}

#[test]
fn a_name_in_bare_braces_has_the_error_of_the_braces_alone() {
    assert_text("Hello «{name}»", &[shown_for("name")]);
    assert_text("Hello «{nobody}»", &[shown_for("nobody")]);
    assert_text("Hello «{nobody.name}»", &[shown_for("nobody.name")]);
    assert_text("«{»nobody + other}", &[error(S191::AnythingElse {})]);
    assert_text("«{nobody && <b>a</b>}»", &[condition()]);
}

/// Two mistakes, one after the other: the name is an error only where it's a value.
#[test]
fn once_the_quick_fix_is_made_the_name_is_looked_up() {
    assert_text("Hello @{name}", &[]);
    assert_text("Hello @{«nobody»}", &[unknown("nobody", None)]);
}

#[test]
fn a_real_brace_and_the_words_between_two_are_no_names() {
    assert_text("\\{name\\} \\{nobody\\} \\{", &[]);
}

/// The tag in the braces is a tag, and what's in it is read as ever. But its `x` is a name of the braces'
/// own code, which nothing reads, so it isn't told. And the error over the whole list stands for that of the
/// braces in it.
#[test]
fn reacts_list_in_bare_braces_has_the_errors_of_its_braces_alone() {
    assert_text("«{names.map((x) =>\n    <i>{x}</i>)}»", &[condition()]);
    assert_text("«{names.map((x) => <i>{x}</i>)}»", &[condition()]);
    assert_text("@for (string x of names; key x) { <i>@{x}</i> }", &[]);
}
