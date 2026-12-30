//! `head` first and only directly in a page's or a layout's body, `style` last and once
//! (Language specification → Declarations → Components, pages and layouts → The body, rule 2
//! and its printed errors).

use laros_diagnostics::messages::{S027, S028, S029};

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// The error of the first `head` of `input`, which goes at the top.
fn misplaced_head(input: &str) -> Diag {
    diag(S027::Misplaced {}, at(input, "head", 0), "head")
}

macro_rules! misplaced_head {
    ($($name:ident: $input:expr;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            assert_errors(Entry::File, input, &[misplaced_head(input)]);
        }
    )*};
}

misplaced_head! {
    head_in_a_store:
        "store Cart {\n  head { title: \"Oops\" }\n}\n";
    head_in_a_function:
        "function void g() {\n  head { title: \"No\" }\n}\n";
    head_in_a_body_function:
        "page P() {\n  function void f() {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_if:
        "page P(boolean b) {\n  if (b) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_markup_if:
        "page P(boolean a) {\n  <div>@if (a) { head { title: \"No\" } }</div>\n}\n";
    head_in_a_for:
        "page P(List<number> xs) {\n  for (number x of xs; key x) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_match_arm:
        "page P(Status s) {\n  match (s) {\n    _ => {\n      head { title: \"No\" }\n    }\n  }\n}\n";
    head_in_a_timer:
        "page P() {\n  after(5s) {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_effect:
        "page P() {\n  effect {\n    head { title: \"No\" }\n  }\n}\n";
    // A lambda is a function.
    head_in_a_lambda:
        "page P() {\n  () => void f = () => {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_a_handlers_lambda:
        "page P() {\n  <button on:click=@{() => { head { title: \"No\" } }}>x</button>\n}\n";
    // An `else` is part of its `if`.
    head_in_an_else:
        "page P(boolean b) {\n  if (b) {\n  } else {\n    head { title: \"No\" }\n  }\n}\n";
    head_in_an_if_value:
        "page P(boolean b) {\n  number n = if (b) { head { title: \"No\" }\n    1 } else 2\n}\n";
    head_in_a_markup_for:
        "page P(List<number> xs) {\n  <ul>@for (number x of xs; key x) { head { title: \"No\" } }</ul>\n}\n";
    head_in_a_markup_match_arm:
        "page P(Status s) {\n  <div>@match (s) { _ => { head { title: \"No\" } } }</div>\n}\n";
    // A boundary's fallback is inside `<Boundary>`'s markup.
    head_in_a_catch:
        "page P() {\n  <Boundary>@catch (err, ctx) { head { title: \"No\" } }</Boundary>\n}\n";
}

/// A component is shown in more than one page, so what it's for goes into theirs.
#[test]
fn head_in_a_component_is_the_pages() {
    for input in [
        "component Card() {\n  head { title: \"Oops\" }\n  <p>hi</p>\n}\n",
        "component Card(boolean a) {\n  if (a) {\n    head { title: \"Oops\" }\n  }\n  <p>hi</p>\n}\n",
    ] {
        let expected = diag(S027::InAComponent {}, at(input, "head", 0), "head");
        assert_errors(Entry::File, input, &[expected]);
    }
}

#[test]
fn head_in_an_insertion_block_is_one_error() {
    // One mistake, one message: the head is misplaced (The body, rule 2's errors). That an `@{ }` can't
    // hold it either would be a second message for it.
    let input = "page P() {\n  <div>@{ head { title: \"No\" } }</div>\n}\n";
    assert_errors(Entry::File, input, &[misplaced_head(input)]);
}

/// As HTML has it, above the `<body>`. A component below has no `head` either, so the answer names a page.
#[test]
fn head_at_the_top_level_of_a_file_belongs_in_the_page() {
    for input in [
        "head { title: \"About us\" }\n\npage About() {\n  <h1>About us</h1>\n}\n",
        "page About() {\n  <h1>About us</h1>\n}\n\nhead {\n  title: \"About us\"\n}\n",
        "import { a } from \"./a\"\nhead {\n  title: \"About us\"\n}\nlayout L() { <main>@{children}</main> }\n",
        "head { title: \"Card\" }\ncomponent Card() { <p>a</p> }\n",
    ] {
        println!("{input}");
        assert_errors(Entry::File, input, &[misplaced_head(input)]);
    }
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
            diag(S027::Misplaced {}, at(input, "head", 0), "head"),
            diag(S029 {}, at(input, "head", 1), "head"),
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
    assert_errors(
        Entry::File,
        input,
        &[diag(S028 {}, at(input, "style", 0), "style")],
    );
}

/// A `style` anywhere but directly in a component's, a page's or a layout's body is one error, the same as
/// that of one above something else (The body, rule 2's errors).
macro_rules! style_inside {
    ($($name:ident: $input:expr;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::File,
                input,
                &[diag(S028 {}, at(input, "style", 0), "style")],
            );
        }
    )*};
}

style_inside! {
    style_in_a_function:
        "function void f() {\n  style { .a { color: red; } }\n}\n";
    style_in_a_body_function:
        "component C() {\n  function void f() {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n";
    style_in_an_if:
        "component C(boolean a) {\n  if (a) {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n";
    style_in_a_for:
        "component C(List<number> xs) {\n  for (number x of xs; key x) {\n    style { .a { color: red; } }\n  }\n  <p>x</p>\n}\n";
    style_in_a_store:
        "store S {\n  mut number n = 0\n  style { .a { color: red; } }\n}\n";
    style_in_a_handlers_lambda:
        "page P() {\n  <button on:click=@{() => { style { .a { color: red; } } }}>x</button>\n}\n";
    style_in_an_else:
        "page P(boolean b) {\n  if (b) {\n  } else {\n    style { .a { color: red; } }\n  }\n}\n";
    style_in_an_if_value:
        "page P(boolean b) {\n  number n = if (b) { style { .a { color: red; } }\n    1 } else 2\n}\n";
    style_in_a_markup_for:
        "page P(List<number> xs) {\n  <ul>@for (number x of xs; key x) { style { .a { color: red; } } }</ul>\n}\n";
    style_in_a_markup_match_arm:
        "page P(Status s) {\n  <div>@match (s) { _ => { style { .a { color: red; } } } }</div>\n}\n";
    style_in_a_catch:
        "page P() {\n  <Boundary>@catch (err, ctx) { style { .a { color: red; } } }</Boundary>\n}\n";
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
    assert_errors(
        Entry::File,
        input,
        &[
            diag(S028 {}, at(input, "style", 0), "style"),
            diag(S027::Misplaced {}, at(input, "head", 0), "head"),
            diag(S029 {}, at(input, "head", 1), "head"),
        ],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_head_style_placement() {
    for (name, entry, input) in [
        (
            "head_in_a_function",
            Entry::File,
            "function void g() {\n  head { title: \"No\" }\n}\n",
        ),
        (
            "head_in_a_markup_for",
            Entry::File,
            concat!(
                "page P(List<number> xs) {\n",
                "  <ul>@for (number x of xs; key x) { head { title: \"No\" } }</ul>\n",
                "}\n"
            ),
        ),
        (
            "style_in_a_function",
            Entry::File,
            "function void f() {\n  style { .a { color: red; } }\n}\n",
        ),
        (
            "style_in_a_store",
            Entry::File,
            concat!(
                "store S {\n",
                "  mut number n = 0\n",
                "  style { .a { color: red; } }\n",
                "}\n"
            ),
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
