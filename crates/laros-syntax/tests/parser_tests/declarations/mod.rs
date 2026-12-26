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
mod question_marks_behind_a_name;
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
mod what_a_type_builds_on;
mod words_before_a_declaration;

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S175},
};

use crate::{Diag, at, diag};

/// The error at `found`, the `nth` time it's written, which stands where `item` goes.
fn missing(input: &str, item: impl Into<Arg>, found: &str, nth: usize) -> Diag {
    let item = item.into();
    diag(
        S020 {
            expected: item.clone(),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([item]),
        },
        at(input, found, nth),
        found,
    )
}

/// The error where `item` is missing before `next`, the `nth` time that's written. It stands "right behind
/// the last token before it, on that token's line", and "never at the next token, which may stand on
/// another line and be right" (docs/errors.md → What an error looks like). So where `next` is on another
/// line, what's found is the line break.
pub(crate) fn missing_before(input: &str, item: impl Into<Arg>, next: &str, nth: usize) -> Diag {
    let start = at(input, next, nth).start;
    let end = end_of_the_token_before(input, start);
    if input[end..start].contains('\n') {
        missing_behind(end, item, NoteId::ALineBreak)
    } else {
        missing_behind(end, item, NoteId::Quoted.with([next]))
    }
}

/// The same behind the last token of `input`.
fn missing_at_the_end(input: &str, item: impl Into<Arg>) -> Diag {
    let end = end_of_the_token_before(input, input.len());
    missing_behind(end, item, NoteId::EndOfFile)
}

/// The error at `end`, the end of the last token before the place of `item`.
fn missing_behind(end: usize, item: impl Into<Arg>, found: impl Into<Arg>) -> Diag {
    let item = item.into();
    diag(
        S020 {
            expected: item.clone(),
            found,
            fix: NoteId::AddHere.with([item]),
        },
        end..end,
        "",
    )
}

/// The end of the last token of `input` that stands before `start`, above any space and comments.
pub(crate) fn end_of_the_token_before(input: &str, start: usize) -> usize {
    let mut before = input[..start].trim_end();
    while before.ends_with("-->") {
        let comment = before.rfind("<!--").expect("the comment's start");
        before = before[..comment].trim_end();
    }
    before.len()
}

/// What a component's advice says of its props taken apart: `header` has a parameter for each, whose types
/// are in `from` where the props have theirs by a name.
fn a_parameter_for_each(header: &str, from: Option<&str>) -> Arg {
    match from {
        Some(ty) => NoteId::WriteAParameterForEachWithTypesFrom.with([header, ty]),
        None => NoteId::WriteAParameterForEach.with([header]),
    }
}

/// The error over an `interface` that only holds fields, which starts at `start`: "a field in one is one
/// error over the declaration" (Language specification → Declarations → Scope).
fn holds_only_fields(start: usize, interface: &str) -> Diag {
    diag(
        S175 {
            fix: NoteId::MakeItARecord,
        },
        start..start + interface.len(),
        interface,
    )
}

/// The error at the first `field` among an interface's functions. `record` is the one for all its fields.
fn field_among_functions(input: &str, field: &str, record: &str) -> Diag {
    diag(
        S175 {
            fix: NoteId::MoveFieldsIntoARecord.with([record]),
        },
        at(input, field, 0),
        field,
    )
}
