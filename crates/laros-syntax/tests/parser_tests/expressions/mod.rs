//! Expressions: precedence, the nullish mix, refused JavaScript operators, words and operators of
//! other languages, contextual names, literals, rates, units apart from their number or in words,
//! timers, a map or a block where either may follow, an `if` after an arm's `=>`, a `match`'s
//! patterns and what stands between its arms, what stands after an `is`, a lambda's parameters and its
//! arrow, type arguments at a statement's start or after a value, a `!`, a `?.[` and a `?.(` after a
//! value, statements, names and conditions where a value goes, advice that repeats a value, and arms,
//! lambdas and values in brackets that aren't whole yet, and the marks of a comment in a string.

mod addresses_without_their_quotes;
mod advice_that_keeps_the_meaning;
mod arms_of_other_languages;
mod arms_of_several_lines;
mod arrows_before_a_members_name;
mod assignments_and_declarations_as_an_arm;
mod assignments_of_javascript_with_the_codes_own_names;
mod assignments_of_mistaken_values_in_braces;
mod assignments_through_a_question_dot;
mod assignments_to_what_cant_be_assigned;
mod async_before_a_lambda;
mod bitwise_operators_in_chains_and_comparisons;
mod case_patterns;
mod colon_equals_in_a_values_place;
mod commas_between_cases;
mod comment_marks_in_strings;
mod computed_keys_with_a_comma;
mod computed_map_keys;
mod conditions_between_their_values;
mod conditions_on_an_arm;
mod contextual_names;
mod correct_lookalikes;
mod correct_operators_like_those_of_javascript;
mod correct_strings_behind_a_value;
mod correct_strings_with_holes;
mod correct_values_in_every_place;
mod counts_in_a_values_braces;
mod counts_whose_value_is_used;
mod dollar_signs_behind_a_backslash;
mod equals_signs_after_a_value;
mod forms_of_other_languages;
mod function_types_in_patterns;
mod functions_where_a_value_goes;
mod if_after_an_arms_arrow;
mod if_value_needs_else;
mod if_values_over_lines;
mod if_values_right_after_the_condition;
mod ifs_with_something_behind;
mod indexes_with_nothing_in_them;
mod is_with_a_name_or_fields;
mod is_with_alternatives;
mod lambda_parameters;
mod lambdas_with_a_result_type;
mod lambdas_with_a_thin_arrow;
mod lambdas_without_an_arrow;
mod laros_operators_in_advice;
mod literals;
mod map_keys_in_brackets;
mod map_or_block;
mod maps_written_as_json;
mod match_arm_separators;
mod match_arms_still_being_typed;
mod match_without_its_brace;
mod misplaced_type_arguments;
mod mistaken_operators_in_the_advice_for_others;
mod names_alone_on_lines;
mod names_joined_by_two_colons;
mod names_that_stand_for_their_fields;
mod new_before_a_class;
mod nullish_mixing;
mod numbers_apart_from_their_unit;
mod operators_of_javascript_with_the_codes_own_names;
mod operators_of_other_languages_in_every_place;
mod operators_with_no_right_side;
mod operators_with_nothing_after_them;
mod optional_indexes_and_calls;
mod patterns_with_commas;
mod python_code_in_a_strings_holes;
mod question_marks_after_a_blank;
mod rates;
mod rates_in_words;
mod refused_operators;
mod signs_before_a_missing_value;
mod statements_in_a_values_braces;
mod statements_in_an_arguments_braces;
mod statements_of_other_languages_in_braces;
mod strings_in_backticks_behind_a_value;
mod strings_in_backticks_over_lines;
mod strings_that_take_no_value;
mod ternaries_after_a_type_test;
mod ternaries_of_markup;
mod ternary_or_call;
mod timers;
mod trees_of_signs_of_other_languages;
mod type_args_at_statement_start;
mod typed_names_before_an_arrow;
mod types_missing_after_is;
mod units_apart_or_in_words;
mod values_after_is;
mod values_in_brackets_still_being_typed;
mod values_missing_above_the_next_entry;
mod values_that_go_on_after_a_brace;
mod values_that_may_be_missing;
mod values_with_a_bang_after_them;
mod what_a_case_holds;
mod words_of_other_languages;
mod words_of_other_languages_in_advice;
mod words_of_other_languages_together;

use std::cmp::Reverse;

use laros_diagnostics::{NoteId, messages::S020, words::Place};

use crate::{Diag, diag, of_word};

/// The error of a ternary, whose `?` starts at byte `question`.
pub(crate) fn no_ternary(question: usize) -> Diag {
    Diag {
        text: "?".to_owned(),
        ..of_word("? :", Place::Between, question..question + 1)
    }
}

/// The error for `needed`, which is missing right behind the token that ends at byte `end`. What stands
/// there is `found`, in its quotes, or a line break.
fn missing(end: usize, needed: &str, found: &str) -> Diag {
    let message = S020 {
        expected: needed,
        found,
        fix: NoteId::AddHere.with([needed]),
    };
    diag(message, end..end, "")
}

/// Of the `errors` in `input`, the ones that people see: the first that starts on each line, and of two at
/// one place the longer.
fn first_of_each_line(input: &str, mut errors: Vec<Diag>) -> Vec<Diag> {
    errors.sort_by_key(|error| (error.at.start, Reverse(error.at.end)));
    errors.dedup_by_key(|error| input[..error.at.start].matches('\n').count());
    errors
}
