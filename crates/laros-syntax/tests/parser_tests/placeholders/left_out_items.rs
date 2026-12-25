//! A placeholder in the place of an item that isn't a value (a declaration, a field, a case, an
//! arm, a parameter, an entry) is a token of the list's own node, with no node of its own. A
//! file's parse says once, at the placeholder, which item it expects.

use super::InAFile::{Expected, TopLevel, Value};
use super::assert_left_out;

#[test]
fn a_declaration_before_between_and_after_others() {
    assert_left_out(
        "placeholder_declarations",
        concat!(
            "...\n",
            "\n",
            "record A { string id }\n",
            "...\n",
            "function void f() {}; ...\n",
        ),
        &[TopLevel; 3],
    );
}

#[test]
fn a_field_of_a_record_and_of_a_collection() {
    assert_left_out(
        "placeholder_fields",
        concat!(
            "record A {\n",
            "  string id\n",
            "  ...\n",
            "  number n\n",
            "}\n",
            "record B { string id; ...; number n }\n",
            "record C { ... }\n",
            "collection Post from \"content/*.md\" {\n",
            "  string title\n",
            "  ...\n",
            "}\n",
        ),
        &[Expected("a field"); 4],
    );
}

#[test]
fn a_case_of_a_union() {
    assert_left_out(
        "placeholder_union_cases",
        concat!(
            "union Shape = Circle(number r) | ... | Square\n",
            "union Size = Small | ...\n",
            "union Color = ...\n",
        ),
        &[Expected("a union member"); 3],
    );
}

#[test]
fn a_function_of_an_interface_and_of_an_impl() {
    assert_left_out(
        "placeholder_functions",
        concat!(
            "interface Named {\n",
            "  function string name()\n",
            "  ...\n",
            "}\n",
            "impl Named for User {\n",
            "  ...\n",
            "  function string name() { ... }\n",
            "}\n",
            "impl Named for Team { ... }\n",
        ),
        &[
            Expected("a function signature"),
            Expected("a function"),
            Value,
            Expected("a function"),
        ],
    );
}

#[test]
fn an_arm_of_a_match_and_an_arms_value() {
    assert_left_out(
        "placeholder_match_arms",
        concat!(
            "function number f(Shape s) {\n",
            "  return match (s) {\n",
            "    Circle(r) => r\n",
            "    ...\n",
            "    Square => ...\n",
            "    ...\n",
            "  }\n",
            "}\n",
        ),
        &[Expected("a pattern"), Value, Expected("a pattern")],
    );
}

#[test]
fn a_parameter_of_a_function_a_component_and_a_union_case() {
    assert_left_out(
        "placeholder_parameters",
        concat!(
            "function void f(..., number b,\n  ...) {}\n",
            "component C(...) { <p>a</p> }\n",
            "union Shape = Circle(...)\n",
        ),
        &[Expected("a type"); 4],
    );
}

#[test]
fn an_entry_of_config_at_every_level() {
    assert_left_out(
        "placeholder_config_entries",
        concat!(
            "config {\n",
            "  ...\n",
            "  env {\n",
            "    string a\n",
            "    ...\n",
            "  }\n",
            "  db { ... }\n",
            "}\n",
        ),
        &[
            Expected("a config setting's name"),
            Expected("a type"),
            Expected("a config setting's name"),
        ],
    );
}

#[test]
fn an_entry_of_tokens_at_every_level() {
    assert_left_out(
        "placeholder_token_entries",
        concat!(
            "tokens {\n",
            "  ...\n",
            "  color {\n",
            "    ink: \"#111\"\n",
            "    ...\n",
            "  }\n",
            "}\n",
        ),
        &[Expected("a name"); 2],
    );
}

#[test]
fn a_field_of_a_record_value() {
    assert_left_out(
        "placeholder_record_value_fields",
        concat!(
            "User u = User { name: \"Asha\", ... }\n",
            "User v = User { ... }\n",
        ),
        &[Expected("a name"); 2],
    );
}
