//! What the advice of a `new` repeats of the code behind it: "Code it tells you to write stands there
//! whole" (Compiler → 12. Diagnostics → How a message's text is put together, rule 4), and it's Laros's.
//! So a string stands in Laros's quotes, a comment stays where it is, and a `!` or a `?.` that Laros
//! lacks is left out: each of them has its own error, or needs none.

use laros_diagnostics::Code;

use super::{Call, Write, assert_the_first_new_on_one_line, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error of a string in other quotes, whose edit writes `right`.
fn other_quotes(input: &str, written: &str, right: &str) -> Diag {
    let uses = if written.contains('`') {
        "backticks"
    } else {
        "single ones"
    };
    diag(
        Code::S006,
        at(input, written, 0),
        written,
        &format!("strings use double quotes, and {written} uses {uses}"),
        &format!("Write {right}. laros fix writes it."),
    )
    .safe(right)
}

/// Strings of other languages, and each in Laros's quotes.
const STRINGS: [(&str, &str); 8] = [
    ("'b'", "\"b\""),
    ("`b`", "\"b\""),
    ("''", "\"\""),
    ("'it\\'s'", "\"it's\""),
    ("'say \"b\"'", "\"say \\\"b\\\"\""),
    ("`a ${b} c`", "\"a @{b} c\""),
    ("'\\\\d+'", "\"\\\\d+\""),
    ("f'hi {b}'", "\"hi @{b}\""),
];

/// Code behind a `new` with `§` for a string, what the advice for it is, and what it is where the string
/// stands on a line of its own.
const CODE: [(&str, &str, &str, bool); 9] = [
    (
        "Todo { title: § }",
        "Todo { title: § }",
        "Todo { … }",
        false,
    ),
    (
        "Todo { title: § }.f(1)",
        "Todo { title: § }.f(1)",
        "Todo { … }.f(1)",
        false,
    ),
    (
        "Todo() { title: § }.title",
        "Todo { title: § }.title",
        "Todo { … }.title",
        false,
    ),
    (
        "Todo { title: \"c\" }.f(§)",
        "Todo { title: \"c\" }.f(§)",
        "Todo { title: \"c\" }.f( … )",
        false,
    ),
    ("Foo(§)", "Foo(§)", "Foo( … )", true),
    ("Foo(1, §).c", "Foo(1, §).c", "Foo( … )", true),
    ("Foo<string>(§)", "Foo<string>(§)", "Foo<string>( … )", true),
    ("Set([a, §])", "Set(a, §)", "Set(a, §)", false),
    ("Map([[§, 1]])", "{ §: 1 }", "{ §: 1 }", false),
];

/// The string has its own error too, which shows on a line of its own.
#[test]
fn a_string_in_other_quotes_stands_in_laross_in_the_advice() {
    let mut wrong = Vec::new();
    for (string, right) in STRINGS {
        for (code, on_one_line, over_lines, is_call) in CODE {
            let [on_one_line, over_lines] =
                [on_one_line, over_lines].map(|advice| advice.replace('§', right));
            for (line_break, advice) in [("", &on_one_line), ("\n", &over_lines)] {
                let code = code.replace('§', &format!("{line_break}{string}"));
                let input = format!("x = new {code}\ny = 1\n");
                let advice = if is_call { Call(advice) } else { Write(advice) };
                let mut expected = vec![no_new(&input, 0, advice)];
                if !line_break.is_empty() {
                    expected.push(other_quotes(&input, string, right));
                }
                let found = check(Entry::Body, &input).diags;
                if found != expected {
                    wrong.push(format!("{input:?}\n  {found:?}"));
                }
            }
            // What it says to write has no error itself.
            let written = check(Entry::Body, &format!("x = {on_one_line}\ny = 1\n"));
            assert_eq!(written.diags, [], "{on_one_line:?}");
        }
    }
    assert_none(&wrong, 2 * STRINGS.len() * CODE.len());
}

/// Quotes that belong to a text or to another string are what's written there.
#[test]
fn quotes_that_open_no_string_stay_as_they_are_in_the_advice() {
    let mut wrong = Vec::new();
    let rows = [
        "Todo { body: <p>it's 'c' `d`</p> }.body",
        "Todo { title: \"it's `b`\" }.title",
        "Todo { title: \"a @{f(\"it's\")}\" }",
    ];
    for record in rows {
        let written = format!("new {record}");
        wrong.extend(differs(
            (Entry::Body, "x = §\ny = 1\n"),
            &written,
            record,
            |start| no_new_at(start, Write(record)),
        ));
    }
    assert_none(&wrong, rows.len());
}

/// Code behind a `new` with a comment in it, and the advice. One blank stands where a comment with blanks
/// on both sides stood, or between two words, and none beside a bracket or before a comma.
const WITH_COMMENTS: [(&str, &str, bool); 19] = [
    (
        "Todo { title: \"b\" <!-- c --> }",
        "Todo { title: \"b\" }",
        false,
    ),
    (
        "Todo { <!-- c --> title: \"b\" }.title",
        "Todo { title: \"b\" }.title",
        false,
    ),
    (
        "Todo { title: \"b\" <!-- c -->, n: 1 }",
        "Todo { title: \"b\", n: 1 }",
        false,
    ),
    (
        "Todo { title: \"b\" }.f(<!-- c -->)",
        "Todo { title: \"b\" }.f()",
        false,
    ),
    (
        "Todo { title: \"b\" }.f(a <!-- c -->, <!-- d --> e)",
        "Todo { title: \"b\" }.f(a, e)",
        false,
    ),
    (
        "Todo { title: \"b\" } <!-- c --> .f()",
        "Todo { title: \"b\" }.f()",
        false,
    ),
    (
        "Todo { title: a <!-- c --> <!-- d --> is B }",
        "Todo { title: a is B }",
        false,
    ),
    (
        "Todo { title: a<!-- c -->+<!-- d -->b }",
        "Todo { title: a+b }",
        false,
    ),
    (
        "Todo { title: \"b\" <!-- c\nd --> }",
        "Todo { title: \"b\" }",
        false,
    ),
    (
        "Todo { title: \"<!-- c -->\" }",
        "Todo { title: \"<!-- c -->\" }",
        false,
    ),
    (
        "Todo { title: await<!-- c -->b }",
        "Todo { title: await b }",
        false,
    ),
    (
        "Todo { title: a is<!-- c -->B }",
        "Todo { title: a is B }",
        false,
    ),
    (
        "Todo { title: a +<!-- c --> b }",
        "Todo { title: a + b }",
        false,
    ),
    (
        "Todo { title: f(a,<!-- c --> b) }",
        "Todo { title: f(a, b) }",
        false,
    ),
    (
        "Todo { title: f( <!-- c --> a) }",
        "Todo { title: f(a) }",
        false,
    ),
    (
        "Todo { tags: [ <!-- c --> a] }",
        "Todo { tags: [a] }",
        false,
    ),
    ("Foo(1 <!-- c -->).a", "Foo(1).a", true),
    ("Foo<string> <!-- c --> .a", "Foo<string>().a", true),
    ("Set([a, <!-- c --> b])", "Set(a, b)", false),
];

#[test]
fn a_comment_is_left_out_of_the_advice() {
    let mut wrong = Vec::new();
    for (code, advice, is_call) in WITH_COMMENTS {
        let written = format!("new {code}");
        wrong.extend(differs(
            (Entry::Body, "x = §\ny = 1\n"),
            &written,
            advice,
            |start| no_new_at(start, if is_call { Call(advice) } else { Write(advice) }),
        ));
    }
    assert_none(&wrong, WITH_COMMENTS.len());
}

/// "Laros has no `!` after a value", and no `?.[` or `?.(`: the `new`'s advice has none of them. Each has
/// its own error, whose advice is a test of the value, and which shows on another line than the `new`.
#[test]
fn a_bang_and_a_question_dot_are_left_out_of_the_advice() {
    let input = concat!(
        "x = new Todo { title: \"b\" }.f()!\n",
        "x = new Todo { title: \"c\" }!.g\n",
        "x = new Todo { title: \"d\" }?.[0]\n",
        "x = new Todo { title: \"e\" }.f?.(1)\n",
        "x = new Foo(1).f()!\n",
        "x = new Foo(2)!.f()\n",
        "x = new Todo { title: \"g\" }?.x\n",
        "x = new Todo {\n  title: \"h\" }!.g\n",
        "x = new Todo {\n  title: \"i\" }?.[0]\n",
        "x = new Todo {\n  title: \"j\" }.f?.(1)\n",
        "x = new Foo(\n  3)!.f()\n",
        "x = new Foo<\n  string>(4).f()!\n",
        "y = 1\n",
    );
    let no_bang = |line: &str, value: &str, form: &str| {
        let bang = at(input, line, 0).end;
        diag(
            Code::S149,
            bang - 1..bang,
            "!",
            &format!("Laros has no `{value}!`"),
            &format!("Give it a name and test that, or write `{form}.orBug(\"…\")`."),
        )
    };
    let no_question = |bracket: &str, call: &str| {
        let sign = at(input, &format!("?.{bracket}"), 1).start;
        diag(
            Code::S149,
            sign..sign + 2,
            "?.",
            &format!("Laros has no `?.{bracket}`"),
            &format!("Give it a name first, like `value`, test that, and write `value{call}`."),
        )
    };
    assert_parse(
        "new_before_what_ends_in_null_signs",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Todo { title: \"b\" }.f()")),
            no_new(input, 1, Write("Todo { title: \"c\" }.g")),
            no_new(input, 2, Write("Todo { title: \"d\" }[0]")),
            no_new(input, 3, Write("Todo { title: \"e\" }.f(1)")),
            no_new(input, 4, Call("Foo(1).f()")),
            no_new(input, 5, Call("Foo(2).f()")),
            // A `?.` before a name is Laros's own.
            no_new(input, 6, Write("Todo { title: \"g\" }?.x")),
            no_new(input, 7, Write("Todo { … }.g")),
            no_bang("\"h\" }!", "Todo { title: \"h\" }", "Todo { … }"),
            no_new(input, 8, Write("Todo { … }[0]")),
            no_question("[", "[0]"),
            no_new(input, 9, Write("Todo { … }.f(1)")),
            no_question("(", "(1)"),
            no_new(input, 10, Call("Foo( 3).f()")),
            no_bang("3)!", "Foo( 3)", "Foo( … )"),
            no_new(input, 11, Call("Foo< string>(4).f()")),
            no_bang("(4).f()!", "Foo< string>(4).f()", "…"),
        ],
    );
}

