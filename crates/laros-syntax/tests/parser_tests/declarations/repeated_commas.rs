//! Two commas in a row (Language specification → How to read this specification → Grammar
//! notation: "Two commas or two `;` in a row are a syntax error: `f(a,,b)`, `f(,)`, `[1,,]`"). In
//! every list the extra ones are one error, however many they are, and the items around them
//! stay. One comma after the last item is allowed.

use laros_diagnostics::{Arg, NoteId, messages::S020};

use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the extra comma of the `nth` `,,` of the input, where an `item` was expected.
fn extra(input: &str, nth: usize, item: Arg) -> Diag {
    at_comma(at(input, ",,", nth).end - 1, item)
}

fn at_comma(at: usize, item: Arg) -> Diag {
    diag(
        S020 {
            expected: item.clone(),
            found: NoteId::Quoted.with([","]),
            fix: NoteId::RemoveOrWriteInItsPlace.with([NoteId::Quoted.with([","]), item]),
        },
        at..at + 1,
        ",",
    )
}

#[test]
fn a_second_comma_in_a_declarations_list_is_one_error() {
    let input = concat!(
        "import { a,, b } from \"pkg\"\n",
        "function void f(number a,, number b) { }\n",
        "function void g<A,, B>(\n  A a, B b,,) { }\n",
        "function void h(void done(number a,, number b))\n  requires A,, B { }\n",
        "record R { string a,, string b }\n",
        "union U = One(number a,, number b) | Two\n",
        "tokens { color { a: \"x\",, b: \"y\" } }\n",
        "config { a: 1,, b: 2 }\n",
    );
    assert_parse(
        "second_comma_in_a_declaration",
        Entry::File,
        input,
        &[
            extra(input, 0, Arg::from(NoteId::AnImportedName)),
            extra(input, 1, Arg::from(NoteId::AParameter)),
            extra(input, 2, Arg::from(NoteId::ATypeParameter)),
            extra(input, 3, Arg::from(NoteId::AParameter)),
            extra(input, 4, Arg::from(NoteId::AParameter)),
            extra(input, 5, Arg::from(NoteId::AType)),
            extra(input, 6, Arg::from(NoteId::AField)),
            extra(input, 7, Arg::from(NoteId::AField)),
            extra(input, 8, Arg::from(NoteId::ATokenEntry)),
            extra(input, 9, Arg::from(NoteId::AConfigEntry)),
        ],
    );
}

/// A `,` with nothing before it is one too many as well.
#[test]
fn a_comma_before_the_first_item_is_the_same_error() {
    let input = concat!(
        "import { , } from \"pkg\"\n",
        "function void f(, number a) { }\n",
        "function void g<,>() { }\n",
        "record R { , string a }\n",
    );
    let first = |nth, item: Arg| at_comma(at(input, ",", nth).start, item);
    assert_parse(
        "comma_before_the_first_item",
        Entry::File,
        input,
        &[
            first(0, Arg::from(NoteId::AnImportedName)),
            first(1, Arg::from(NoteId::AParameter)),
            first(2, Arg::from(NoteId::ATypeParameter)),
            first(3, Arg::from(NoteId::AField)),
        ],
    );
}

#[test]
fn a_second_comma_among_values_is_one_error() {
    let input = concat!(
        "f(a,, b)\n",
        "f(a,,)\n",
        "f(a: 1,, b: 2)\n",
        "x = [1,, 2]\n",
        "x = [1,,]\n",
        "g((number a,, number b) => a)\n",
        "f(\n  a,\n  ,\n  b,\n)\n",
        "f(,)\n",
        "x = [,]\n",
    );
    let alone = |text: &str| at(input, text, 0).start + text.len() - 1;
    assert_parse(
        "second_comma_among_values",
        Entry::Body,
        input,
        &[
            extra(input, 0, Arg::from(NoteId::AnArgument)),
            extra(input, 1, Arg::from(NoteId::AnArgument)),
            extra(input, 2, Arg::from(NoteId::AnArgument)),
            extra(input, 3, Arg::from(NoteId::AListItem)),
            extra(input, 4, Arg::from(NoteId::AListItem)),
            extra(input, 5, Arg::from(NoteId::AParameter)),
            at_comma(alone("a,\n  ,"), Arg::from(NoteId::AnArgument)),
            at_comma(alone("f(,"), Arg::from(NoteId::AnArgument)),
            at_comma(alone("x = [,"), Arg::from(NoteId::AListItem)),
        ],
    );
}

