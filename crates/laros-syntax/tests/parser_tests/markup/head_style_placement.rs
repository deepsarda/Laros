//! `head` first and only directly in a page's or a layout's body, `style` last and once
//! (Language specification → Declarations → Components, pages and layouts → The body, rule 2
//! and its printed errors). A misplaced `head` names what holds it.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn head_inside(input: &str, holder: &str) -> Diag {
    diag(
        Code::S033,
        at(input, "head", 0),
        "head",
        &format!(
            "head can only stand at the top of a page's or a layout's body, and this one is inside {holder}"
        ),
        "Move head { … } to the top of a page's or a layout's body.",
    )
}

macro_rules! misplaced_head {
    ($($name:ident: $holder:literal, $input:expr;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            assert_parse(stringify!($name), Entry::File, input, &[head_inside(input, $holder)]);
        }
    )*};
}

misplaced_head! {
    head_in_a_component_names_the_component:
        "a component", "component Card() {\n  head { title: \"Oops\" }\n  <p>hi</p>\n}\n";
    head_in_a_store_names_the_store:
        "a store", "store Cart {\n  head { title: \"Oops\" }\n}\n";
    head_in_a_function_names_the_function:
        "a function", "function void g() {\n  head { title: \"No\" }\n}\n";
    head_in_a_body_function_names_the_function:
        "a function", "page P() {\n  function void f() {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_if_names_the_if:
        "an `if`", "page P(boolean b) {\n  if (b) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_markup_if_names_the_if:
        "an `if`", "page P(boolean a) {\n  <div>@if (a) { head { title: \"No\" } }</div>\n}\n";
    head_in_a_for_names_the_for:
        "a `for`",
        "page P(List<number> xs) {\n  for (number x of xs) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_match_arm_names_the_arm:
        "a `match` arm",
        "page P(Status s) {\n  match (s) {\n    _ => {\n      head { title: \"No\" }\n    }\n  }\n}\n";
    head_in_a_timer_names_a_block:
        "a block", "page P() {\n  after(5s) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_effect_names_a_block:
        "a block", "page P() {\n  effect {\n    head { title: \"No\" }\n  }\n}\n";
    // A lambda is a function.
    head_in_a_lambda_names_a_function:
        "a function", "page P() {\n  () => void f = () => {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_handlers_lambda_names_a_function:
        "a function",
        "page P() {\n  <button on:click=@{() => { head { title: \"No\" } }}>x</button>\n}\n";
    // An `else` is part of its `if`.
    head_in_an_else_names_the_if:
        "an `if`", "page P(boolean b) {\n  if (b) {\n  } else {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_if_value_names_the_if:
        "an `if`",
        "page P(boolean b) {\n  number n = if (b) { head { title: \"No\" }\n    1 } else 2\n}\n";
    head_in_a_markup_for_names_the_for:
        "a `for`",
        "page P(List<number> xs) {\n  <ul>@for (number x of xs; key x) { head { title: \"No\" } }</ul>\n}\n";
    head_in_a_markup_match_arm_names_the_arm:
        "a `match` arm",
        "page P(Status s) {\n  <div>@match (s) { _ => { head { title: \"No\" } } }</div>\n}\n";
    // A boundary's fallback is inside `<Boundary>`'s markup.
    head_in_a_catch_names_markup:
        "markup",
        "page P() {\n  <Boundary>@catch (err, ctx) { head { title: \"No\" } }</Boundary>\n}\n";
}

#[test]
fn head_in_an_insertion_block_is_one_error_naming_markup() {
    // One mistake, one message: the head is misplaced, and S033 names markup as its holder
    // (The body, rule 2's errors); an S031 for the same `head` would be a second message for it.
    let input = "page P() {\n  <div>@{ head { title: \"No\" } }</div>\n}\n";
    assert_parse(
        "head_in_an_insertion_block",
        Entry::File,
        input,
        &[head_inside(input, "markup")],
    );
}

#[test]
fn head_first_in_a_page_or_a_layout_is_accepted() {
    assert_parse(
        "head_first_in_a_page",
        Entry::File,
        "page P() {\n  head { title: \"ok\" }\n  <p>x</p>\n}\n",
        &[],
    );
    assert_parse(
        "head_first_in_a_layout",
        Entry::File,
        "layout L() {\n  head { title: \"ok\" }\n  <main>@{children}</main>\n}\n",
        &[],
    );
}

#[test]
fn head_below_markup_is_one_error_and_a_second_head_another() {
    let input = "page P() {\n  <p>x</p>\n  head { title: \"A\" }\n  head { title: \"B\" }\n}\n";
    assert_parse(
        "head_below_markup_and_a_second_head",
        Entry::File,
        input,
        &[
            diag(
                Code::S027,
                at(input, "head", 0),
                "head",
                "head must come first in a page's or a layout's body, and here something stands above it",
                "Move head { … } to the top of the body.",
            ),
            diag(
                Code::S029,
                at(input, "head", 1),
                "head",
                "a page or layout can have only one `head` block",
                "Merge the entries into a single `head { ... }` block at the top of the body.",
            ),
        ],
    );
}