/// In parentheses a value goes on over a line break, and the advice stands on one line. Where one that
/// it goes on with holds a mistake, there's a `…` in its brackets.
#[test]
fn an_index_behind_a_records_value_follows_it_with_no_blank() {
    let input = concat!(
        "f(new Todo { title: \"b\" }\n",
        "  [0])\n",
        "f(new Todo { title: \"b\" }\n",
        "  .f())\n",
        "x = new Todo { title: \"b\" }[a!]\n",
        "x = new Todo { title: \"b\" }[\n",
        "  a!]\n",
        "y = 1\n",
    );
    let bang = at(input, "a!", 1).end;
    let no_bang = diag(
        Code::S149,
        bang - 1..bang,
        "!",
        "Laros has no `a!`",
        "Test it first, like `if (a != null)`, or write `a.orBug(\"…\")`.",
    );
    assert_eq!(
        check(Entry::Body, input).diags,
        [
            no_new(input, 0, Write("Todo { title: \"b\" }[0]")),
            no_new(input, 1, Write("Todo { title: \"b\" }.f()")),
            no_new(input, 2, Write("Todo { title: \"b\" }[ … ]")),
            no_new(input, 3, Write("Todo { title: \"b\" }[ … ]")),
            no_bang,
        ]
    );
}

/// Inside the brackets a mistake is part of what the advice leaves as it was written.
#[test]
fn a_bang_inside_brackets_leaves_a_gap_there() {
    let input = concat!(
        "x = new Todo { title: \"b\" }.f(\n  a!)\n",
        "x = new Todo {\n  title: b! }.f()\n",
        "y = 1\n",
    );
    let no_bang = |value: &str| {
        let bang = at(input, &format!("{value}!"), 0).end;
        diag(
            Code::S149,
            bang - 1..bang,
            "!",
            &format!("Laros has no `{value}!`"),
            &format!(
                "Test it first, like `if ({value} != null)`, or write `{value}.orBug(\"…\")`."
            ),
        )
    };
    let advice = [
        Write("Todo { title: \"b\" }.f( … )"),
        Write("Todo { … }.f()"),
    ];
    assert_eq!(
        check(Entry::Body, input).diags,
        [
            no_new(input, 0, advice[0]),
            no_bang("a"),
            no_new(input, 1, advice[1]),
            no_bang("b"),
        ]
    );
    assert_the_first_new_on_one_line(input, &advice);
}
