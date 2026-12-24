//! A `new` in every place that a value stands: the one error at the `new`, with the same advice
//! wherever it is, and what's around the object reads as it does around any call.

use laros_diagnostics::Code;

use super::{Advice, Call, DATE, ERROR, Use, Without, Write, no_new, no_new_at};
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

/// Several in one line are an error each, as each is a value of its own.
#[test]
fn every_new_of_a_line_is_an_error() {
    let input = concat!(
        "g(new Date(), new Map())\n",
        "a = [new Set(xs), new Date()]\n",
        "a = new Date() - new Date(b)\n",
        "a = { \"b\": new Date(), \"c\": () => new Set() }\n",
        "a = \"${new Date()} to ${new Foo(1).b}\"\n",
    );
    assert_parse(
        "new_several_times_on_a_line",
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
        ],
    );
}

/// JavaScript's `? :` and `typeof` are mistakes of their own (Lexical structure → Operators and
/// punctuation), so each `new` in one has its error too.
#[test]
fn a_new_in_a_ternary_or_after_a_typeof_is_an_error_beside_theirs() {
    let input = "a = c ? new Map() : new Set(xs)\nif (typeof new Date() == \"object\") { b() }\n";
    let ternary = diag(
        Code::S059,
        at(input, "?", 0),
        "?",
        "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
        "Write if (c) a else b.",
    );
    let type_of = diag(
        Code::S149,
        at(input, "typeof", 0),
        "typeof",
        "Laros has no `typeof`",
        "To test the type of a value, use `is`, like: new Date() is string",
    );
    assert_parse(
        "new_in_a_ternary_and_after_typeof",
        Entry::Body,
        input,
        &[
            ternary,
            no_new(input, 0, Write("{}")),
            no_new(input, 1, Write("Set.from(xs)")),
            type_of,
            no_new(input, 2, DATE),
        ],
    );
}

/// A declaring word says how a variable is written, and the `new` what its value is. No type is
/// guessed for it, so the first advice has a `…` there, with `mut` for a `let`, which changes.
#[test]
fn a_new_after_a_declaring_word_is_an_error_beside_the_words() {
    let input = concat!(
        "const s = new Set(xs)\n",
        "const m = new Map<string, number>()\n",
        "let d = new Date()\n",
    );
    let no_word = |word: &str, nth: usize, advice: &str| {
        diag(
            Code::S156,
            at(input, word, nth),
            word,
            &format!("Laros has no `{word}`"),
            advice,
        )
    };
    assert_parse(
        "new_after_a_declaring_word",
        Entry::Body,
        input,
        &[
            no_word("const", 0, "Write a type, like … s."),
            no_new(input, 0, Write("Set.from(xs)")),
            no_word("const", 1, "Write a type, like … m."),
            no_new(input, 1, Write("{}")),
            no_word("let", 0, "Write a type, like mut … d."),
            no_new(input, 2, DATE),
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
        "f(() => { throw new Error(\"a ${b}\") })\n",
        "throw new Set(xs)\n",
        "g()\n",
    );
    let expected: Vec<Diag> = (0..5)
        .map(|nth| {
            diag(
                Code::S159,
                at(input, "throw", nth),
                "throw",
                "Laros has no `throw`",
                "Write `return Err(…)` instead.",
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