/// "With two `style` blocks the first is the error, and the last one is right: a body has one, at
/// its end" (The body, rule 2's errors).
#[test]
fn of_two_style_blocks_only_the_first_is_an_error() {
    let input = concat!(
        "component Card() {\n",
        "  <p>hi</p>\n",
        "  style { p { color: red } }\n",
        "  style { p { color: blue } }\n",
        "}\n",
    );
    assert_parse(
        "two_style_blocks",
        Entry::File,
        input,
        &[diag(
            Code::S028,
            at(input, "style", 0),
            "style",
            "style must come last in a body, and here something stands below it",
            "Move style { … } to the end of the body, and keep one style block per body.",
        )],
    );
}

/// A `style` anywhere but directly in a component's, a page's or a layout's body is one error
/// naming what holds it (The body, rule 2's errors).
macro_rules! style_inside {
    ($($name:ident: $input:expr, $holder:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::File,
                input,
                &[diag(
                    Code::S036,
                    at(input, "style", 0),
                    "style",
                    &format!(
                        "style can only stand at the end of a component's, a page's or a layout's body, and this one is inside {}",
                        $holder
                    ),
                    "Move style { … } to the end of a component's, a page's or a layout's body.",
                )],
            );
        }
    )*};
}

style_inside! {
    style_in_a_function_names_the_function:
        "function void f() {\n  style { .a { color: red; } }\n}\n", "a function";
    style_in_a_body_function_names_the_function:
        "component C() {\n  function void f() {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n",
        "a function";
    style_in_an_if_names_the_if:
        "component C(boolean a) {\n  if (a) {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n",
        "an `if`";
    style_in_a_for_names_the_for:
        "component C(List<number> xs) {\n  for (number x of xs) {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n",
        "a `for`";
    style_in_a_store_names_the_store:
        "store S {\n  mut number n = 0\n  style { .a { color: red; } }\n}\n", "a store";
    style_in_a_handlers_lambda_names_a_function:
        "page P() {\n  <button on:click=@{() => { style { .a { color: red; } } }}>x</button>\n}\n",
        "a function";
    style_in_an_else_names_the_if:
        "page P(boolean b) {\n  if (b) {\n  } else {\n    style { .a { color: red; } }\n  }\n}\n",
        "an `if`";
    style_in_an_if_value_names_the_if:
        "page P(boolean b) {\n  number n = if (b) { style { .a { color: red; } }\n    1 } else 2\n}\n",
        "an `if`";
    style_in_a_markup_for_names_the_for:
        "page P(List<number> xs) {\n  <ul>@for (number x of xs; key x) { style { .a { color: red; } } }</ul>\n}\n",
        "a `for`";
    style_in_a_markup_match_arm_names_the_arm:
        "page P(Status s) {\n  <div>@match (s) { _ => { style { .a { color: red; } } } }</div>\n}\n",
        "a `match` arm";
    style_in_a_catch_names_markup:
        "page P() {\n  <Boundary>@catch (err, ctx) { style { .a { color: red; } } }</Boundary>\n}\n",
        "markup";
}

#[test]
fn style_last_in_a_page_and_in_a_layout_is_accepted() {
    assert_parse(
        "style_last_in_a_page",
        Entry::File,
        "page P() {\n  head { title: \"ok\" }\n  <p>x</p>\n  style { p { margin: 0 } }\n}\n",
        &[],
    );
    assert_parse(
        "style_last_in_a_layout",
        Entry::File,
        "layout L() {\n  head { title: \"ok\" }\n  <main>@{children}</main>\n  style { main { margin: 0 } }\n}\n",
        &[],
    );
}

#[test]
fn in_a_layout_a_late_head_a_second_head_and_an_early_style_are_one_error_each() {
    let input = concat!(
        "layout L() {\n",
        "  style { main { margin: 0 } }\n",
        "  <main>@{children}</main>\n",
        "  head { title: \"A\" }\n",
        "  head { title: \"B\" }\n",
        "}\n",
    );
    assert_parse(
        "layout_late_head_second_head_early_style",
        Entry::File,
        input,
        &[
            diag(
                Code::S028,
                at(input, "style", 0),
                "style",
                "style must come last in a body, and here something stands below it",
                "Move style { … } to the end of the body, and keep one style block per body.",
            ),
            diag(
                Code::S027,
                at(input, "head", 0),
                "head",
                "head must come first in a page's or a layout's body, and here something stands above it",
                "Move head { … } to the top of the body.",
            ),
            diag(
                Code::S029,
                at(input, "head", 1),
                "head",
                "a page or layout can have only one `head` block",
                "Merge the entries into a single `head { ... }` block at the top of the body.",
            ),
        ],
    );
}
