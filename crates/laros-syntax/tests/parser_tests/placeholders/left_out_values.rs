//! A placeholder where a value goes is that value: a `LITERAL_EXPR` holding the placeholder. A
//! file's parse reads it as a value too, and says once that it isn't Laros.

use super::InAFile::Value;
use super::{assert_left_out, placeholders};
use crate::{Entry, assert_parse, at, check};

#[test]
fn the_value_of_a_declaration_and_of_a_name_set_or_returned() {
    assert_left_out(
        "placeholder_values",
        concat!(
            "number total = ...\n",
            "function number f() {\n",
            "  number a = ...\n",
            "  a = 1 + ...\n",
            "  return ...\n",
            "}\n",
        ),
        &[Value; 4],
    );
}

#[test]
fn a_statement_of_a_functions_and_of_a_components_body() {
    assert_left_out(
        "placeholder_statements",
        concat!(
            "function void f() {\n",
            "  ...\n",
            "  g(); ...; h()\n",
            "  ...\n",
            "}\n",
            "component C() {\n",
            "  ...\n",
            "  <p>a</p>\n",
            "}\n",
        ),
        &[Value; 4],
    );
}

#[test]
fn a_block_that_holds_nothing_else() {
    assert_left_out(
        "placeholder_blocks",
        concat!(
            "function void f() { ... }\n",
            "function void g(List<Todo> todos) {\n",
            "  if (...) {\n    ... } else {\n    ... }\n",
            "  for (Todo t of ...) {\n    ... }\n",
            "}\n",
        ),
        &[Value; 6],
    );
}

#[test]
fn an_argument_of_a_call_and_of_an_attribute() {
    assert_left_out(
        "placeholder_arguments",
        concat!(
            "@reads(...)\n",
            "function void f() {\n",
            "  g(...)\n",
            "  g(..., 1)\n",
            "  g(1, ...)\n",
            "  g(name: ...)\n",
            "}\n",
        ),
        &[Value; 5],
    );
}

#[test]
fn an_item_of_a_list_and_a_value_of_a_map_or_a_record() {
    assert_left_out(
        "placeholder_list_items_and_entry_values",
        concat!(
            "List<number> all = [...]\n",
            "List<number> rest = [1, ...]\n",
            "Map<string, number> ages = { \"Asha\": ... }\n",
            "User u = User { name: ... }\n",
        ),
        &[Value; 4],
    );
}

/// Text that's no code keeps its dots: a string's, and an element's own text.
#[test]
fn a_hole_of_markup_and_never_the_dots_of_its_text() {
    let input = concat!(
        "component C() {\n",
        "  <p class=@{...}\n    title=\"a @{...}\">Loading...\n    @{...} \u{2026}</p>\n",
        "}\n",
        "string s = \"Wait... \u{2026}\"\n",
    );
    // The class's, the title's and the text's hole. The dots at 2 and 4 are text.
    let holes = [0, 1, 3].map(|nth| at(input, "...", nth));
    let example = assert_parse("placeholder_holes", Entry::Example, input, &[]);
    assert_eq!(placeholders(&example.parse), holes);
    assert_eq!(
        check(Entry::File, input).diags,
        holes.map(|at| Value.diag(at, "..."))
    );
}
