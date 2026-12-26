//! Whose `}` it is where a body's `{` is missing: the block of a statement, the arms of a `match` or a
//! declaration's body. "Indentation … shows what a person meant" (Compiler → 10. The front end → The parser
//! → Recovery, item 4), so a `}` that starts a line is the body's if it's indented further than the line of
//! the braces around, and one behind the body is, if it ends another line than the one where those open.
//! Either way the `{` is the one error, and the lines below stay where they are.

use laros_diagnostics::{NoteId, messages::S020};

use crate::markup;
use crate::reads_as::assert_reads_as;
use crate::statements::{no_braces, no_braces_around};
use crate::{Diag, Entry, check, diag};

/// Asserts that `text`, with nothing where `¤` and `‡` stand for a `{` and a `}` that are missing, has the one
/// error `missing`, also of those that aren't shown, and the tree that it has with both.
#[track_caller]
fn assert_reads_as_with_its_braces(text: &str, missing: impl Fn(&str) -> Diag) {
    let written = text.replace(['¤', '‡'], "");
    let meant = text.replace('¤', " {").replace('‡', " }");
    let missing = [missing(&written)];
    assert_eq!(check(Entry::File, &written).found, missing, "{written:?}");
    assert_reads_as(Entry::File, &written, &meant, &[], &missing);
}

/// The error where `¤` stands in `text`, for arms and for a declaration's body.
fn no_brace(text: &str) -> impl Fn(&str) -> Diag {
    let place = text.find('¤').expect("a place for the brace");
    move |written| {
        let message = S020::Bracket {
            missing: "{",
            place: NoteId::Here,
        };
        diag(message, place..place, "").with_its_edit(Entry::File, written)
    }
}

/// `lines` in a function, with a line of its own and another function below them.
fn in_a_function(lines: &str) -> String {
    format!(
        "function number f(boolean a, List<string> xs) {{\n{lines}\n  return 1\n}}\nfunction void last() \
         {{ g() }}\n"
    )
}

/// `lines` in an `impl`, with another function in it and one below it.
fn in_an_impl(lines: &str) -> String {
    format!(
        "impl R {{\n{lines}\n  function string two() {{ return self.b }}\n}}\nfunction void last() {{ g() \
         }}\n"
    )
}

#[test]
fn a_statements_block_keeps_the_closing_brace_it_was_written_with() {
    for (header, word) in [
        ("if (a)", "if"),
        ("if (a) { g() } else", "else"),
        ("for (string x of xs)", "for"),
        ("while (a)", "while"),
    ] {
        for body in [" g() }", "\n    g()\n  }", "\n    g()\n    g() }"] {
            let text = in_a_function(&format!("  {header}¤{body}"));
            assert_reads_as_with_its_braces(&text, |written| no_braces(written, header, word));
        }
    }
    // A timer's block starts on the line of its word, which is a name anywhere else.
    let text = in_a_function("  after(5s)¤ g() }");
    assert_reads_as_with_its_braces(&text, |written| no_braces(written, "after(5s)", "after"));
}

#[test]
fn a_block_between_tags_keeps_the_closing_brace_it_was_written_with() {
    for body in [" <p>one</p> }", "\n      <p>one</p>\n    }"] {
        let text = format!(
            "component A(boolean a) {{\n  <div>\n    @if (a)¤{body}\n    <p>two</p>\n  </div>\n}}\n"
        );
        assert_reads_as_with_its_braces(&text, |written| {
            markup::no_braces(written, "@if (a)", "@if")
        });
    }
    let text = "component A(boolean a) {\n  if (a)¤ <p>one</p> }\n  <p>two</p>\n}\n";
    assert_reads_as_with_its_braces(text, |written| no_braces(written, "if (a)", "if"));
}

