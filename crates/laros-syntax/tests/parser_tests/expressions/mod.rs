//! Expressions: precedence, the nullish mix, refused JavaScript operators, words and operators of
//! other languages, contextual names, literals, rates, a number apart from its unit, timers, a map
//! or a block where either may follow, an `if` after an arm's `=>`, a `match`'s patterns and what
//! stands between its arms, a lambda's parameters, type arguments at a statement's start or after a
//! value, and arms, lambdas and values in brackets that aren't whole yet.

mod async_before_a_lambda;
mod case_patterns;
mod computed_keys_with_a_comma;
mod computed_map_keys;
mod contextual_names;
mod forms_of_other_languages;
mod if_after_an_arms_arrow;
mod if_value_needs_else;
mod if_values_over_lines;
mod lambda_parameters;
mod lambdas_without_an_arrow;
mod literals;
mod map_or_block;
mod match_arm_separators;
mod match_arms_still_being_typed;
mod misplaced_type_arguments;
mod nullish_mixing;
mod numbers_apart_from_their_unit;
mod rates;
mod refused_operators;
mod ternary_or_call;
mod timers;
mod type_args_at_statement_start;
mod values_in_brackets_still_being_typed;
mod values_that_go_on_after_a_brace;
mod words_of_other_languages;
mod words_of_other_languages_together;
