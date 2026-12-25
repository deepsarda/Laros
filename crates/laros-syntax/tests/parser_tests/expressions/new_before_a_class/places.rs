//! A `new` in every place that a value stands: the one error at the `new`, with the same advice
//! wherever it is, and what's around the object reads as it does around any call.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S059, S149, S156, S159},
};

use super::{
    Advice, Call, DATE, ERROR, Use, Without, Write, assert_the_first_new_on_one_line, no_new,
    no_new_at,
};
use crate::around::{assert_none, differs};
use crate::expressions::operators_of_other_languages_in_every_place::PLACES;
use crate::{Diag, Entry, assert_parse, at, diag};

/// An object of each kind of advice, with commas in every pair of brackets it may have, alone and
/// with a member after it.
const OBJECTS: [(&str, Advice<'_>); 16] = [
    ("new Set(xs)", Write("Set.from(xs)")),
    ("new Set(xs).has(1)", Write("Set.from(xs)")),
    ("new Set([a, b])", Write("Set(a, b)")),
    ("new Set<string>()", Write("Set<string>()")),
    ("new Map<string, number>()", Write("{}")),
    (
        "new Map([[\"a\", 1], [\"b\", 2]])",
        Write("{ \"a\": 1, \"b\": 2 }"),
    ),
    (
        "new RegExp(\"a\", \"i\").test(s)",
        Write("regex(\"a\", ignoreCase: true)"),
    ),
    ("new Date()", DATE),
    ("new Date(y, m, 1).getTime()", DATE),
    ("new Intl.NumberFormat(\"en\", { a: 1 })", Use("`format.…`")),
    ("new WeakMap<User, string>()", Without("WeakMap")),
    ("new Foo(1)", Call("Foo(1)")),
    (
        "new Foo<string, number>(1).a",
        Call("Foo<string, number>(1).a"),
    ),
    ("new ui.Foo(1, 2).run(3)", Call("ui.Foo(1, 2).run(3)")),
    ("new Todo { b: 1, c: d }", Write("Todo { b: 1, c: d }")),
    (
        "new ui.Todo { b: 1, c: d }.run(e, 2)",
        Write("ui.Todo { b: 1, c: d }.run(e, 2)"),
    ),
];

/// Places beside those of every operator: behind and before one of Laros's own, in quotes, and as
/// what a `mount` makes, where `new Chart(canvas)` is what every example of a package has.
const MORE_PLACES: [(Entry, &str); 18] = [
    (Entry::Body, "x = -§\nz = 1\n"),
    (Entry::Body, "x = !§\nz = 1\n"),
    (Entry::Body, "x = await §\nz = 1\n"),
    (Entry::Body, "x = c + §\nz = 1\n"),
    (Entry::Body, "x = § - d\nz = 1\n"),
    (Entry::Body, "x = c == § && d\nz = 1\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = § is Foo\nz = 1\n"),
    (Entry::Body, "x = §?\nz = 1\n"),
    (Entry::Body, "x = (§).a\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "x = §"),
    (Entry::Body, "x = { \"c\": [§, d] }\nz = 1\n"),
    (Entry::Body, "return !§\n"),
    (Entry::Content, "<p title=\"@{§}\">@{c}</p>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<button on:click=@{() => f(§)}>x</button>\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "component C() {\n  mount Chart c = § cleanup { c.destroy() }\n  <p>a</p>\n}\n",
    ),
    (
        Entry::File,
        "component C() {\n  derived number n = await §\n  <p>@{n}</p>\n}\n",
    ),
];

#[test]
fn a_new_is_one_error_with_the_same_advice_in_every_place_of_a_value() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in PLACES.into_iter().chain(MORE_PLACES) {
        for (object, advice) in OBJECTS {
            all += 1;
            wrong.extend(differs(place, object, "d()", |start| {
                no_new_at(start, advice)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Several in one statement are an error each, as each is a value of its own. A line shows its first.
#[test]
fn every_new_of_a_statement_is_an_error() {
    let input = concat!(
        "g(new Date(),\n  new Map())\n",
        "a = [new Set(xs),\n  new Date()]\n",
        "a = new Date() -\n  new Date(b)\n",
        "a = { \"b\": new Date(),\n  \"c\": () => new Set() }\n",
        "a = \"\"\"\n  @{new Date()} to\n  @{new Foo(1).b}\n  \"\"\"\n",
        "a = \"@{new Date()} to @{new Foo(1).b}\"\n",
    );
    assert_parse(
        "new_several_times_in_a_statement",
        Entry::Body,
        input,
        &[
            no_new(input, 0, DATE),
            no_new(input, 1, Write("{}")),
            no_new(input, 2, Write("Set.from(xs)")),
            no_new(input, 3, DATE),
            no_new(input, 4, DATE),
            no_new(input, 5, DATE),
            no_new(input, 6, DATE),
            no_new(input, 7, Write("Set()")),
            no_new(input, 8, DATE),
            no_new(input, 9, Call("Foo(1).b")),
            no_new(input, 10, DATE),
        ],
    );
    // Without the string of several lines, whose line breaks are its own.
    let statements = input.split_once("a = \"\"\"").expect("the string").0;
    let first = [DATE, Write("Set.from(xs)"), DATE, DATE];
    assert_the_first_new_on_one_line(statements, &first);
}

/// JavaScript's `? :` and `typeof` are mistakes of their own (Lexical structure → Operators and
/// punctuation), so each `new` in one has its error too, on another line than theirs.
#[test]
fn a_new_in_a_ternary_or_after_a_typeof_is_an_error_beside_theirs() {
    let input = concat!(
        "a = c ? new Map() : new Set(xs)\n",
        "a = c ?\n  new Map() :\n  new Set(xs)\n",
        "if (typeof new Date() == \"object\") { b() }\n",
        "if (typeof f(\n  new Date()) == \"object\") { b() }\n",
    );
    let ternary = |nth| {
        diag(
            S059 {
                instead: "if (c) {} else Set.from(xs)",
            },
            at(input, "?", nth),
            "?",
        )
    };
    let type_of = |nth, value: &str| {
        diag(
            S149 {
                word: "typeof",
                fix: NoteId::TestTheTypeWithIs.with([value]),
            },
            at(input, "typeof", nth),
            "typeof",
        )
    };
    assert_parse(
        "new_in_a_ternary_and_after_typeof",
        Entry::Body,
        input,
        &[
            ternary(0),
            ternary(1),
            no_new(input, 2, Write("{}")),
            no_new(input, 3, Write("Set.from(xs)")),
            type_of(0, "…"),
            type_of(1, "f( … )"),
            no_new(input, 5, DATE),
        ],
    );
}

/// A declaring word says how a variable is written, and the `new` what its value is, which shows on a line
/// of its own. No type is guessed for it, so the first advice has a `…` there, with `mut` for a `let`,
/// which changes.
#[test]
fn a_new_after_a_declaring_word_is_an_error_beside_the_words() {
    let input = concat!(
        "const s = new Set(xs)\n",
        "const s =\n  new Set(xs)\n",
        "const m =\n  new Map<string, number>()\n",
        "let d =\n  new Date()\n",
    );
    let no_word = |word: &str, nth: usize, advice: Arg| {
        diag(S156 { word, fix: advice }, at(input, word, nth), word)
    };
    assert_parse(
        "new_after_a_declaring_word",
        Entry::Body,
        input,
        &[
            no_word(
                "const",
                0,
                NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("… s")]),
            ),
            no_word(
                "const",
                1,
                NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("… s")]),
            ),
            no_new(input, 1, Write("Set.from(xs)")),
            no_word(
                "const",
                2,
                NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("… m")]),
            ),
            no_new(input, 2, Write("{}")),
            no_word(
                "let",
                0,
                NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("mut … d")]),
            ),
            no_new(input, 3, DATE),
        ],
    );
}

