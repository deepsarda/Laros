//! JavaScript's `{ id, title }` with a line break or a `;` where its commas go. In a record literal
//! those stand between two fields as a comma does (Language specification → How to read this
//! specification → Grammar notation, `Fields(X)`), so whoever knows that writes the names on lines. A
//! `:` after the first name would make the second one its value, `id: title`, which has no error and
//! says something else. So it's the one mistake of `{ id, title }`: one error at the first name with
//! no `:` after it, which writes all of the braces, `{ id: id, title: title }`.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::names_that_stand_for_their_fields::PLACES;
use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The braces with `¶` for the end of a line and `¦` before the token that stands where the first `:`
/// is missing, and what Laros has for them.
#[rustfmt::skip]
const ON_LINES: [(&str, &str); 12] = [
    ("{¶id¶¦title¶}", "{ id: id, title: title }"),
    ("{¶id¶¦title¶done¶}", "{ id: id, title: title, done: done }"),
    ("{ id¶¦title }", "{ id: id, title: title }"),
    ("{¶id¶¦title,¶done¶}", "{ id: id, title: title, done: done }"),
    ("{¶id¦,¶title¶done¶}", "{ id: id, title: title, done: done }"),
    ("{¶id¶¦title: \"a: b\"¶}", "{ id: id, title: \"a: b\" }"),
    ("{¶id¶¦title: t.name¶done¶}", "{ id: id, title: t.name, done: done }"),
    ("{¶id: 1¶title¶¦}", "{ id: 1, title: title }"),
    ("{¶id: 1¶title¶¦done: true¶}", "{ id: 1, title: title, done: true }"),
    ("{¶id: g(1, 2)¶title¶¦done¶}", "{ id: g(1, 2), title: title, done: done }"),
    ("{¶at: Point { x: 1 }¶title¶¦done¶}", "{ at: Point { x: 1 }, title: title, done: done }"),
    ("{¶id: 1,¶title¶¦done¶}", "{ id: 1, title: title, done: done }"),
];

/// Braces on one line with a `;` between two of their fields, with `¦` before the first one that
/// stands where a `:` goes, and what Laros has for them. After a type's name the `;` may stay, so it
/// does.
const WITH_SEMICOLONS: [(&str, &str); 5] = [
    ("{ id¦; title }", "{ id: id; title: title }"),
    (
        "{ id¦; title; done }",
        "{ id: id; title: title; done: done }",
    ),
    ("{ id¦; title: t.name }", "{ id: id; title: t.name }"),
    (
        "{ id: 1; title¦; done: true }",
        "{ id: 1; title: title; done: true }",
    ),
    ("{ id: 1; title ¦}", "{ id: 1; title: title }"),
];

/// How a line may end: with blank lines after it, and with a comment that has a `:` of its own.
const ENDS: [&str; 4] = ["\n    ", "\r\n    ", "\n\n    ", " <!-- a: b, c -->\n    "];

/// Whether the braces at the `§` of `text` have a type's name before them, so they're a record's.
fn is_of_a_record(text: &str) -> bool {
    text.contains("Todo §")
}

/// The error at `found`, which starts at `start`: the one of the same braces with commas.
fn no_colon(start: usize, found: &str, right: &str) -> Diag {
    diag(
        Code::S020,
        start..start + found.len(),
        found,
        &format!("expected `:`, found `{found}`"),
        &format!("Write `{right}` instead."),
    )
}

/// The braces that `marked` stands for, with the place and the text of the token after its `¦`.
fn unmarked(marked: &str) -> (String, usize, &str) {
    let (before, after) = marked.split_once('¦').expect("the token's place");
    let is_in_name = |c: char| c.is_ascii_alphanumeric();
    let end = after
        .find(|c| !is_in_name(c))
        .filter(|&end| end > 0)
        .unwrap_or(1);
    (format!("{before}{after}"), before.len(), &after[..end])
}

