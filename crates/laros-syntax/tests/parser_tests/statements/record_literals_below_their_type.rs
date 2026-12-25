//! A record literal's `{` on the line below its type. "A break ends a statement only where the
//! statement could be complete", and "inside `( )`, `[ ]` and the braces of a map literal, a line
//! break never ends a statement" (Language specification → Lexical structure → Statements and line
//! breaks). An `if` used as a value isn't complete before its `else`, so a `{` below the type its
//! branch starts with opens that type's fields. After a complete statement, it starts a map.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_goes_on;
use crate::{Entry, assert_parse, at, diag};

#[test]
fn fields_below_their_type_before_an_else_are_the_types() {
    for (first, second) in [
        ("x = if (a) P", "{ } else b"),
        ("x = if (a) P", "{ a: 1 } else b"),
        ("x = if (a) P", "{\n  a: 1\n}\nelse b"),
        ("x = if (a) b else if (c) P", "{ } else d"),
        ("x = if (a) c == P", "{ } else b"),
        ("x = if (a) P { a: 1 } else if (c) P", "{ a: 2 } else d"),
        ("return if (a) P", "{ a: 1 } else c"),
        ("P p = if (a) P", "{ a: 1 } else c"),
        ("match (a) {\n  A => if (b) P", "{ } else c\n  B => 1\n}"),
        ("x = () => if (a) P", "{ a: 1 } else c"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

#[test]
fn fields_below_their_type_in_a_header_are_the_types() {
    for (first, second) in [
        ("if (if (a) P", "{ } else b) { }"),
        ("if (if (a) P", "{ } else { \"a\": 1 }) { }"),
        ("for (T a of P", "{ }; key a) { g(a) }"),
        ("for (T a of P", "{ b: 1 }; key a) { g(a) }"),
        ("while ([P", "{ a: 1 }]) { g() }"),
        ("match (P", "{ a: 1 }) { _ => b }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

#[test]
fn the_trees_of_fields_below_their_type() {
    assert_parse(
        "fields_below_their_type",
        Entry::Body,
        concat!(
            "x = if (a) P\n  { } else b\n",
            "x = if (a) P\n{\n  a: 1\n}\nelse b\n",
            "for (T t of P\n  { }; key t) { g(t) }\n",
            "match (a) {\n  A => if (b) P\n    { } else c\n  B => 1\n}\n",
        ),
        &[],
    );
    assert_parse(
        "fields_below_their_type_in_a_loop_of_markup",
        Entry::File,
        "page Q() {\n  <ul>@for (T t of P\n    { }; key t) { <li>b</li> }</ul>\n}\n",
        &[],
    );
}

/// "After a complete statement, a line that starts with `{` starts a new statement, a map literal"
/// (Compiler → 10. The front end → The parser → Where a statement ends).
#[test]
fn braces_below_a_complete_if_value_are_a_map_of_their_own() {
    let input = "x = if (a) b else P\n{ }\ny = if (a) b else P\n{ \"a\": 1 }\n";
    let checked = assert_parse("braces_below_a_whole_if_value", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 4);
}

/// The body is what a `{` after a header is, so a type before it takes no fields where the header's
/// `)` is what's missing.
#[test]
fn a_body_below_a_header_with_no_closing_paren_stays_the_body() {
    for (name, input) in [
        (
            "a_body_below_an_unclosed_condition",
            "if (a == P\n  { g() }\nh()\n",
        ),
        (
            "an_empty_body_and_an_else_below_an_unclosed_condition",
            "if (a == P\n  { } else { g() }\nh()\n",
        ),
        (
            "a_body_and_an_else_below_an_unclosed_condition",
            "if (P\n  { g() } else { g() }\nh()\n",
        ),
    ] {
        let end = at(input, "\n", 0).start;
        let expected = [diag(
            S020 {
                expected: NoteId::Quoted.with([")"]),
                found: NoteId::ALineBreak,
                fix: NoteId::AddHere.with([NoteId::Quoted.with([")"])]),
            },
            end..end,
            "",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::IF_STMT), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 0, "{input}");
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