/// "`throw`, `try`, `catch`, `Error` | `Result`, `?`, `panic`": the error at the `throw` says what to
/// write for the whole line, the object it throws included.
#[test]
fn a_new_that_is_thrown_is_part_of_the_throws_one_error() {
    let input = concat!(
        "throw new Error(\"a\")\n",
        "throw new TypeError(\"a\", { cause: e })\n",
        "if (c) { throw new Error(\"a\") }\n",
        "f(() => { throw new Error(\"a @{b}\") })\n",
        "throw new Set(xs)\n",
        "g()\n",
    );
    let expected: Vec<Diag> = (0..5)
        .map(|nth| {
            diag(
                S159 {
                    word: "throw",
                    fix: NoteId::WriteInstead.with(["return Err(…)"]),
                },
                at(input, "throw", nth),
                "throw",
            )
        })
        .collect();
    assert_parse("new_that_is_thrown", Entry::Body, input, &expected);
}

/// Anywhere else an `Error` is a value.
#[test]
fn a_new_error_that_is_not_thrown_is_an_error_at_its_new() {
    let input = "return new Error(\"a\")\nreject(new Error(\"b\"))\n";
    assert_parse(
        "new_error_not_thrown",
        Entry::Body,
        input,
        &[no_new(input, 0, ERROR), no_new(input, 1, ERROR)],
    );
}

/// "None of the words is a keyword, so a value or a function of yours may have the name."
#[test]
fn new_is_a_name_wherever_no_class_stands_behind_it_on_its_line() {
    let checked = assert_parse(
        "new_as_a_name",
        Entry::Body,
        "a = new\nDate = b\na = new(1)\na = b.new\na = new.b\nnew = Date\na = [new, Set]\n",
        &[],
    );
    assert_eq!(checked.root().children().count(), 7);
}