#[test]
fn the_arms_of_a_match_keep_the_closing_brace_they_were_written_with() {
    for arms in [
        " true => 1; false => 2 }",
        "\n    true => 1\n    false => 2\n  }",
        "\n    true => 1\n    false => 2 }",
    ] {
        let text = in_a_function(&format!("  number n = match (a)¤{arms}"));
        assert_reads_as_with_its_braces(&text, no_brace(&text));
    }
}

#[test]
fn a_declarations_body_keeps_the_closing_brace_it_was_written_with() {
    for body in [
        " return self.a }",
        "\n    return self.a\n  }",
        "\n    string s = self.a\n    return s }",
    ] {
        let text = in_an_impl(&format!("  function string one()¤{body}"));
        assert_reads_as_with_its_braces(&text, no_brace(&text));
    }
}

/// The other half of the rule: a `}` no deeper than the line of the braces around, or on that line, is theirs.
#[test]
fn the_closing_brace_of_the_braces_around_stays_theirs() {
    let text = in_a_function("  if (a) { while (b)¤ g()‡ }");
    assert_reads_as_with_its_braces(&text, |written| {
        no_braces_around(written, "while (b)", "while", "g()")
    });
    let text =
        "function void f(boolean b) {\n  while (b)¤\n    g()‡\n}\nfunction void last() { g() }\n";
    assert_reads_as_with_its_braces(text, |written| no_braces(written, "while (b)", "while"));

    let text = in_a_function("  if (a) { return match (b)¤ true => 1; false => 2‡ }");
    assert_reads_as_with_its_braces(&text, no_brace(&text));
    let text = "function number f(boolean b) {\n  return match (b)¤\n    true => 1\n    false => 2‡\n}\n\
                function void last() { g() }\n";
    assert_reads_as_with_its_braces(text, no_brace(text));

    for text in [
        "impl R { function string one()¤ return self.a‡ }\nfunction void last() { g() }\n",
        "impl R {\n  function string one()¤\n    return self.a‡\n}\nfunction void last() { g() }\n",
    ] {
        assert_reads_as_with_its_braces(text, no_brace(text));
    }
}

/// Correct Laros that looks most like the texts above, on few lines and on many.
#[test]
fn braces_that_close_on_the_line_of_others_are_no_error() {
    for (short, long) in [
        (
            "function void f(boolean a) { if (a) { while (a) { g() } } }\nfunction void last() { g() }\n",
            "function void f(boolean a) {\n  if (a) {\n    while (a) {\n      g()\n    }\n  }\n}\n\
             function void last() {\n  g()\n}\n",
        ),
        (
            "function void f(boolean a) {\n  g()\n  if (a) { g() } }\nfunction void last() {\n  g() }\n",
            "function void f(boolean a) {\n  g()\n  if (a) {\n    g()\n  }\n}\nfunction void last() {\n  \
             g()\n}\n",
        ),
        (
            "function void f(boolean a) {\n  g(match (a) { true => 1; false => 2 })\n  g() }\n",
            "function void f(boolean a) {\n  g(match (a) {\n    true => 1\n    false => 2\n  })\n  g()\n}\n",
        ),
        (
            "impl R { function string one() { return self.a } }\nfunction void last() { g() }\n",
            "impl R {\n  function string one() {\n    return self.a\n  }\n}\nfunction void last() {\n  g()\n}\n",
        ),
    ] {
        assert_reads_as(Entry::File, short, long, &[], &[]);
    }
}

/// With its `}` left out as well, or written twice, a body still loses no text.
#[test]
fn a_closing_brace_left_out_or_doubled_behind_such_a_body_is_an_error_and_loses_no_text() {
    for text in [
        in_a_function("  if (a) g() ¤"),
        in_a_function("  number n = match (a) true => 1; false => 2 ¤"),
        in_an_impl("  function string one() return self.a ¤"),
    ] {
        for braces in ["", "}}", "} }", "}\n  }"] {
            let input = text.replace('¤', braces);
            assert_ne!(check(Entry::File, &input).diags, [], "{input:?}");
        }
    }
}
