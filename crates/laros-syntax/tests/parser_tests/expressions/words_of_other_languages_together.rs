//! Operators that another language writes as a word, several in one value and wherever a value
//! stands. "Where one stands as the operator, it's one compile error at the word" (Language
//! specification → Lexical structure → Operators and punctuation), so each word is an error of its
//! own, which shows where no other stands before it on its line, and the rest reads as it was meant.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What `word`, at its `nth` place in `input`, is reported as.
fn refused(input: &str, word: &str, nth: usize, fix: &str) -> Diag {
    diag(
        Code::S149,
        at(input, word, nth),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

/// The word written as Laros's operator `op`.
fn written(input: &str, word: &str, nth: usize, op: &str) -> Diag {
    refused(input, word, nth, &format!("Write `{op}` instead.")).safe(op)
}

#[test]
fn a_negation_as_a_word_beside_another_is_one_error_each() {
    let input = concat!(
        "x = not not a\n",
        "x = not f(\n  not a)\n",
        "x = !not b\n",
        "x = not !c\n",
        "x = d == not e\n",
        "y = 2\n",
    );
    assert_parse(
        "negations_as_words",
        Entry::Body,
        input,
        // The second one shares its line with the first.
        &[0, 2, 3, 4, 5, 6].map(|nth| written(input, "not", nth, "!")),
    );
}

/// The words bind as the operators they stand for: `and` before `or`, and `not` before both.
#[test]
fn words_between_the_same_values_group_as_the_operators_do() {
    let input = concat!(
        "x = a and not b\n",
        "x = a and\n  not b\n",
        "x = c or d and e\n",
        "x = c or\n  d and e\n",
        "y = 2\n",
    );
    assert_parse(
        "words_that_bind_as_operators",
        Entry::Body,
        input,
        &[
            written(input, "and", 0, "&&"),
            written(input, "and", 1, "&&"),
            written(input, "not", 1, "!"),
            written(input, "or", 0, "||"),
            written(input, "or", 1, "||"),
            written(input, "and", 3, "&&"),
        ],
    );
}

/// The parentheses `??` needs beside `&&` are a second mistake, which writing `&&` leaves
/// (Expressions → Precedence, rule 1).
#[test]
fn and_as_a_word_beside_a_nullish_operator_is_the_error_before_the_missing_parentheses() {
    let input = "x = a and b ?? c\ny = 2\n";
    assert_parse(
        "and_as_a_word_beside_a_nullish_operator",
        Entry::Body,
        input,
        &[written(input, "and", 0, "&&")],
    );
    let mended = input.replace("and", "&&");
    let mixed = diag(
        Code::S086,
        at(&mended, "&&", 0),
        "&&",
        "`??` and `&&` can't be mixed without parentheses: a && b ?? c could mean two things",
        "Write (a && b) ?? c, or a && (b ?? c).",
    );
    assert_eq!(check(Entry::Body, &mended).diags, [mixed]);
}

const CALL_FOO: &str = "Call the class's name: Foo(1).";

/// The advice writes the call and what goes on from it, and leaves out what stands around them.
#[test]
fn new_beside_an_operator_is_one_error_that_writes_the_call_alone() {
    let input = "x = -new Foo(1)\nx = new Foo<number>(1).b() + 2\nx = c as Bar + 1\ny = 2\n";
    assert_parse(
        "new_and_as_beside_an_operator",
        Entry::Body,
        input,
        &[
            refused(input, "new", 0, CALL_FOO),
            refused(
                input,
                "new",
                1,
                "Call the class's name: Foo<number>(1).b().",
            ),
            refused(
                input,
                "as",
                0,
                "Remove `as Bar` where the value has that type. To test whether it does, use `is` \
                 or `match`.",
            ),
        ],
    );
}

#[test]
fn each_word_at_a_statements_start_is_one_error_and_the_lines_around_stay() {
    let input = concat!(
        "new Foo(1).run()\n",
        "not c\n",
        "a and b\n",
        "c instanceof Foo\n",
        "a or g()\n",
        "typeof d\n",
        "y = 2\n",
    );
    let checked = assert_parse(
        "words_at_a_statements_start",
        Entry::Body,
        input,
        &[
            refused(input, "new", 0, "Call the class's name: Foo(1).run()."),
            written(input, "not", 0, "!"),
            written(input, "and", 0, "&&"),
            written(input, "instanceof", 0, "is"),
            written(input, "or", 0, "||"),
            refused(
                input,
                "typeof",
                0,
                "To test the type of a value, use `is`, like: d is string",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 7);
}

#[test]
fn each_word_in_an_item_of_brackets_a_branch_and_an_arm_is_one_error() {
    let input = concat!(
        "f((Foo a) => not a.b)\n",
        "f(a: not b,\n  c: new Foo(1))\n",
        "x = match (a) { 1 => not b;\n  _ => b or c }\n",
        "x = [not a,\n  new Foo(1)]\n",
        "x = { \"a\": not b,\n  \"c\": new Foo(1) }\n",
        "x = Todo { a: not b;\n  c: d and e }\n",
        "x = if (a) not b\n  else c or d\n",
        "number z = a and b\n",
        "return not a\n",
    );
    assert_parse(
        "words_in_items_branches_and_arms",
        Entry::Body,
        input,
        &[
            written(input, "not", 0, "!"),
            written(input, "not", 1, "!"),
            refused(input, "new", 0, CALL_FOO),
            written(input, "not", 2, "!"),
            written(input, "or", 0, "||"),
            written(input, "not", 3, "!"),
            refused(input, "new", 1, CALL_FOO),
            written(input, "not", 4, "!"),
            refused(input, "new", 2, CALL_FOO),
            written(input, "not", 5, "!"),
            written(input, "and", 0, "&&"),
            written(input, "not", 6, "!"),
            written(input, "or", 1, "||"),
            written(input, "and", 1, "&&"),
            written(input, "not", 7, "!"),
        ],
    );
}

#[test]
fn each_word_in_an_insertion_is_one_error_and_the_elements_stay() {
    let input = concat!(
        "component C() {\n",
        "  <p>@{a and b}</p>\n",
        "  <p>@{new Foo(1)}</p>\n",
        "  <p title=@{not a}>this and that</p>\n",
        "  <p>@{c as Bar}</p>\n",
        "}\n",
    );
    assert_parse(
        "words_in_insertions",
        Entry::File,
        input,
        &[
            written(input, "and", 0, "&&"),
            refused(input, "new", 0, CALL_FOO),
            written(input, "not", 0, "!"),
            refused(
                input,
                "as",
                0,
                "Remove `as Bar` where the value has that type. To test whether it does, use `is` \
                 or `match`.",
            ),
        ],
    );
}

/// "None of the words is a keyword", so a line that ends or starts with one as a name is whole, and one
/// in a list or before a loop's `;` is a value.
#[test]
fn a_word_as_a_value_at_a_lines_end_or_start_is_no_error() {
    assert_parse(
        "words_as_values_beside_line_breaks",
        Entry::Body,
        concat!(
            "x = a\n",
            "and = b\n",
            "x = new\n",
            "Foo(1)\n",
            "x = not\n",
            "y = [not, new, and]\n",
            "for (T x of new; key x.id) { g(x) }\n",
        ),
        &[],
    );
}