#[test]
fn names_alone_on_lines_are_one_error_that_writes_each_with_its_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (marked, right) in ON_LINES {
            for end in ENDS {
                let marked = marked.replace('¶', end);
                let (written, at, found) = unmarked(&marked);
                wrong.extend(misleads(place, Slip::whole(&written, right), |start| {
                    no_colon(start + at, found, right)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * ON_LINES.len() * ENDS.len());
}

/// "Every comma list inside `( )`, `[ ]` and `< >`, and in the braces of a map literal" has commas and
/// nothing else, so with no type's name before the braces the advice writes those.
#[test]
fn names_alone_with_semicolons_are_one_error_that_writes_each_with_its_value() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (marked, right) in WITH_SEMICOLONS {
            let (written, at, found) = unmarked(marked);
            let right = if is_of_a_record(place.1) {
                right.to_owned()
            } else {
                right.replace(';', ",")
            };
            wrong.extend(misleads(place, Slip::whole(&written, &right), |start| {
                no_colon(start + at, found, &right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * WITH_SEMICOLONS.len());
}

/// A `;` may stand after the last field too, and it goes away with the line's end.
#[test]
fn names_alone_on_lines_with_a_semicolon_after_each_are_the_same_one_error() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (marked, right) in [
            ("{\n    id¦;\n    title;\n  }", "{ id: id; title: title }"),
            ("{ id¦; title; }", "{ id: id; title: title }"),
            (
                "{\n    id: 1;\n    title¦;\n    done;\n  }",
                "{ id: 1; title: title; done: done }",
            ),
        ] {
            let (written, at, found) = unmarked(marked);
            let right = if is_of_a_record(place.1) {
                right.to_owned()
            } else {
                right.replace(';', ",")
            };
            wrong.extend(misleads(place, Slip::whole(&written, &right), |start| {
                no_colon(start + at, found, &right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * 3);
}

/// Where another entry's key is quoted, the braces are a map's, whose bare key would be the variable's
/// value: "`MapEntry = Expression ":" Expression`" (Expressions → Grammar). What's meant is the name
/// itself, so the advice quotes it too.
#[test]
fn a_name_alone_beside_a_quoted_key_is_one_error_that_quotes_it() {
    let mut wrong = Vec::new();
    let in_a_map = PLACES.into_iter().filter(|(_, text)| !is_of_a_record(text));
    let braces = [
        ("{ \"a-b\": 1, id ¦}", "{ \"a-b\": 1, \"id\": id }"),
        (
            "{\n    \"a-b\": 1\n    id\n  ¦}",
            "{ \"a-b\": 1, \"id\": id }",
        ),
        ("{ id¦, \"a-b\": 1 }", "{ \"id\": id, \"a-b\": 1 }"),
        (
            "{ \"a-b\": 1, id¦, title }",
            "{ \"a-b\": 1, \"id\": id, \"title\": title }",
        ),
    ];
    for place in in_a_map.clone() {
        for (marked, right) in braces {
            let (written, at, found) = unmarked(marked);
            wrong.extend(misleads(place, Slip::whole(&written, right), |start| {
                no_colon(start + at, found, right)
            }));
        }
    }
    assert_none(&wrong, in_a_map.count() * braces.len());
}

/// Each name is a field of its own, and none is another one's value.
#[test]
fn the_tree_of_names_alone_on_lines_has_a_field_for_each() {
    let input = concat!(
        "function void f(string id, string title) {\n",
        "  Todo t = Todo {\n",
        "    id\n",
        "    title\n",
        "    done: true\n",
        "  }\n",
        "  save({\n",
        "    id\n",
        "    title\n",
        "  })\n",
        "  save(Todo { id; title })\n",
        "}\n",
        "record R { string s }\n",
    );
    let error =
        |before: &str, found: &str, right: &str| no_colon(at(input, before, 0).end, found, right);
    let checked = assert_parse(
        "names_alone_on_lines",
        Entry::File,
        input,
        &[
            error(
                "Todo {\n    id\n    ",
                "title",
                "{ id: id, title: title, done: true }",
            ),
            error("save({\n    id\n    ", "title", "{ id: id, title: title }"),
            error("save(Todo { id", ";", "{ id: id; title: title }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 7);
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// A line's end inside a field is no end of it: its `:`, its value and the rest of its value may
/// stand on the line below. In a block, names on lines are statements.
#[test]
fn fields_over_lines_and_names_on_lines_in_a_block_have_no_error() {
    let input = concat!(
        "x = Todo {\n",
        "  id:\n",
        "    title\n",
        "  title\n",
        "    : t.name\n",
        "  done: true\n",
        "}\n",
        "x = Todo { id: a; title: b; }\n",
        "x = {\n",
        "  id\n",
        "    : 1,\n",
        "  title\n",
        "    .size: 2,\n",
        "}\n",
        "x = {\n",
        "  id: a,\n",
        "  title:\n",
        "    b,\n",
        "}\n",
        "g(() => {\n",
        "  id\n",
        "  title\n",
        "})\n",
        "if (a) { id; title }\n",
    );
    let checked = assert_parse("fields_over_lines", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 7);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 2);
    assert_eq!(checked.count(SyntaxKind::EXPR_STMT), 5);
}

/// On one line with nothing between them, the second name is the first one's value, and only the `:`
/// is missing.
#[test]
fn two_names_on_one_line_are_a_field_and_its_value() {
    for (input, needle) in [
        ("x = Todo { id title }\ny = 2\n", "title"),
        ("x = Todo {\n  id title\n}\ny = 2\n", "title"),
        ("save({ id title })\ny = 2\n", "title"),
    ] {
        let expected = diag(
            Code::S020,
            at(input, needle, 0),
            needle,
            "expected `:`, found `title`",
            "Add `:` here.",
        );
        assert_eq!(
            crate::check(Entry::Body, input).diags,
            [expected],
            "{input:?}"
        );
    }
}
