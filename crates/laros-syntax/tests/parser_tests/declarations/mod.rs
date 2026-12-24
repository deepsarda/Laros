//! Declarations: what ships later, what a declaration's body may hold, what a page's `head` may
//! hold, and each way a declaration is written wrong.

mod a_type_and_a_name_alone;
mod advice_with_many_parts;
mod arrow_functions_with_a_name;
mod async_and_export_default;
mod bases_on_a_line_of_their_own;
mod bodies_without_their_opening_brace;
mod bounds_on_a_line_of_their_own;
mod bounds_on_type_parameters;
mod calls_brought_from_react;
mod calls_from_react_and_node_in_rarer_forms;
mod calls_of_ref_and_derived;
mod class_components_of_react;
mod classes_with_words_before_them;
mod complete_declarations;
mod components_with_an_arrow_body;
mod components_written_as_in_react;
mod config_settings_named_env;
mod constraints_joined_in_one;
mod constraints_of_other_languages;
mod correct_choices_of_what_to_show;
mod correct_unions_with_question_marks;
mod declarations_cut_off_by_a_semicolon;
mod declarations_of_other_languages;
mod declarations_with_no_value;
mod default_values_where_none_goes;
mod defaults_that_are_no_value;
mod early_returns_in_a_body_of_markup;
mod enums_of_other_languages;
mod event_types_of_react;
mod export_default_before_a_foreign_declaration;
mod function_with_a_character_too_many;
mod functions_that_give_a_value_or_null;
mod functions_with_an_arrow_body;
mod functions_without_their_word;
mod head_entries;
mod headers_over_lines;
mod imports_being_typed_in_a_body;
mod imports_that_break_off;
mod imports_with_a_slip;
mod imports_with_another_word_for_from;
mod imports_with_two_forms_at_once;
mod interface_members;
mod interfaces_with_bases;
mod interfaces_with_fields;
mod later_features;
mod lists_after_export;
mod long_code_in_advice;
mod member_recovery;
mod members;
mod misplaced_prefixes;
mod missing_names;
mod modules_brought_in_with_require;
mod new_with_type_arguments;
mod newtypes_with_an_equals_sign;
mod open_strings_in_headers;
mod parameters_of_functions_of_other_languages;
mod parameters_with_a_slip;
mod parts_left_out;
mod plain_text_strings;
mod props_taken_apart;
mod props_typed_by_name;
mod records_as_a_parameters_type;
mod records_with_parameters;
mod repeated_commas;
mod repeated_separators;
mod rest_parameters;
mod results_of_functions_of_other_languages;
mod returns_after_the_response;
mod returns_in_a_body_of_markup;
mod returns_in_a_while_of_a_body;
mod returns_in_blocks_used_as_a_value;
mod returns_over_several_lines;
mod returns_that_choose_by_words_of_other_languages;
mod returns_that_choose_in_parentheses;
mod returns_that_choose_what_to_show;
mod self_among_the_parameters;
mod setup_statements_over_lines;
mod several_declarations_in_one;
mod several_names_after_one_type;
mod several_names_in_something_unfinished;
mod slips_before_a_body;
mod token_numbers;
mod token_values;
mod token_values_on_the_line_below;
mod tuples_with_a_name;
mod type_arguments_left_open;
mod type_arguments_with_no_comma;
mod type_brackets_over_lines;
mod type_imports;
mod type_parameters_of_other_languages;
mod types_after_parts;
mod types_and_names;
mod types_for_any_value;
mod types_of_other_languages;
mod types_that_laros_has_nothing_for;
mod types_told_by_a_value;
mod types_with_a_browsers_type_in_brackets;
mod types_with_brackets_in_brackets;
mod types_written_twice;
mod unfinished_above_a_declaration;
mod union_members_that_may_be_null;
mod unions_at_the_end_of_a_file;
mod unions_of_function_types;
mod unions_of_strings;
mod unions_over_lines;
mod unions_with_a_slip;
mod unions_with_no_equals_sign;
mod unions_with_no_member;
mod values_taken_apart;
mod what_a_choice_shows;
mod words_before_a_declaration;

use laros_diagnostics::Code;

use crate::{Diag, at, diag};

/// The error at `found`, the `nth` time it's written, where `item` goes.
fn missing(input: &str, item: &str, found: &str, nth: usize) -> Diag {
    diag(
        Code::S020,
        at(input, found, nth),
        found,
        &format!("expected {item}, found `{found}`"),
        &format!("Add {item} here."),
    )
}

/// The same at the end of `input`.
fn missing_at_the_end(input: &str, item: &str) -> Diag {
    diag(
        Code::S020,
        input.len()..input.len(),
        "",
        &format!("expected {item}, found end of file"),
        &format!("Add {item} here."),
    )
}
