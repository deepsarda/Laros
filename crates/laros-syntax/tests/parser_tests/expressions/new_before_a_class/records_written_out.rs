//! `new` before a record literal, as C# writes an object with its fields. "JavaScript's `new` isn't
//! Laros" (Language specification → Expressions → Type names as values), and what stands behind it is
//! right already: so the advice is that code, with what goes on after it, and never a call of it.
//!
//! "Code it tells you to write stands there whole", and "a whole part that stays as it was written may
//! stand as `…`" (Compiler → 12. Diagnostics → How a message's text is put together, rule 4). That's a
//! part over lines, and one that holds a mistake with an error of its own.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::{Call, DATE, Write, assert_the_first_new_on_one_line, no_new, no_new_at};
use crate::around::{around, assert_none, differs};
use crate::{Entry, assert_parse, at, check, diag};

/// A record written out, with what goes on after it.
const RECORDS: [&str; 23] = [
    "Todo { title: \"b\" }",
    "Todo { title: \"b\", n: 1 }",
    "Todo {}",
    // A member, a call and an index, alone and in a row.
    "Todo { title: \"b\" }.title",
    "Todo { title: \"b\" }.f()",
    "Todo { title: \"b\" }.f(1).g",
    "Todo { title: \"b\" }[0]",
    "Todo { title: \"b\" }.f()[0].g",
    "Todo { title: \"b\" }.f({ a: 1 }, \"c\")[\"d\"]",
    "Todo {}.f()",
    // The `?` of a `?.`, of a type and of a text is no end of it.
    "Todo { title: \"b\" }?.x",
    "Todo { title: \"b\" }.f()?.g()",
    "Todo { title: \"b\" }.f<string?>()",
    "Todo { title: \"a ? b\" }.title",
    // Type arguments of a method are its own.
    "Todo { title: \"b\" }.pick<string, number>(1).c",
    // Quotes, holes and brackets in its fields.
    "Todo { title: \"it's\" }.title",
    "Todo { title: \"a ${b}\" }.title",
    "Todo { list: [1, 2], sizes: { \"a\": 1 } }.list",
    "Todo { body: <p>a</p> }.body",
    "Todo { owner: User { name: \"a\" } }.owner.name",
    // The type of another file.
    "a.Todo { title: \"b\" }",
    "a.Todo { title: \"b\" }.title",
    "a.b.Todo { title: \"b\" }.f()",
];

/// Where one stands, with what goes on after it that's none of the object's: an error passed up, an
/// operator, and a closing bracket.
const PLACES: [&str; 11] = [
    "x = §\nz = 1\n",
    "x = §?\nz = 1\n",
    "x = §? + 1\nz = 1\n",
    "x = § + 1\nz = 1\n",
    "x = § < 3 && c\nz = 1\n",
    "x = § ?? c\nz = 1\n",
    "x = c == §\nz = 1\n",
    "x = await §\nz = 1\n",
    "return §\n",
    "g(§, 1)\nz = 1\n",
    "if (§) { c() }\nz = 1\n",
];

