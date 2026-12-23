//! A `@{ }` block holds constants and then its value (`Insertion = "@{" {ConstDecl end}
//! Expression "}"`, Language specification → Markup → Attributes): each other declaration is one
//! error spanning it (Markup → Inserting values), and its value may be any expression, an `if` or a
//! `match` included.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// S031's one fix, for a `mut`, an assignment or a loop alike, word for word as the spec prints
/// it (Language specification → Markup → Inserting values, the error for `count += 1`).
const IN_A_HANDLER: &str = "Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}.";

fn not_a_constant(input: &str, decl: &str) -> Diag {
    diag(
        Code::S031,
        at(input, decl, 0),
        decl,
        &format!(
            "a @{{ }} block holds constants and then its value, so `{decl}` can't stand here. Code inside markup can't change variables"
        ),
        IN_A_HANDLER,
    )
}

macro_rules! rejected_declaration {
    ($($name:ident: $decl:literal, $value:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = format!("<h1>@{{ {}; {} }}</h1>", $decl, $value);
            assert_parse(
                stringify!($name),
                Entry::Content,
                &input,
                &[not_a_constant(&input, $decl)],
            );
        }
    )*};
}

rejected_declaration! {
    a_mut_declaration_is_one_error_spanning_it: "mut number x = 1", "x";
    a_url_mut_declaration_is_one_error_spanning_it: "url mut string q = \"\"", "q";
    a_local_mut_declaration_is_one_error_spanning_it: "local mut string s = \"\"", "s";
    a_derived_declaration_is_one_error_spanning_it: "derived number x = 1", "x";
    an_attributed_mut_declaration_is_one_error_spanning_it: "@allow(x) mut number y = 1", "y";
    // The same one message for an assignment and a loop (Markup → Inserting values).
    an_assignment_is_one_error_spanning_it: "x = 1", "x";
    a_while_loop_is_one_error_spanning_it: "while (true) {}", "1";
    a_for_loop_is_one_error_spanning_it: "for (number n of ns) {}", "1";
}

#[test]
fn constants_named_with_contextual_words_are_accepted() {
    assert_parse(
        "insertion_constants_with_contextual_names",
        Entry::Content,
        "<h1>@{ string url = \"/home\"; string local = \"a\"; url }</h1>",
        &[],
    );
}

#[test]
fn an_assignment_in_an_insertion_is_one_error_spanning_it() {
    let input = "<h1>About @{count += 1}</h1>";
    assert_parse(
        "insertion_assignment",
        Entry::Content,
        input,
        &[not_a_constant(input, "count += 1")],
    );
}

#[test]
fn an_if_is_an_insertions_value() {
    let checked = assert_parse(
        "insertion_if_value",
        Entry::Content,
        "<p>@{ if (c) \"a\" else \"b\" }</p>\n",
        &[],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 1);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_STMT), 0);
}

#[test]
fn a_match_over_lines_is_an_insertions_value() {
    let checked = assert_parse(
        "insertion_match_value",
        Entry::Content,
        "<p>@{ match (x) { A => 1\n B => 2 } }</p>\n",
        &[],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::MATCH_ARM), 2);
}

#[test]
fn a_constant_then_an_if_on_the_next_line_is_an_insertion() {
    let checked = assert_parse(
        "insertion_constant_then_if",
        Entry::Content,
        "<p>@{ string s = \"a\"\n if (c) s else \"b\" }</p>\n",
        &[],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::IF_EXPR), 1);
}

#[test]
fn an_insertion_where_code_is_already_written_is_one_error() {
    let input = "x = @{ if (c) 1 else 2 }\n";
    assert_parse(
        "insertion_in_code_with_if",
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
fn style_in_an_insertion_is_one_error_naming_markup() {
    let input = "page P() {\n  <div>@{ style { .a { color: red; } } }</div>\n}\n";
    assert_parse(
        "style_in_an_insertion_block",
        Entry::File,
        input,
        &[diag(
            Code::S036,
            at(input, "style", 0),
            "style",
            "style can only stand at the end of a component's, a page's or a layout's body, and this one is inside markup",
            "Move style { … } to the end of a component's, a page's or a layout's body.",
        )],
    );
}

#[test]
fn two_values_on_an_insertions_line_are_only_the_line_error() {
    let input = "<p>@{ x y }</p>\n";
    assert_parse(
        "insertion_two_values_on_a_line",
        Entry::Content,
        input,
        &[diag(
            Code::S067,
            at(input, "y", 0),
            "y",
            "`y` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
            "Put `y` on a line of its own, or write `;` before it.",
        )],
    );
}

#[test]
fn a_value_on_its_own_line_before_the_last_is_not_a_constant() {
    let input = "<p>@{ x\n y }</p>\n";
    assert_parse(
        "insertion_value_before_the_last",
        Entry::Content,
        input,
        &[diag(
            Code::S092,
            at(input, "x", 0),
            "x",
            "a @{ } block holds constants and then its value, so `x` can't stand here",
            "Leave only constants in the block, then the value it inserts.",
        )],
    );
}

/// The examples of the spec that hold an `if` inside `@{ }` parse with no error.
#[test]
fn the_specs_if_insertions_parse_clean() {
    for (name, input) in [
        (
            // Guide → Pages → State and stores → Derived values.
            "spec_derived_values_counter",
            concat!(
                "component Counter() {\n",
                "  mut number count = 0\n",
                "  derived boolean even = count % 2 == 0\n",
                "  <button on:click=@{() => count += 1}>\n",
                "    @{count} is @{if (even) \"even\" else \"odd\"}\n",
                "  </button>\n",
                "}\n",
            ),
        ),
        (
            // API reference → 13.1 Going somewhere → `uses Location`.
            "spec_nav_link",
            concat!(
                "component NavLink(Link href, string label) uses Location {\n",
                "  <a href=@{href} aria-current=@{if (Location.path == href.text) \"page\" else null}>@{label}</a>\n",
                "}\n",
            ),
        ),
        (
            // API reference → 4.2 `Password`, in a component's body.
            "spec_password_inputs",
            concat!(
                "component SignIn(boolean show) {\n",
                "  <input type=@{if (show) \"text\" else \"password\"} field=@{form.password} autocomplete=\"current-password\" />\n",
                "  <input inputmode=\"numeric\" autocomplete=\"one-time-code\" field=@{form.code} />\n",
                "}\n",
            ),
        ),
    ] {
        assert_parse(name, Entry::File, input, &[]);
    }
}
