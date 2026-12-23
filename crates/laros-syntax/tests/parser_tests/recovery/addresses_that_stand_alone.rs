//! An address without its quotes, "where no text can stand, like alone on a line of a component's
//! body": there "the error is that place's own, and the only one" (Language specification → Lexical
//! structure → Comments, rule 4).

use laros_diagnostics::Code;

use crate::around::{around, assert_none};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// "Words typed there […] are reported as text in the wrong place, once for the whole line"
/// (Markup → Text, rule 2).
fn text_in_the_wrong_place(input: &str, line: &str) -> Diag {
    diag(
        Code::S024,
        at(input, line, 0),
        line,
        &format!("`{line}` is text in the wrong place: a body's top level is code"),
        &format!("Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."),
    )
}

/// "Nothing else stands at a file's top level: no markup, and no other expression" (Modules →
/// Imports, rule 1).
fn no_item(input: &str, line: &str) -> Diag {
    diag(
        Code::S072,
        at(input, line, 0),
        line,
        &format!(
            "a file's top level holds declarations and setup statements, so `{line}` can't stand here"
        ),
        "Move it into the component or function that uses it.",
    )
}

/// Bodies, and blocks in them that produce markup, with `§` for a line of code.
const BODIES: [&str; 6] = [
    "component C() {\n  §\n  <p>x</p>\n}\n",
    "component C() {\n  <p>x</p>\n  §\n}\nrecord Below { string s }\n",
    "page P() {\n  §\n  <p>x</p>\n}\n",
    "layout L(Markup children) {\n  §\n  <main>@{children}</main>\n}\n",
    "component C(boolean a) {\n  if (a) {\n    §\n    <p>x</p>\n  }\n}\n",
    "component C(List<string> xs) {\n  for (string x of xs; key x) {\n    §\n    <p>x</p>\n  }\n}\n",
];

/// Files with `§` for a line at their top level.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "record R { string s }\n§\nnumber n = 1\n",
    "import { a } from \"./b\"\n§\nnumber n = 1\n",
    "number n = 1\n§\n",
];

/// Asserts that each of `lines` for the `§` of each of `texts` is the one error `expected`, and that
/// the rest is read as it is without the line.
#[track_caller]
fn assert_one_error(texts: &[&str], lines: &[&str], expected: impl Fn(&str, &str) -> Diag) {
    let mut wrong = Vec::new();
    for text in texts {
        let meant = check(Entry::File, &text.replace('§', ""));
        assert_eq!(meant.diags, [], "{text:?}");
        for line in lines {
            let input = text.replace('§', line);
            let checked = check(Entry::File, &input);
            let same =
                around(&checked.root(), &at(&input, line, 0)) == around(&meant.root(), &(0..0));
            if checked.diags != [expected(&input, line)] || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, texts.len() * lines.len());
}

#[test]
fn an_address_alone_on_a_line_of_a_body_is_text_in_the_wrong_place() {
    assert_one_error(
        &BODIES,
        &[
            "https://example.com/a",
            "http://localhost:3000",
            "https://example.com/a_(b)",
            // The error is over the whole line, so what ends an address changes nothing.
            "https://example.com/a.",
            "https://example.com/a, b",
            "https://example.com/a and more",
        ],
        text_in_the_wrong_place,
    );
}

#[test]
fn an_address_alone_at_a_files_top_level_cant_stand_there() {
    assert_one_error(
        &FILES,
        &[
            "https://example.com/a",
            "http://localhost:3000",
            "https://example.com/a_(b)",
        ],
        no_item,
    );
}

#[test]
fn the_tree_of_a_file_with_an_address_alone_at_its_top_and_in_a_body() {
    let input = concat!(
        "http://localhost:3000\n",
        "component C() {\n",
        "  https://example.com/a_(b)\n",
        "  <p>x</p>\n",
        "}\n",
    );
    assert_parse(
        "addresses_that_stand_alone",
        Entry::File,
        input,
        &[
            no_item(input, "http://localhost:3000"),
            text_in_the_wrong_place(input, "https://example.com/a_(b)"),
        ],
    );
}