/// The code without its `new` has no error in the same place, and the tree around it is the same.
#[test]
fn a_new_before_a_record_literal_writes_the_literal_and_what_goes_on_after_it() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for record in RECORDS {
            let object = format!("new {record}");
            wrong.extend(differs((Entry::Body, place), &object, record, |start| {
                no_new_at(start, Write(record))
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * RECORDS.len());
}

/// JavaScript's `? :` is a mistake of its own (Lexical structure → Operators and punctuation), and none
/// of it is the object's.
#[test]
fn a_new_before_a_question_mark_leaves_it_and_what_follows_out_of_the_advice() {
    let input = concat!(
        "x = new Foo\n  ? 1 : 2\n",
        "x = new Foo<string?>\n  ? 1 : 2\n",
        "x = new Foo(1).a\n  ? 1 : 2\n",
        "x = new Todo { title: \"b\" }.done\n  ? 1 : 2\n",
        "x = new Foo<string?>(1)?\n",
    );
    let advice = [
        Call("Foo()"),
        Call("Foo<string?>()"),
        Call("Foo(1).a"),
        Write("Todo { title: \"b\" }.done"),
        Call("Foo<string?>(1)"),
    ];
    let ternary = |nth: usize, test: &str| {
        let sign = at(input, "  ? ", nth).start + 2;
        diag(
            Code::S059,
            sign..sign + 1,
            "?",
            "`? :` is JavaScript's, and Laros has no such operator",
            &format!("Write if ({test}) 1 else 2."),
        )
    };
    assert_parse(
        "new_before_a_question_mark",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            ternary(0, "Foo()"),
            no_new(input, 1, advice[1]),
            ternary(1, "Foo<string?>()"),
            no_new(input, 2, advice[2]),
            ternary(2, "Foo(1).a"),
            no_new(input, 3, advice[3]),
            ternary(3, "Todo { title: \"b\" }.done"),
            no_new(input, 4, advice[4]),
        ],
    );
    assert_the_first_new_on_one_line(input, &advice);
}

/// Each `new` has its own error, on a line of its own. What holds the second one is a `…` in the advice of
/// the first, which would write that `new` again.
#[test]
fn a_new_inside_another_ones_record_is_left_out_of_the_outer_advice() {
    let input = concat!(
        "x = new Todo {\n  owner: new User { name: \"a\" } }\n",
        "x = new Todo {\n  owner: new User { name: \"a\" } }.owner\n",
        "x = new Todo {\n  owner: new User { name: \"a\" }.name }.owner\n",
        "x = new Todo {\n  owner: new User(\"a\") }.owner\n",
        "x = new Todo {\n  at: new Date() }.at\n",
        "x = new Todo { title: \"b\" }.f(\n  new User(\"a\"))\n",
        "x = new Todo { owner: User { name: \"a\" } }.owner\n",
    );
    let user = Write("User { name: \"a\" }");
    let advice = [
        Write("Todo { … }"),
        Write("Todo { … }.owner"),
        Write("Todo { … }.owner"),
        Write("Todo { … }.owner"),
        Write("Todo { … }.at"),
        Write("Todo { title: \"b\" }.f( … )"),
        Write("Todo { owner: User { name: \"a\" } }.owner"),
    ];
    assert_parse(
        "new_in_the_record_of_another",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            no_new(input, 1, user),
            no_new(input, 2, advice[1]),
            no_new(input, 3, user),
            no_new(input, 4, advice[2]),
            no_new(input, 5, Write("User { name: \"a\" }.name")),
            no_new(input, 6, advice[3]),
            no_new(input, 7, Call("User(\"a\")")),
            no_new(input, 8, advice[4]),
            no_new(input, 9, DATE),
            no_new(input, 10, advice[5]),
            no_new(input, 11, Call("User(\"a\")")),
            no_new(input, 12, advice[6]),
        ],
    );
    assert_the_first_new_on_one_line(input, &advice);
}

const OVER_LINES: &str = concat!(
    "x = new Todo {\n",
    "  title: \"b\"\n",
    "  done: true\n",
    "}\n",
    "x = new Todo {\n",
    "  title: \"b\"\n",
    "  done: true\n",
    "}.title\n",
    "x = new Todo { title: \"b\" }\n",
    "  .title\n",
    "x = new Todo {\n",
    "  title: \"b\"\n",
    "}\n",
    "  .f()\n",
    "  .g()\n",
    "x = new Todo {\n",
    "  title: \"b\"\n",
    "  owner: new User { name: \"a\" }\n",
    "}.title\n",
    "x = new Todo { title: \"b\" }.f(\n",
    "  1\n",
    ")\n",
    "x = new Todo { title: \"b\" }.f()[\n",
    "  0\n",
    "].g\n",
);

