//! A type's name, part by part (Language specification → Types → Writing types: `TypeName = {
//! identifier "." } type_identifier | "string" | "number" | "boolean"`, and rule 6: a dotted
//! name is "read through the name its import brought in"). [`NameType::segments`] gives each
//! written part as its own token, in order: never the trivia or the `.` between the parts, never
//! a type argument's tokens, which belong to the argument's own type, and never a nullable
//! type's `?`, which stands outside the name.

use std::ops::Range;

use laros_syntax::ast::{NameType, NullableType};

use crate::{all, at, clean_file, text};

/// Each written name type of `src`, in preorder, as its parts' texts and ranges.
fn parts(src: &str) -> Vec<Vec<(String, Range<usize>)>> {
    all::<NameType>(&clean_file(src))
        .iter()
        .map(|ty| {
            ty.segments()
                .map(|token| {
                    let range = token.text_range();
                    (
                        token.text().to_owned(),
                        range.start().into()..range.end().into(),
                    )
                })
                .collect()
        })
        .collect()
}

/// The part `needle`, the `nth` time it's written in `src`.
fn part(src: &str, needle: &str, nth: usize) -> (String, Range<usize>) {
    (needle.to_owned(), at(src, needle, nth))
}

/// A primitive type, a type of the file and `void` are each one part, the word as written.
#[test]
fn a_plain_type_and_void_are_one_part_each() {
    let src = "function void f(number n, Todo t) {}\nrecord Todo { string id }\n";
    assert_eq!(
        parts(src),
        [
            vec![part(src, "void", 0)],
            vec![part(src, "number", 0)],
            vec![part(src, "Todo", 0)],
            vec![part(src, "string", 0)],
        ]
    );
}

/// A dotted type is its parts in written order, with no `.` among them.
#[test]
fn a_dotted_type_is_each_name_between_its_dots() {
    let src = "function void f(Stripe.Checkout.Session s) {}\n";
    assert_eq!(
        parts(src),
        [
            vec![part(src, "void", 0)],
            vec![
                part(src, "Stripe", 0),
                part(src, "Checkout", 0),
                part(src, "Session", 0),
            ],
        ]
    );
}

/// `List<Todo>` is one part, `List`: `Todo` is the argument's own type, with its own part,
/// and neither `<` nor `>` is a part of either.
#[test]
fn a_generic_types_arguments_are_never_its_parts() {
    let src = "function void f(List<Todo> todos, Map<string, List<Todo>> byId) {}\n";
    assert_eq!(
        parts(src),
        [
            vec![part(src, "void", 0)],
            vec![part(src, "List", 0)],
            vec![part(src, "Todo", 0)],
            vec![part(src, "Map", 0)],
            vec![part(src, "string", 0)],
            vec![part(src, "List", 1)],
            vec![part(src, "Todo", 1)],
        ]
    );
}

/// `Todo?` is a nullable type around the name `Todo`: its `?` is the nullable type's, never a
/// part of the name, also after a dotted name.
#[test]
fn a_nullable_types_question_mark_is_never_a_part() {
    let src = "function void f(Todo? t, Stripe.Checkout.Session? s) {}\n";
    assert_eq!(
        parts(src),
        [
            vec![part(src, "void", 0)],
            vec![part(src, "Todo", 0)],
            vec![
                part(src, "Stripe", 0),
                part(src, "Checkout", 0),
                part(src, "Session", 0),
            ],
        ]
    );
    let parse = clean_file(src);
    let nullable = all::<NullableType>(&parse);
    assert_eq!(
        nullable.iter().map(text).collect::<Vec<_>>(),
        ["Todo?", "Stripe.Checkout.Session?"]
    );
}

/// A comment or spaces between the parts, and a line break before a `.` (a line that starts
/// with `.` continues the line above), are trivia: each part is its own name's range, and none
/// of the trivia is a part.
#[test]
fn trivia_between_a_dotted_types_parts_is_never_a_part() {
    let src = concat!(
        "function void f(\n",
        "  Stripe <!-- the package --> . Checkout\n",
        "    .Session s,\n",
        "  dom\n",
        "    .HTMLCanvasElement c,\n",
        ") {}\n",
    );
    assert_eq!(
        parts(src),
        [
            vec![part(src, "void", 0)],
            vec![
                part(src, "Stripe", 0),
                part(src, "Checkout", 0),
                part(src, "Session", 0),
            ],
            vec![part(src, "dom", 0), part(src, "HTMLCanvasElement", 0)],
        ]
    );
    // The parts, placed by hand: `Stripe` at 19..25, `Checkout` at 49..57, `Session` at 63..70.
    assert_eq!(
        parts(src)[1]
            .iter()
            .map(|(_, range)| range.clone())
            .collect::<Vec<_>>(),
        [19..25, 49..57, 63..70]
    );
}
