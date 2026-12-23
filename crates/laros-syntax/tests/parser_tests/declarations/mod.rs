//! Declarations: what ships later, what a declaration's body may hold, what a page's `head` may
//! hold, and each way a declaration is written wrong.

mod async_and_export_default;
mod complete_declarations;
mod declarations_of_other_languages;
mod functions_without_their_word;
mod head_entries;
mod headers_over_lines;
mod imports_being_typed_in_a_body;
mod imports_that_break_off;
mod imports_with_a_slip;
mod interface_members;
mod later_features;
mod lists_after_export;
mod member_recovery;
mod members;
mod misplaced_prefixes;
mod missing_names;
mod open_strings_in_headers;
mod parameters_with_a_slip;
mod plain_text_strings;
mod repeated_commas;
mod repeated_separators;
mod setup_statements_over_lines;
mod slips_before_a_body;
mod token_values;
mod type_brackets_over_lines;
mod type_imports;
mod types_and_names;
mod types_of_other_languages;
mod unfinished_above_a_declaration;
mod unions_over_lines;
mod unions_with_a_slip;
mod unions_with_no_member;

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
