//! `s is Circle(r)`, with a case's fields: "a pattern can't follow `is`" (Language specification →
//! Expressions → is, rule 1). It's one error over the fields, and the rest reads as it does without them.
//! On the line below a type, a name or parentheses start a statement of their own.

use laros_diagnostics::messages::{S021, S170};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `pattern`, which starts at byte `start`.
fn no_pattern(start: usize, pattern: &str) -> Diag {
    diag(S170 {}, start..start + pattern.len(), pattern).not_safe("")
}

/// Tests in parentheses, with `§` behind the type.
const IN_PARENTHESES: [(Entry, &str); 10] = [
    (Entry::Body, "if (s is Circle§) { g() }\nz = 1\n"),
    (
        Entry::Body,
        "if (s is Circle§) {\n  g()\n} else { h() }\nz = 1\n",
    ),
    (Entry::Body, "if (s is Circle§ && b) { g() }\nz = 1\n"),
    (Entry::Body, "if (b || s is Circle§) { g() }\nz = 1\n"),
    (Entry::Body, "while (s is Circle§) { g() }\nz = 1\n"),
    (Entry::Body, "x = !(s is Circle§)\nz = 1\n"),
    (Entry::Body, "x = if (s is Circle§) 1 else 2\nz = 1\n"),
    (Entry::Body, "g(s is Circle§, 1)\nz = 1\n"),
    (
        Entry::File,
        "component C(Shape s) {\n  if (s is Circle§) { <p>a</p> }\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Content,
        "<p>@if (s is Circle§) { <b>x</b> }</p>\n<i>z</i>\n",
    ),
];

/// Tests that stand in none.
const ALONE: [(Entry, &str); 12] = [
    (Entry::Body, "x = s is Circle§\nz = 1\n"),
    (Entry::Body, "boolean x = s is Circle§; z = 1\n"),
    (Entry::Body, "x = s is Circle§ && b\nz = 1\n"),
    (Entry::Body, "x = s is Circle§ == b\nz = 1\n"),
    (Entry::Body, "return s is Circle§\n"),
    (Entry::Body, "x = [s is Circle§, b]\nz = 1\n"),
    (Entry::Body, "x = () => s is Circle§\nz = 1\n"),
    (Entry::Body, "x = \"a @{s is Circle§}\"\nz = 1\n"),
    (
        Entry::Body,
        "match (a) {\n  A => s is Circle§\n  B => c\n}\nz = 1\n",
    ),
    (Entry::Content, "<p>@{s is Circle§}</p>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<p class:a=@{s is Circle§}>x</p>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "test \"a\" {\n  assert s is Circle§\n  g()\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn the_fields_of_a_case_are_one_error_in_every_place_of_a_test() {
    let mut wrong = Vec::new();
    let places = [&IN_PARENTHESES[..], &ALONE].concat();
    let fields = ["(r)", "(r, s)", "(_)", "(1)"];
    for &place in &places {
        for pattern in fields {
            wrong.extend(differs(place, pattern, "", |start| {
                no_pattern(start, pattern)
            }));
        }
    }
    assert_none(&wrong, places.len() * fields.len());
}

/// "A line break ends a statement" after a type (Lexical structure → Statements and line breaks).
#[test]
fn a_name_on_the_line_below_a_type_starts_a_statement() {
    let checked = assert_parse(
        "is_above_a_line_that_starts_with_a_name",
        Entry::Body,
        concat!(
            "x = s is Circle\n",
            "c = 1\n",
            "x = s is Circle\n",
            "c.f()\n",
            "x = s is Circle\n",
            "c()\n",
            "x = s is Circle; c()\n",
        ),
        &[],
    );
    assert_eq!(checked.root().children().count(), 8);
}

/// A name alone on its line is what the block gives, and parentheses there start a value too.
#[test]
fn a_name_alone_or_parentheses_on_the_line_below_a_type_are_a_statement_of_their_own() {
    for input in [
        "x = s is Circle\nc\n",
        "x = s is List<string>\nc\n",
        "x = f(() => {\n  x = s is Circle\n  c\n})\n",
        "if (b) {\n  x = s is Circle\n  c\n}\n",
        "x = s is Circle\n(r)\n",
        "x = s is Circle\n(r).f()\n",
    ] {
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 0, "{input:?}");
    }
}

/// `{ g() }` holds no fields, so it's the block of a header that lacks its `)`.
#[test]
fn a_block_behind_a_type_in_a_header_left_open_is_no_pattern() {
    for (header, block) in [
        ("if (s is Circle", "{ g() }"),
        ("while (s is Circle", "{ g() }"),
        ("if (s is Circle", "{\n  g()\n}"),
        ("if (b && s is List<string>", "{ g() }"),
    ] {
        let input = format!("{header} {block}\nh()\n");
        let checked = check(Entry::Body, &input);
        let end = header.len();
        let open = at(&input, "(", 0);
        let expected = diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            open,
            "(",
        )
        .safe_over(end..end, ")");
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.root().children().count(), 2, "{input:?}");
    }
}
