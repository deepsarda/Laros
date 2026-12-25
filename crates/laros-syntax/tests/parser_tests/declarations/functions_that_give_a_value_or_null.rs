//! A function written as in JavaScript has no result type, and the advice for it has the one that
//! its body shows: `Markup` where every value is markup, `string` where each is a text, and `Markup?`
//! or `string?` where one of them is `null`, since that's the one type which both fit: "in `Markup? footer = if (editing) <SaveBar /> else
//! null`, both do" (Language specification → Expressions → if and match as values, rule 2).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S059, S103, S156},
};

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A body, and the type of what it gives.
const BODIES: [(&str, &str); 23] = [
    ("return <b>x</b>", "Markup"),
    ("return a ? <b>x</b> : <i>y</i>", "Markup"),
    ("return a ? <b>x</b> : null", "Markup?"),
    ("return a ? null : <b>x</b>", "Markup?"),
    ("return a\n    ? <b>x</b>\n    : null", "Markup?"),
    ("return (a ? null : <b>x</b>)", "Markup?"),
    ("if (a) { return <b>x</b> }\n  return <i>y</i>", "Markup"),
    ("if (a) { return null }\n  return <b>x</b>", "Markup?"),
    ("if (a) { return <b>x</b> }\n  return null", "Markup?"),
    ("if (a) { return <b>x</b> } else { return null }", "Markup?"),
    (
        "if (a) { return null }\n  return a ? <b>x</b> : <i>y</i>",
        "Markup?",
    ),
    (
        "if (a) { return <i>y</i> }\n  return a ? <b>x</b> : null",
        "Markup?",
    ),
    ("return a ? \"x\" : \"y\"", "string"),
    ("return a ? \"x\" : null", "string?"),
    ("return a ? null : 1", "number?"),
    ("return a ? \"x\" : b ? \"y\" : null", "string?"),
    ("return a ? null : b ? \"x\" : \"y\"", "string?"),
    // Each arm's `return` is the function's own.
    (
        "match (a) {\n    true => { return 1 }\n    _ => { return 2 }\n  }",
        "number",
    ),
    (
        "match (a) {\n    true => { return <b>x</b> }\n    _ => { return <i>y</i> }\n  }",
        "Markup",
    ),
    (
        "match (a) {\n    true => { return <b>x</b> }\n    _ => { return null }\n  }",
        "Markup?",
    ),
    // It gives a function, and the markup is that one's.
    ("return () => <b>x</b>", "…"),
    // The `null` is no value of the function's, but of another one, or of a name.
    ("g(() => { return null })\n  return <b>x</b>", "Markup"),
    ("string? s = null\n  return <b>x</b>", "Markup"),
];

/// Each `? :` of the bodies, and what the advice for it writes.
const TERNARIES: [(&str, &str); 9] = [
    (
        "a ? <b>x</b> : <i>y</i>",
        "if (a) { <b>x</b> } else { <i>y</i> }",
    ),
    ("a ? <b>x</b> : null", "if (a) { <b>x</b> } else { null }"),
    ("a ? null : <b>x</b>", "if (a) { null } else { <b>x</b> }"),
    (
        "a\n    ? <b>x</b>\n    : null",
        "if (a) { <b>x</b> } else { null }",
    ),
    ("a ? \"x\" : \"y\"", "if (a) \"x\" else \"y\""),
    ("a ? \"x\" : null", "if (a) \"x\" else null"),
    ("a ? null : 1", "if (a) null else 1"),
    (
        "a ? \"x\" : b ? \"y\" : null",
        "if (a) \"x\" else if (b) \"y\" else null",
    ),
    (
        "a ? null : b ? \"x\" : \"y\"",
        "if (a) null else if (b) \"x\" else \"y\"",
    ),
];

/// The error at the `?` of each `? :` in `input`, which stands between two spaces, as a type's
/// doesn't. "A chain, `a ? 1 : b ? 2 : 3`, is one error, whose advice goes on with `else if`"
/// (Language specification → Lexical structure → Operators and punctuation).
fn ternaries(input: &str) -> Vec<Diag> {
    input
        .match_indices(" ? ")
        .filter(|(space, _)| !input[..*space].ends_with(" : b"))
        .map(|(space, _)| {
            let is_it = |(written, _): &&(&str, &str)| {
                let question = written.find('?').expect("a question mark");
                input[..=space].len() >= question
                    && input[space + 1 - question..].starts_with(written)
            };
            let (_, right) = TERNARIES.iter().find(is_it).expect("one of the ternaries");
            diag(S059 { instead: *right }, space + 1..space + 2, "?")
        })
        .collect()
}

