//! A `@{ }` block holds constants and then its value (`Insertion = "@{" {ConstDecl end}
//! Expression "}"`, Language specification → Markup → Attributes): each other declaration is one
//! error over the whole of it (Markup → Inserting values), and its value may be any expression, an `if` or a
//! `match` included.

use laros_diagnostics::{
    Message,
    messages::{S028, S031, S067},
};

use crate::statements::at_keywords_in_code::no_switch;
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// The error of a `statement` of `input` that no `@{ }` holds, which says `message`.
fn not_a_constant(input: &str, statement: &str, message: impl Into<Message>) -> Diag {
    diag(message, at(input, statement, 0), statement)
}

macro_rules! rejected_declaration {
    ($($name:ident: $decl:literal, $value:literal, $says:ident;)*) => {$(
        #[test]
        fn $name() {
            let input = format!("<h1>@{{ {}; {} }}</h1>", $decl, $value);
            assert_errors(
                Entry::Content,
                &input,
                &[not_a_constant(&input, $decl, S031::$says {})],
            );
        }
    )*};
}

rejected_declaration! {
    a_mut_declaration_is_one_error_spanning_it: "mut number x = 1", "x", Other;
    a_url_mut_declaration_is_one_error_spanning_it: "url mut string q = \"\"", "q", Other;
    a_local_mut_declaration_is_one_error_spanning_it: "local mut string s = \"\"", "s", Other;
    a_derived_declaration_is_one_error_spanning_it: "derived number x = 1", "x", Other;
    an_attributed_mut_declaration_is_one_error_spanning_it: "@allow(x) mut number y = 1", "y", Other;
    // An assignment and a `for` each say what to do instead (Markup → Inserting values).
    an_assignment_is_one_error_spanning_it: "x = 1", "x", Change;
    a_while_loop_is_one_error_spanning_it: "while (true) {}", "1", Other;
    a_for_loop_is_one_error_spanning_it: "for (number n of ns) {}", "1", Loop;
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
    assert_errors(
        Entry::Content,
        input,
        &[not_a_constant(input, "count += 1", S031::Change {})],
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

/// The tag below the constant is code of the insertion, and no element of the page's text.
#[test]
fn a_constant_then_an_element_on_the_next_line_is_an_insertion() {
    assert_parse(
        "insertion_constant_then_element",
        Entry::Content,
        "<p>@{ number n = 1\n  <b>@{n}</b> }</p>\n",
        &[],
    );
}

#[test]
fn an_insertion_where_code_is_already_written_is_one_error() {
    let input = "x = @{ if (c) 1 else 2 }\n";
    assert_errors(
        Entry::Body,
        input,
        &[no_switch(
            input,
            "@{ if (c) 1 else 2 }",
            " if (c) 1 else 2 ",
        )],
    );
}

#[test]
fn style_in_an_insertion_is_one_error() {
    let input = "page P() {\n  <div>@{ style { .a { color: red; } } }</div>\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S028 {}, at(input, "style", 0), "style")],
    );
}

#[test]
fn two_values_on_an_insertions_line_are_only_the_line_error() {
    let input = "<p>@{ x y }</p>\n";
    assert_parse(
        "insertion_two_values_on_a_line",
        Entry::Content,
        input,
        &[diag(S067::TwoThings {}, at(input, "y", 0), "y").not_safe_over(at(input, " ", 1), "\n")],
    );
}

#[test]
fn a_value_on_its_own_line_before_the_last_is_not_a_constant() {
    let input = "<p>@{ x\n y }</p>\n";
    assert_parse(
        "insertion_value_before_the_last",
        Entry::Content,
        input,
        &[not_a_constant(input, "x", S031::Other {})],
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
