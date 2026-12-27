//! A record literal's `{` on the line below its type. "A type's name isn't complete before the `{` of
//! its record": "where a `{` on the next line holds a field's `name:` first, or nothing, it goes on with
//! the type above it", and "any other `{` on a line of its own after a complete statement starts a map
//! literal" (Language specification → Lexical structure → Statements and line breaks). In brackets, and
//! before the `else` of an `if` used as a value, nothing is complete either.

use laros_diagnostics::messages::S021;
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_goes_on;
use crate::{Entry, assert_errors, assert_parse, at, diag};

#[test]
fn fields_below_their_type_are_the_types_in_every_place_of_a_value() {
    for (first, second) in [
        ("Todo t = Todo", "{ id: a }"),
        ("Todo t = Todo", "{\n  id: a,\n  title: b\n}"),
        ("Blank b = Blank", "{ }"),
        ("t = Todo", "{ id: a }"),
        ("t = pkg.User", "{ name: a }"),
        ("return Todo", "{ id: a }"),
        ("(Todo) => Todo copy = (Todo old) => Todo", "{ id: old.id }"),
        ("Outer o = Outer { inner: Todo", "{ id: a } }"),
        ("List<Todo> all = [a, Todo", "{ id: b }]"),
        ("Todo t = if (a) Todo { id: b } else Todo", "{ id: c }"),
        ("Todo t = if (a) b else Blank", "{ }"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
    for (first, second) in [
        ("Todo first = Todo", "{ id: a }"),
        (
            "record Outer {\n  Todo inner = Todo",
            "{ id: a }\n  number other = 1\n}",
        ),
        ("function void f(Todo t = Todo", "{ id: a }) { g(t) }"),
    ] {
        assert_goes_on(Entry::File, first, second);
    }
}

#[test]
fn the_whole_tree_of_records_below_their_types() {
    let input = concat!(
        "Todo t = Todo\n{\n  id: a,\n  title: b\n}\n",
        "t = pkg.User\n{\n}\n",
    );
    assert_parse("records_below_their_types", Entry::Body, input, &[]);
}

/// Nothing goes on where a variable stands above the `{`, or a header that waits for its body.
#[test]
fn braces_below_anything_but_a_types_name_are_a_map_or_a_body() {
    for (map, braces) in [
        ("x = todo\n{ a: 1 }\n", SyntaxKind::BRACES_EXPR),
        ("x = Todo\n{ \"a\": 1 }\n", SyntaxKind::MAP_EXPR),
    ] {
        let checked = assert_errors(Entry::Body, map, &[]);
        assert_eq!(checked.count(braces), 1, "{map:?}");
        assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 0, "{map:?}");
        assert_eq!(checked.root().children().count(), 2, "{map:?}");
    }
    for body in ["{ g() }", "{ }"] {
        assert_goes_on(Entry::Body, "if (x is Todo)", body);
        assert_goes_on(Entry::File, "function Todo f()", body);
    }
}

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

/// Empty braces are the record of the type above them. With a text as its first key, a `{` "starts a new
/// statement, a map literal" (Compiler → 10. The front end → The parser → Where a statement ends).
#[test]
fn braces_below_an_if_value_that_ends_in_a_type_are_its_record_or_a_map_of_their_own() {
    let input = "x = if (a) b else P\n{ }\ny = if (a) b else P\n{ \"a\": 1 }\n";
    let checked = assert_parse("braces_below_a_whole_if_value", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 3);
}

/// The body is what a `{` after a header is, so a type before it takes no fields where the header's
/// `)` is what's missing.
#[test]
fn a_body_below_a_header_with_no_closing_paren_stays_the_body() {
    for input in [
        "if (a == P\n  { g() }\nh()\n",
        "if (a == P\n  { } else { g() }\nh()\n",
        "if (P\n  { g() } else { g() }\nh()\n",
    ] {
        let expected = [diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )];
        let checked = assert_errors(Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::IF_STMT), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 0, "{input}");
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
