//! Statements: missing required values, a test's `mock` targets, `@` keywords written in code,
//! declarations with no starting value, those only a file's top level holds, statements as other
//! languages write them, and words at a body's top level.

mod after_the_response;
mod as_in_other_languages;
mod at_keywords_in_code;
mod bodies_without_their_brace;
mod borrowed_words;
mod cleanup_out_of_place;
mod colon_equals_for_an_equals_sign;
mod conditions_of_other_languages;
mod conditions_with_in;
mod declarations_as_in_typescript;
mod declarations_in_a_body;
pub(crate) mod declarations_in_a_condition;
mod declarations_still_being_typed;
mod else_without_if;
mod exports_above_a_declaration;
mod foreign_loops;
mod headers_that_count;
mod headers_without_their_parentheses;
mod items_with_no_comma_between_lines;
mod lines_below_a_field;
mod lines_that_cannot_start_a_statement;
mod lines_that_continue;
mod lines_that_end;
mod loops_of_other_languages;
mod loops_over_pairs;
mod loops_still_being_typed;
mod loops_that_count;
mod members_missing_at_a_lines_end;
mod missing_values;
mod misspelled_keywords;
mod mock_targets;
mod modifiers_out_of_order;
mod names_alone_on_a_line;
mod one_line_items;
mod record_literals_below_their_type;
mod setup_statements;
mod statements_below_a_match;
mod test_statements_outside_a_test;
mod then_and_delete;
mod top_level_words;
pub(crate) mod values_missing_at_a_lines_end;
mod values_on_the_line_below;