/// The error at the name `f` of a function that lacks its result type.
fn no_result(input: &str, ty: &str) -> Diag {
    let start = at(input, "function f", 0).end - 1;
    diag(
        S103 {
            name: "f",
            what: NoteId::ReturnType,
            fix: NoteId::WriteItBeforeTheName.with([format!("function {ty} f()")]),
        },
        start..start + 1,
        "f",
    )
}

/// Files with `§` for a function.
const PLACES: [&str; 3] = [
    "§\nnumber n = 1\n",
    "number n = 1\n§\nfunction void g() { }\n",
    "store S {\n  §\n  mut number n = 1\n}\n",
];

/// Asserts that a function that `write` puts around each body is told its type, with the errors
/// that `expected` gives for the file and the type.
fn assert_told(write: impl Fn(&str) -> String, expected: impl Fn(&str, &str) -> Diag) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (body, ty) in BODIES {
            let input = place.replace('§', &write(body));
            let mut errors = vec![expected(&input, ty)];
            errors.extend(ternaries(&input));
            let found = check(Entry::File, &input).diags;
            if found != errors {
                wrong.push(format!(
                    "{input}\n  expected {errors:?}\n  found    {found:?}"
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * BODIES.len());
}

#[test]
fn a_function_with_no_result_type_is_told_the_type_of_what_it_gives() {
    assert_told(
        |body| format!("function f(boolean a, boolean b) {{\n  {body}\n}}"),
        no_result,
    );
}

#[test]
fn an_arrow_function_with_a_name_is_told_the_type_of_what_it_gives() {
    let header = "const f = (a: boolean, b: boolean) =>";
    assert_told(
        |body| format!("{header} {{\n  {body}\n}}"),
        |input, ty| {
            diag(
                S156 {
                    word: "const",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AFunction),
                        Arg::from(format!("function {ty} f(boolean a, boolean b) {{ … }}")),
                    ]),
                },
                at(input, "const", 0),
                "const",
            )
        },
    );
}

/// What a function in it gives is no value of its own: each is told its own type.
#[test]
fn a_function_isnt_told_the_type_of_what_a_function_in_it_gives() {
    let mut wrong = Vec::new();
    let inner = "const g = () =>";
    for (body, inners, own) in [
        ("<b>x</b>\n  return 1", "Markup", "number"),
        ("<b>x</b>; return 1", "Markup", "number"),
        ("{ return <b>x</b> }\n  return 1", "Markup", "number"),
        ("1\n  return <b>x</b>", "number", "Markup"),
        ("{ return null }\n  return <b>x</b>", "…", "Markup"),
    ] {
        for place in PLACES {
            let input = place.replace('§', &format!("function f() {{\n  {inner} {body}\n}}"));
            let told = diag(
                S156 {
                    word: "const",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AFunction),
                        Arg::from(format!("function {inners} g() {{ … }}")),
                    ]),
                },
                at(&input, "const", 0),
                "const",
            );
            let found = check(Entry::File, &input).diags;
            if found != [no_result(&input, own), told] {
                wrong.push(format!("{input}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, 5 * PLACES.len());
}

/// The same without braces: the body of `f` is the second arrow function.
#[test]
fn an_arrow_function_that_gives_another_isnt_told_the_type_of_that_ones_markup() {
    let input = "const f = () => () => <b>x</b>\nnumber n = 1\n";
    let expected = diag(
        S156 {
            word: "const",
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from("function … f() { … }"),
            ]),
        },
        0.."const".len(),
        "const",
    );
    assert_eq!(check(Entry::File, input).diags, [expected]);
}

#[test]
fn the_tree_of_a_function_with_no_result_type_that_gives_markup_or_null() {
    let input = "function f(boolean a) {\n  return a ? <b>x</b> : null\n}\n";
    let mut expected = vec![no_result(input, "Markup?")];
    expected.extend(ternaries(input));
    assert_parse(
        "function_that_gives_markup_or_null",
        Entry::File,
        input,
        &expected,
    );
}
