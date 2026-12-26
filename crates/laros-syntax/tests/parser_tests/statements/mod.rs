//! Statements: missing required values, a test's `mock` targets, `@` keywords written in code,
//! declarations with no starting value, those only a file's top level holds, statements as other
//! languages write them, and words at a body's top level.

use std::collections::BTreeSet;

use laros_diagnostics::{
    Message,
    messages::{S085, S194},
};

use crate::{Diag, at, diag};

mod after_the_response;
mod as_in_other_languages;
pub(crate) mod at_keywords_in_code;
mod bodies_without_their_brace;
mod borrowed_words;
mod braces_below_a_borrowed_statement;
mod broken_headers_of_loops;
mod calls_that_hold_text;
mod cleanup_out_of_place;
mod colon_equals_for_an_equals_sign;
mod conditions_in_the_advice;
mod conditions_of_other_languages;
mod conditions_over_comments_and_strings;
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
mod exports_above_a_declaration;
mod headers_put_together_from_parts;
mod headers_that_hold_elements;
pub(crate) mod headers_that_hold_strings;
mod headers_with_operators_of_other_languages;
mod headers_without_their_parentheses;
mod items_with_no_comma_between_lines;
mod lines_below_a_field;
mod lines_that_cannot_start_a_statement;
mod lines_that_continue;
mod lines_that_end;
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

/// The error right behind `header`, whose statement starts with `word` and has a block without braces.
pub(crate) fn no_braces(input: &str, header: &str, word: &str) -> Diag {
    let example = match word {
        "if" => "if (count > 1) { log.info(\"many\") }",
        "else" => "else { log.info(\"one\") }",
        "for" => "for (Todo todo of todos) { log.info(\"todo\", title: todo.title) }",
        "while" => "while (count > 1) { count -= 1 }",
        "after" => "after(3s) { count = 0 }",
        "every" => "every(5s) { count += 1 }",
        "everyFrame" => "everyFrame (Duration step) { time += step }",
        _ => panic!("no block follows {word:?}"),
    };
    let behind = at(input, header, 0).end;
    diag(
        S194::BracesAroundABlock { word, example },
        behind..behind,
        "",
    )
}

/// [`no_braces`] where the block is `body`, the rest of the header's line: the quick fix writes them.
pub(crate) fn no_braces_around(input: &str, header: &str, word: &str, body: &str) -> Diag {
    let error = no_braces(input, header, word);
    let start = error.at.end + at(&input[error.at.end..], body, 0).start;
    error.safe_over(start..start + body.len(), &format!("{{ {body} }}"))
}

/// The error over the whole `header` behind `word`, which starts at `start` and has no parentheses. The quick
/// fix writes them.
pub(crate) fn without_parentheses(start: usize, word: &str, header: &str) -> Diag {
    let message = match word.trim_start_matches('@') {
        "match" => Message::from(S194::ParenthesesAroundAValue { word }),
        _ => Message::from(S194::ParenthesesAroundATest { word }),
    };
    diag(message, start..start + header.len(), header).safe(&format!("({header})"))
}

/// The error over the whole `header` behind `word`, which starts at `start` and has parentheses around a part
/// of it alone. The quick fix writes the second pair.
pub(crate) fn partly_in_parentheses(start: usize, word: &str, header: &str) -> Diag {
    let message = match word.trim_start_matches('@') {
        "match" => Message::from(S194::ParenthesesAroundAValue { word }),
        _ => Message::from(S194::PartlyInParentheses { word }),
    };
    diag(message, start..start + header.len(), header).safe(&format!("({header})"))
}

/// The error at the name of `declared`, a variable of a body as far as that name, which ends at byte `end`.
/// `value` is the empty one of its type, if it has one: the quick fix writes it, which is a guess.
///
/// The advice has a line about `mut` where the variable has no word like it yet, and one about a type with a
/// `?` where its type has none (Language specification → Declarations → Values).
pub(crate) fn no_value(end: usize, declared: &str, value: Option<&str>) -> Diag {
    let (before, name) = declared.rsplit_once(' ').expect("a type and a name");
    let example = format!("{declared} = {}", value.unwrap_or("…"));
    let words = ["mut ", "derived ", "source ", "url ", "local ", "mount "];
    let has_word = words.iter().any(|word| declared.starts_with(word));
    let message: Message = match (has_word, before.ends_with('?')) {
        (false, false) => S085::Plain { name, example }.into(),
        (true, false) => S085::Mut { name, example }.into(),
        (false, true) => S085::Nullable { name, example }.into(),
        (true, true) => S085::MutAndNullable { name, example }.into(),
    };
    let error = diag(message, end - name.len()..end, name);
    match value {
        Some(value) => error.not_safe_over(end..end, &format!(" = {value}")),
        None => error,
    }
}

/// Those of the errors `found` in `input`, in the order of their places, that people see where no error
/// stands in the text of another: the first of each line (docs/errors.md → One error for a line).
fn first_of_each_line(input: &str, found: &[Diag]) -> Vec<Diag> {
    let mut lines = BTreeSet::new();
    let is_first = |error: &&Diag| lines.insert(input[..error.at.start].matches('\n').count());
    found.iter().filter(is_first).cloned().collect()
}