/// "A run of broken text is one error" (Compiler → 10. The front end → The parser → Recovery,
/// item 1).
#[test]
fn a_run_of_commas_is_one_error() {
    let input = concat!(
        "f(a,,, b)\n",
        "f(,,)\n",
        "g((number a,,,, number b) => a)\n",
    );
    let run = |start: usize, text: &str, item: Arg, fix: Arg| {
        diag(
            S020 {
                expected: item,
                found: NoteId::Quoted.with([text]),
                fix,
            },
            start..start + text.len(),
            text,
        )
    };
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "runs_of_commas",
        Entry::Body,
        input,
        &[
            run(
                start("a,,,") + 2,
                ",,",
                Arg::from(NoteId::AnArgument),
                NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([",,"]), Arg::from(NoteId::AnArgument)]),
            ),
            run(
                start("(,,)") + 1,
                ",,",
                Arg::from(NoteId::AnArgument),
                NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([",,"]), Arg::from(NoteId::AnArgument)]),
            ),
            run(
                start("a,,,,") + 2,
                ",,,",
                Arg::from(NoteId::AParameter),
                NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([",,,"]), Arg::from(NoteId::AParameter)]),
            ),
        ],
    );
}

#[test]
fn a_run_of_commas_in_a_list_is_one_error() {
    let input = "x = [1,,, 2]\n";
    assert_reads_as(
        Entry::Body,
        input,
        "x = [1, 2]\n",
        &[",,"],
        &[diag(
            S020 {
                expected: NoteId::AListItem,
                found: NoteId::Quoted.with([",,"]),
                fix: NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([",,"]), Arg::from(NoteId::AListItem)]),
            },
            7..9,
            ",,",
        )],
    );
}

#[test]
fn a_second_comma_between_patterns_is_one_error() {
    let input = "match (s) { Circle(a,, b) => f(a) }\n";
    assert_reads_as(
        Entry::Body,
        input,
        "match (s) { Circle(a, b) => f(a) }\n",
        &[","],
        &[extra(input, 0, Arg::from(NoteId::APattern))],
    );
}

#[test]
fn a_second_comma_between_the_entries_of_a_map_is_one_error() {
    let input = "x = { \"a\": 1,, \"b\": 2 }\nx = { \"c\": 3,, }\nx = { \"a\": 1, }\n";
    assert_parse(
        "second_comma_in_a_map",
        Entry::Body,
        input,
        &[
            extra(input, 0, Arg::from(NoteId::AMapEntry)),
            extra(input, 1, Arg::from(NoteId::AMapEntry)),
        ],
    );
}

#[test]
fn a_second_comma_between_the_fields_of_a_record_literal_is_one_error() {
    let input = "x = U { a: 1,, b: 2 }\nx = U { a: 1,, }\nx = U { a: 1, }\n";
    assert_parse(
        "second_comma_in_a_record_literal",
        Entry::Body,
        input,
        &[
            extra(input, 0, Arg::from(NoteId::AField)),
            extra(input, 1, Arg::from(NoteId::AField)),
        ],
    );
}

#[test]
fn one_comma_after_the_last_item_is_allowed() {
    assert_parse(
        "comma_after_the_last_item",
        Entry::File,
        concat!(
            "import { a, b, } from \"pkg\"\n",
            "function void f<T,>(number a, number b,) {\n",
            "  f(a, b,)\n",
            "  x = [1, 2,]\n",
            "  g((number a, number b,) => a)\n",
            "  match (s) { Circle(a, b,) => f(a) }\n",
            "  Map<string, number,> z = y\n",
            "}\n",
            "record R { string a, string b, }\n",
            "union U = One(number a, number b,) | Two\n",
            "tokens { color { a: \"x\", b: \"y\", } }\n",
        ),
        &[],
    );
}
