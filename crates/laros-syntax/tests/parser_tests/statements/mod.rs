//! Statements: missing required values, a test's `mock` targets, `@` keywords written in code,
//! declarations with no starting value, those only a file's top level holds, statements as other
//! languages write them, and words at a body's top level.

use std::collections::BTreeSet;

use crate::Diag;

mod after_the_response;
mod as_in_other_languages;
mod at_keywords_in_code;
mod bodies_without_their_brace;
mod borrowed_words;
mod braces_below_a_borrowed_statement;
mod calls_that_hold_text;
mod cleanup_out_of_place;
mod colon_equals_for_an_equals_sign;
mod conditions_in_the_advice;
mod conditions_of_other_languages;
mod conditions_over_comments_and_strings;
mod conditions_that_mean_the_same;
mod conditions_with_braces_in_them;
mod conditions_with_in;
mod conditions_with_in_beside_other_operators;
mod correct_elses_with_parentheses;
mod declarations_as_in_typescript;
mod declarations_in_a_body;
pub(crate) mod declarations_in_a_condition;
mod declarations_still_being_typed;
mod effects_written_as_lambdas;
mod elif_before_a_part_in_parentheses;
mod else_if_without_its_if;
mod else_without_if;
mod empty_conditions_of_other_languages;
mod exports_above_a_declaration;
mod foreign_loops;
mod headers_put_together_from_parts;
mod headers_that_count;
mod headers_that_hold_elements;
pub(crate) mod headers_that_hold_strings;
mod headers_with_operators_of_other_languages;
mod headers_without_their_parentheses;
mod items_with_no_comma_between_lines;
mod lines_below_a_field;
mod lines_that_cannot_start_a_statement;
mod lines_that_continue;
mod lines_that_end;
pub(crate) mod loops_of_other_languages;
mod loops_over_pairs;
mod loops_still_being_typed;
mod loops_that_count;
mod loops_with_their_item_in_parentheses;
mod loops_without_the_semicolon_before_their_key;
mod members_missing_at_a_lines_end;
mod missing_values;
mod misspelled_at_keywords_in_code;
mod misspelled_else;
mod misspelled_keywords;
mod misspelled_keywords_in_a_value;
mod misspelled_keywords_in_their_own_place;
mod mock_targets;
mod modifiers_out_of_order;
mod mounts_with_no_value;
mod names_alone_on_a_line;
mod one_line_items;
mod own_blocks_with_parentheses;
mod parts_in_parentheses_above_an_indented_block;
mod record_literals_below_their_type;
mod setup_statements;
mod statements_below_a_match;
mod test_statements_outside_a_test;
mod then_and_delete;
mod thrown_values;
mod top_level_words;
pub(crate) mod values_missing_at_a_lines_end;
mod values_on_the_line_below;
mod words_behind_a_value_on_the_line_below;

/// Those of the errors `found` in `input`, in the order of their places, that people see where no error
/// stands in the text of another: the first of each line (docs/errors.md → One error for a line).
fn first_of_each_line(input: &str, found: &[Diag]) -> Vec<Diag> {
    let mut lines = BTreeSet::new();
    let is_first = |error: &&Diag| lines.insert(input[..error.at.start].matches('\n').count());
    found.iter().filter(is_first).cloned().collect()
}
