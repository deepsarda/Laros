//! Error recovery: what is never closed, recovery that never reads a string's contents as
//! code, and the second, indentation-guided parse.

mod addresses_that_stand_alone;
mod brackets_lost_or_left_over;
mod brackets_open_before_a_blocks_brace;
mod broken_input_parses_losslessly;
mod broken_text_in_skipped_text;
mod closed_comments_beside_a_mistake;
mod closers_of_the_wrong_kind;
mod comments_before_an_element_in_skipped_code;
mod comments_of_javascript_in_every_place;
mod comments_open_in_a_hole;
mod comments_opened_in_a_strings_hole;
mod comments_right_after_a_colon;
mod comments_with_no_end_of_their_own;
mod cut_short_closing_tags;
mod declared_names_with_other_letters;
mod elements_in_skipped_code;
mod errors_in_text_order;
mod extra_closers;
mod extra_closers_before_an_operator;
mod holes_in_code_read_ahead;
mod holes_left_open_before_a_quote;
mod holes_open_above_a_bracket;
mod holes_over_a_line;
mod imports_in_a_body;
mod indentation;
mod junk_runs;
mod lists_cut_off_by_a_semicolon;
mod matches_left_open;
mod mistakes_in_a_hole_closed_later;
mod no_broken_line_is_silent;
mod one_error_per_broken_run;
mod open_strings_above_whole_lines;
mod open_strings_before_an_else;
mod open_strings_below_an_opening;
mod open_strings_in_brackets;
mod open_strings_in_headers;
mod recorded_texts;
mod slips_in_a_header;
mod stray_closers;
mod string_holes;
mod strings;
mod text_in_the_wrong_place;
mod text_still_being_typed;
mod text_with_values_in_the_wrong_place;
mod types_and_names_in_every_place;
mod unclosed;
mod unclosed_comments;

use std::cmp::Reverse;
use std::iter;
use std::ops::Range;

use laros_diagnostics::messages::S024;

use crate::{Checked, Diag, Entry, assert_parse, at, diag};

/// The error over `line`, text for the page that stands where code goes, with the quick fix that puts it in
/// a `<p>`.
pub(crate) fn text_in_code(input: &str, line: &str) -> Diag {
    text_with_no_fix(input, line).not_safe(&format!("<p>{line}</p>"))
}

/// The same for a line that a `<p>` can't hold as it's written, which gets no quick fix.
pub(crate) fn text_with_no_fix(input: &str, line: &str) -> Diag {
    diag(S024 {}, at(input, line, 0), line)
}

/// The error over `text`, which stands behind an element on its line. The quick fix puts all of `line` in
/// the `<p>`, the element too.
pub(crate) fn text_behind_an_element(input: &str, line: &str, text: &str) -> Diag {
    assert!(line.ends_with(text));
    text_with_no_fix(input, text).not_safe_over(at(input, line, 0), &format!("<p>{line}</p>"))
}

/// Where something is marked that's missing before the `nth` `next` of `input`: "right behind the last
/// token before it, on that token's line" (docs/errors.md → What an error looks like). Here that's the
/// line of `next` too.
pub(crate) fn behind_the_token_before(input: &str, next: &str, nth: usize) -> Range<usize> {
    let end = input[..at(input, next, nth).start]
        .trim_end_matches(' ')
        .len();
    assert!(
        !input[..end].ends_with('\n'),
        "{next:?} starts its line in {input:?}"
    );
    end..end
}

/// Every mistake found in the text of `checked`, the ones that another on its line hides too, in the
/// order of [`in_text_order`]. What only [repeats](laros_diagnostics::Diagnostic::repeats) one of them
/// is no mistake of its own.
pub(crate) fn mistakes(checked: &Checked) -> Vec<Diag> {
    let repeats = checked.parse.errors().iter().map(|error| error.repeats);
    // The validator's come after the parser's, and repeat none.
    let repeats = repeats.chain(iter::repeat(false));
    let own = checked
        .found
        .iter()
        .zip(repeats)
        .filter(|(_, repeats)| !repeats);
    in_text_order(own.map(|(error, _)| error.clone()).collect())
}

/// `errors` by where they start. Of two that start at the same place, what's missing there comes before
/// what follows it, and a longer text before a shorter one in it.
fn in_text_order(mut errors: Vec<Diag>) -> Vec<Diag> {
    errors.sort_by_key(|error| (error.at.start, !error.at.is_empty(), Reverse(error.at.end)));
    errors
}

/// [`assert_parse`] of an `input` with several mistakes on one line, which are `errors`: the line shows
/// the first (docs/errors.md → One error for a line), and all of them are found.
#[track_caller]
pub(crate) fn assert_the_first_is_shown(
    name: &str,
    entry: Entry,
    input: &str,
    errors: &[Diag],
) -> Checked {
    let checked = assert_parse(name, entry, input, &errors[..1]);
    assert_eq!(mistakes(&checked), errors, "all mistakes in {input:?}");
    checked
}

/// Of the `errors` in `input`, those that people see: a line shows one, the first [`in_text_order`], and
/// "an error over several lines also stands for the errors inside it" (docs/errors.md → One error for a
/// line).
pub(crate) fn one_for_each_line(input: &str, errors: Vec<Diag>) -> Vec<Diag> {
    let line = |error: &Diag| input[..error.at.start].matches('\n').count();
    let mut shown: Vec<Diag> = Vec::new();
    for error in in_text_order(errors) {
        let is_told =
            |before: &Diag| line(before) == line(&error) || error.at.start < before.at.end;
        if !shown.iter().any(is_told) {
            shown.push(error);
        }
    }
    shown
}
