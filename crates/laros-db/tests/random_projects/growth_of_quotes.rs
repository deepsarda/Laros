//! Errors that show the file's code, in texts where that code grows with the text: each has an
//! error at each repetition, and so much code in it that printing all of it for each would take time
//! that grows with the square of the text's length.

use laros_test_support::fuzz::growth::{Shape, assert_linear};

use crate::growth::every_stage;

const ARROW: &str = "() => ";
const COMMENT: &str = "<!--a--> ";

/// Texts with an error at each repetition, where the code that each error quotes holds all the
/// code before it: "Code can nest as deep as you like, and an error at each level would otherwise
/// repeat all of it" (Compiler → 12. Diagnostics → How a message's text is put together, step 1).
const EACH_QUOTES_THE_CODE_BEFORE_IT: &[Shape] = &[
    shape("lambdas, then `=`", "function void f() {\n", ARROW, "= "),
    shape(
        "comments, then `=`",
        "function void f() {\nx ",
        COMMENT,
        "= ",
    ),
    shape(
        "comments, then values",
        "function void f() {\nx ",
        COMMENT,
        "= 1 ",
    ),
    shape(
        "a call, then comments",
        "function void f() {\ng(1) ",
        COMMENT,
        "= 1 ",
    ),
    shape(
        "comments, then comparisons",
        "function void f() {\nboolean b = 1 ",
        COMMENT,
        "== 1 ",
    ),
];

/// `first` once, then `open` and `close` a number of times each, in the body of a function.
const fn shape(
    name: &'static str,
    first: &'static str,
    open: &'static str,
    close: &'static str,
) -> Shape {
    Shape {
        name,
        levels: 0,
        before: first,
        open,
        middle: "",
        close,
        after: "\n}\n",
    }
}

/// `text` with a comment for each of its lambdas, all of them between the last lambda and what
/// follows it.
fn with_comments_after_the_lambdas(text: &str) -> String {
    let after = text.rfind(ARROW).map_or(0, |last| last + ARROW.len());
    let comments = COMMENT.repeat(text.matches(ARROW).count());
    format!("{}{comments}{}", &text[..after], &text[after..])
}

#[test]
fn printing_errors_that_quote_all_the_code_before_them_takes_linear_time() {
    assert_linear(
        "errors that quote the code before them",
        EACH_QUOTES_THE_CODE_BEFORE_IT,
        every_stage,
    );
}

/// The comments are no part of a quote, so each quote reads past all of them to find that more
/// code follows.
#[test]
fn printing_errors_that_quote_across_many_comments_takes_linear_time() {
    assert_linear(
        "errors that quote across comments",
        &EACH_QUOTES_THE_CODE_BEFORE_IT[..1],
        |text| every_stage(&with_comments_after_the_lambdas(text)),
    );
}

/// Code that nests with an error at each level, whose fix line writes the code inside: it stands
/// there "whole, up to 300 characters" (step 4), so one far out writes no more than one far in.
const EACH_WRITES_THE_CODE_INSIDE_IT: &[Shape] = &[
    nested(
        "a type that may be missing twice",
        "",
        "List<",
        "string",
        "??>",
        " x = []\n",
    ),
    nested(
        "a type of another language",
        "",
        "List<",
        "int",
        "??>",
        " x = []\n",
    ),
    nested("arguments named with `=`", "x = ", "g(a = ", "1", ")", "\n"),
    nested("calls with `new`", "x = ", "new A(", "1", ")", "\n"),
    nested("values tested with `in`", "x = ", "(a in ", "b", ")", "\n"),
    nested(
        "conditions that assign",
        "x = ",
        "if (a = ",
        "b",
        ") c else d",
        "\n",
    ),
];

const fn nested(
    name: &'static str,
    before: &'static str,
    open: &'static str,
    middle: &'static str,
    close: &'static str,
    after: &'static str,
) -> Shape {
    Shape {
        name,
        levels: 1,
        before,
        open,
        middle,
        close,
        after,
    }
}

#[test]
fn printing_errors_that_write_all_the_code_inside_them_takes_linear_time() {
    assert_linear(
        "errors that write the code inside them",
        EACH_WRITES_THE_CODE_INSIDE_IT,
        every_stage,
    );
}
