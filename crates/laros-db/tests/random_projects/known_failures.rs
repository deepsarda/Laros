//! Inputs that broke a property before, each checked through every stage on its own as the
//! random cases are, so a fix stays fixed whatever the random cases happen to draw.

use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_project;

/// An attribute call cut off at the end of a function body, before its `)`.
#[test]
fn an_attribute_call_cut_off_inside_a_function_body_passes_every_stage() {
    assert_passes(
        &Input::one("lib/a.lr", "function void f() {\n  @deprecated(\"x\"\n"),
        check_project,
    );
}

/// A tag whose name starts with a non-ASCII letter followed by a digit, inside a component:
/// every range its diagnostics name lies on character boundaries, so they're placed and
/// printed.
#[test]
fn a_tag_name_of_a_non_ascii_letter_and_a_digit_is_placed_and_printed() {
    assert_passes(
        &Input::one("components/c.component.lr", "component C() {\n  <é3x>hi\n}"),
        check_project,
    );
}

/// A `"""` string laid out wrong is an error wherever a string can be written, in a pattern too.
#[test]
fn a_multi_line_string_laid_out_wrong_is_printed_wherever_it_stands() {
    for text in [
        "string a = \"\"\"x\"\"\"\n",
        "function number f(string a) {\n  match (a) {\n    \"\"\"x\"\"\" => 1\n    _ => 2\n  }\n}\n",
    ] {
        assert_passes(&Input::one("lib/a.lr", text), check_project);
    }
}

/// A variable made twice in a function. The quick fix that turns the second into a new value for the
/// first replaces all from the line's first word to the name, which are the same one where the type
/// stands behind the name.
#[test]
fn a_variable_made_twice_has_a_place_for_its_quick_fix_wherever_its_type_stands() {
    for [first, second] in [
        ["total: number = 3", "total: number = 4"],
        ["total: number = 3", "total: number"],
        ["total: number = 3", "mut total: number = 4"],
        [
            "total: number = 3",
            "@deprecated(\"x\")\n  total: number = 4",
        ],
        ["number total = 3", "number total = 3"],
    ] {
        let text = format!("function void f() {{\n  {first}\n  {second}\n}}\n");
        assert_passes(&Input::one("lib/a.lr", text), check_project);
    }
}

/// A component's parameter that has only a type, and a tag of it with something that's no attribute. Neither has a name,
/// and every error has a place all the same.
#[test]
fn a_parameter_and_an_attribute_without_names_have_a_place_for_each_error() {
    for (path, text) in [
        ("routes/(app)/todos/page.lr", "age Theme((=>void`\n\t<Theme"),
        (
            "lib/chip.component.lr",
            "component Chip(() => void) { <p>a</p> }\ncomponent B() { <Chip ( /> }\n",
        ),
    ] {
        assert_passes(&Input::one(path, text), check_project);
    }
}

/// A type parameter without a name and a case without one. They counted as two with the same name, and the error about
/// that was at the case, which had no place.
#[test]
fn a_type_parameter_and_a_case_without_names_have_a_place_for_each_error() {
    assert_passes(&Input::one("db/todos.lr", "union<3=@"), check_project);
}

/// A call and a map that are cut off. The checker has an error about the part that was lost, which has no place, and
/// what people see is the syntax error.
#[test]
fn a_call_and_a_map_cut_off_have_a_place_for_each_error_that_people_see() {
    for (path, text) in [
        ("lib/page.lr", "d=redirect("),
        ("lib/todos.server.lr", "meta("),
        ("lib/hash.worker.lr", "boolean c({{true:"),
        ("routes/shop/[id]/page.lr", "e=match({"),
    ] {
        assert_passes(&Input::one(path, text), check_project);
    }
}

/// Links to a page that isn't there, and code that changes state where it can't. The first are found over the whole app
/// and the last by the graph, and each file that shows one has it.
#[test]
fn an_error_that_the_whole_app_or_the_graph_finds_is_one_of_its_file() {
    for (path, text) in [
        ("app.config.lr", "config { redirects { \"/a\": \"/\" } }\n"),
        ("routes/not-found.lr", "page N() { <a href=\"/\"></a> }\n"),
        (
            "lib/example.lr",
            "record MenuItem { Link to }\nList<MenuItem> menu = [MenuItem { to: \"/a\" }, MenuItem { to: \"/b\" }]\n",
        ),
        (
            "lib/a.component.lr",
            "component C() {\n  mut number count = 0\n  effect { count += 1 }\n  <p>@{count}</p>\n}\n",
        ),
    ] {
        assert_passes(&Input::one(path, text), check_project);
    }
}
