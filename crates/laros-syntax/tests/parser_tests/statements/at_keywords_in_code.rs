//! `@if`, `@else`, `@for` and `@match` written in code: one error at each `@`, with a safe fix
//! that drops it, then read as the keyword so nothing after it breaks (Language
//! specification → Markup → Modes → Back to code with @, rules 3 and 6 and the printed errors). `@{ }` in code is its own error.

use laros_diagnostics::Code;

use super::first_of_each_line;
use crate::{Diag, Entry, assert_parse, at, check, diag};

fn at_in_code(input: &str, nth: usize, keyword: &str) -> Diag {
    diag(
        Code::S034,
        at(input, "@", nth),
        "@",
        "@ only switches to code inside markup, and here you're in code already",
        &format!("Write `{keyword}` without the `@`."),
    )
    .safe("")
}

#[test]
fn at_if_and_at_else_in_a_function_are_one_if_statement_and_two_errors() {
    let input = "function void f(boolean a) {\n  @if (a) { log.info(\"x\") }\n  @else { log.info(\"y\") }\n}\n";
    let checked = assert_parse(
        "at_if_else_in_a_function",
        Entry::File,
        input,
        &[at_in_code(input, 0, "if"), at_in_code(input, 1, "else")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_STMT), 1);
}

#[test]
fn at_for_in_a_function_is_one_error_and_a_for_statement() {
    let input =
        "function void f(List<number> xs) {\n  @for (number x of xs) { log.info(\"x\") }\n}\n";
    assert_parse(
        "at_for_in_a_function",
        Entry::File,
        input,
        &[at_in_code(input, 0, "for")],
    );
}

#[test]
fn at_match_in_a_function_is_one_error_and_a_match() {
    let input = "function void f(number s) {\n  @match (s) {\n    _ => log.info(\"x\")\n  }\n}\n";
    assert_parse(
        "at_match_in_a_function",
        Entry::File,
        input,
        &[at_in_code(input, 0, "match")],
    );
}

#[test]
fn an_at_brace_in_code_is_one_error_read_as_its_value() {
    let input = "number x = @{ 1 }\n";
    assert_parse(
        "at_brace_in_code",
        Entry::Body,
        input,
        &[diag(
            Code::S062,
            at(input, "@{", 0),
            "@{",
            "this place is code already, so @{ } isn't needed here",
            "Write the expression directly without `@{ }`.",
        )],
    );
}

#[test]
fn an_at_brace_as_an_arms_value_says_the_arm_is_code_already() {
    // Back to code with @, the last printed error: the arm's own message, with the arm written without `@{ }`.
    let input = concat!(
        "function string f(Async<Cart> cart) {\n",
        "  return match (cart) {\n",
        "    Done(Cart c) => @{ if (inCart(c)) \"In your cart\" else \"\" }\n",
        "    _ => \"\"\n",
        "  }\n",
        "}\n",
    );
    assert_parse(
        "at_brace_as_an_arm_value",
        Entry::File,
        input,
        &[diag(
            Code::S023,
            at(input, "@{", 0),
            "@{",
            "an arm's value is code already, so @{ } isn't needed here",
            "Write the value itself: Done(Cart c) => if (inCart(c)) \"In your cart\" else \"\".",
        )],
    );
}

/// Rule 6 holds wherever code is written, a value's place included: each `@` is one error, and
/// the keyword after it parses as it would without it.
#[test]
fn at_if_and_at_else_as_an_assignments_value() {
    let input = "x = @if (a) 1\n  @else 2\n";
    let checked = assert_parse(
        "at_if_else_as_a_value",
        Entry::Body,
        input,
        &[at_in_code(input, 0, "if"), at_in_code(input, 1, "else")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELSE_BRANCH), 1);
}

/// A value on the line below its `=` is that `=`'s all the same.
#[test]
fn at_if_and_at_else_on_the_line_below_the_equals_sign() {
    let input = "number x =\n  @if (a) 1\n  @else 2\nx = \n  @if (a) 1\n  @else 2\nb()\n";
    let checked = assert_parse(
        "at_if_else_below_an_equals_sign",
        Entry::Body,
        input,
        &[
            at_in_code(input, 0, "if"),
            at_in_code(input, 1, "else"),
            at_in_code(input, 2, "if"),
            at_in_code(input, 3, "else"),
        ],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 2);
}

#[test]
fn at_if_after_a_match_arms_arrow() {
    let input = concat!(
        "function number f(number n, boolean a) {\n",
        "  return match (n) {\n",
        "    0 => @if (a) 1 else 2\n",
        "    _ => 3\n",
        "  }\n",
        "}\n",
    );
    let checked = assert_parse(
        "at_if_as_an_arms_value",
        Entry::File,
        input,
        &[at_in_code(input, 0, "if")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::MATCH_ARM), 2);
}

#[test]
fn at_if_inside_an_insertion() {
    // Inside `@{ }` you're in code already, so the `@` of `@if` is rule 6's error there too.
    let input = "<p>@{ @if (a) 1 else 2 }</p>\n";
    let checked = assert_parse(
        "at_if_inside_an_insertion",
        Entry::Content,
        input,
        &[at_in_code(input, 1, "if")],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::INSERTION_EXPR), 1);
}

#[test]
fn at_else_at_if_after_an_if_statement() {
    let input = "if (a) {} @else @if (a) {}\n";
    let found = [at_in_code(input, 0, "else"), at_in_code(input, 1, "if")];
    let name = "at_else_at_if_after_an_if";
    let checked = assert_parse(name, Entry::Body, input, &found[..1]);
    assert_eq!(checked.found, found);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_STMT), 2);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::ELSE_BRANCH), 1);
}

/// "Then read as `if`, `else`, `for`, `match`, with the `@` left in the tree, so nothing after it
/// breaks" (Where the grammar alone can't choose): in a statement with a mistake of its own, the `@` is
/// found, and then what's found with no `@` there. The `@` comes first, so it's the one of its line.
#[track_caller]
fn assert_the_at_is_one_more_mistake(statements: &[&str]) {
    for statement in statements {
        let without = format!("{statement}\nd()\n");
        let own = check(Entry::Body, &without);
        assert_eq!(own.diags.len(), 1, "{without}");

        let with = format!("@{without}");
        let keyword = statement.split(' ').next().expect("a keyword");
        let mut found = vec![at_in_code(&with, 0, keyword)];
        found.extend(own.found.into_iter().map(|error| Diag {
            at: error.at.start + 1..error.at.end + 1,
            ..error
        }));
        let checked = check(Entry::Body, &with);
        assert_eq!(checked.found, found, "{with}");
        assert_eq!(checked.diags, first_of_each_line(&with, &found), "{with}");
    }
}

#[test]
fn a_mistake_after_the_at_is_found_beside_it() {
    assert_the_at_is_one_more_mistake(&[
        "if (a == ) { c() }",
        "if (a b) { c() }",
        "if (a)) { c() }",
        "if a { c() }",
        "if (a == 'b') { c() }",
        "if (a) { c( }",
        "if (a) { \"abc }",
        "for (a of b) { c() }",
        "for (string a in b) { c() }",
        "match (a b) { _ => 1 }",
    ]);
}

#[test]
fn a_header_cut_short_after_the_at_is_found_beside_it() {
    assert_the_at_is_one_more_mistake(&[
        "if (a { c() }",
        "for (string a of b { c() }",
        "if (a == \"b) {\n  c()\n}",
        "match (f(\"b)) {\n  _ => 1\n}",
    ]);
}