/// The advice is one line, so a pair of brackets over lines is its form. "`.` and `?.`" go on from the
/// line above (Lexical structure → Statements and line breaks), with no space before them.
#[test]
fn a_record_over_lines_is_written_on_one_with_its_form() {
    let checked = assert_parse(
        "new_before_a_record_over_lines",
        Entry::Body,
        OVER_LINES,
        &[
            no_new(OVER_LINES, 0, Write("Todo { … }")),
            no_new(OVER_LINES, 1, Write("Todo { … }.title")),
            no_new(OVER_LINES, 2, Write("Todo { title: \"b\" }.title")),
            no_new(OVER_LINES, 3, Write("Todo { … }.f().g()")),
            no_new(OVER_LINES, 4, Write("Todo { … }.title")),
            no_new(OVER_LINES, 5, Write("User { name: \"a\" }")),
            no_new(OVER_LINES, 6, Write("Todo { title: \"b\" }.f( … )")),
            no_new(OVER_LINES, 7, Write("Todo { title: \"b\" }.f()[ … ].g")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 7);
}

#[test]
fn a_record_over_lines_has_the_same_advice_with_windows_line_breaks() {
    let fixes = |input: &str| -> Vec<String> {
        let diags = check(Entry::Body, input).diags;
        diags.into_iter().map(|error| error.fix).collect()
    };
    assert_eq!(fixes(&OVER_LINES.replace('\n', "\r\n")), fixes(OVER_LINES));
}

/// Quotes that `laros fix` mends are right in the advice already. Any other mistake in the fields is left
/// out with them. Each has its own error on a line of its own.
#[test]
fn a_record_beside_another_mistake_is_written_without_it() {
    let input = concat!(
        "x = new Todo {\n  title: 'b' }.title\n",
        "x = new Todo {\n  title: 'b', n: 1 }.f(\n  'c')\n",
        "x = new Todo {\n  title: }.title\n",
        "x = new Todo {\n  Title = \"b\" }.Title\n",
    );
    let quotes = |written: &str, nth: usize| {
        let right = written.replace('\'', "\"");
        diag(
            Code::S006,
            at(input, written, nth),
            written,
            &format!("strings use double quotes, and {written} uses single ones"),
            &format!("Write {right}. laros fix writes it."),
        )
        .safe(&right)
    };
    let missing = at(input, "title: }", 0).start + "title:".len();
    let equals = at(input, "Title =", 0).end;
    assert_parse(
        "new_before_a_record_with_a_mistake",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Todo { … }.title")),
            quotes("'b'", 0),
            no_new(input, 1, Write("Todo { … }.f( … )")),
            quotes("'b'", 1),
            quotes("'c'", 0),
            no_new(input, 2, Write("Todo { … }.title")),
            diag(
                Code::S065,
                missing..missing,
                "",
                "a value is missing after `:`",
                "Write the value, or remove the `:`.",
            ),
            no_new(input, 3, Write("Todo { … }.Title")),
            diag(
                Code::S173,
                equals - 1..equals,
                "=",
                "a field takes `:`, not `=`",
                "Write title: \"b\".",
            )
            .safe_over(equals - "Title =".len()..equals, "title :"),
        ],
    );
    assert_the_first_new_on_one_line(
        input,
        &[
            Write("Todo { title: \"b\" }.title"),
            Write("Todo { title: \"b\", n: 1 }.f(\"c\")"),
            Write("Todo { … }.title"),
            Write("Todo { … }.Title"),
        ],
    );
}

/// "A record is built by its name alone" (Types → Generics, rule 5), so what to write has no type arguments,
/// and they're part of the one mistake.
#[test]
fn a_record_with_type_arguments_is_written_without_them() {
    let input = concat!(
        "x = new Pair<number> { left: 1 }\n",
        "x = new Pair<number> { left: 1 }.left\n",
        "x = new a.Pair<number, string> { left: 1 }.f()[0]\n",
    );
    assert_parse(
        "new_before_a_record_with_type_arguments",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Pair { left: 1 }")),
            no_new(input, 1, Write("Pair { left: 1 }.left")),
            no_new(input, 2, Write("a.Pair { left: 1 }.f()[0]")),
        ],
    );
}

/// What stands around the `new` is read as with none there. What isn't closed is a `…` in the advice, and
/// has its own error on another line than the `new`.
#[test]
fn a_record_left_open_behind_a_new_is_its_error_and_the_brackets() {
    let rows = [
        ("Todo { title: \"b\"", "{", "}", "Todo { … }"),
        ("a\n  .Todo { title: \"b\"", "{", "}", "… { … }"),
        (
            "Todo { title: \"b\" }.f(1",
            "(",
            ")",
            "Todo { title: \"b\" }.f( … )",
        ),
        (
            "Todo { title: \"b\" }\n.f(1",
            "(",
            ")",
            "Todo { title: \"b\" }.f( … )",
        ),
    ];
    for (record, open, close, written) in rows {
        let input = format!("x = new {record}\ny = 2\n");
        let checked = check(Entry::Body, &input);
        let never_closed = diag(
            Code::S021,
            at(&input, open, 0),
            open,
            &format!("this `{open}` is never closed"),
            &format!("Close it with `{close}`."),
        );
        let mut expected = vec![no_new(&input, 0, Write(written))];
        if record.contains('\n') {
            expected.push(never_closed);
        }
        assert_eq!(checked.diags, expected, "{input:?}");
        let without = check(Entry::Body, &input.replace("new ", ""));
        assert_eq!(
            around(&checked.root(), &(4..8)),
            around(&without.root(), &(4..4)),
            "{input:?}"
        );
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input:?}");
    }
}
