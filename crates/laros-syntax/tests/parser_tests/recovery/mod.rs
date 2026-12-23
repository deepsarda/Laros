//! Error recovery: what is never closed, recovery that never reads a string's contents as
//! code, and the second, indentation-guided parse.

mod brackets_lost_or_left_over;
mod broken_input_parses_losslessly;
mod broken_text_in_skipped_text;
mod closers_of_the_wrong_kind;
mod comments_opened_in_a_strings_hole;
mod cut_short_closing_tags;
mod errors_in_text_order;
mod extra_closers;
mod holes_over_a_line;
mod imports_in_a_body;
mod indentation;
mod junk_runs;
mod no_broken_line_is_silent;
mod one_error_per_broken_run;
mod open_strings_above_whole_lines;
mod open_strings_below_an_opening;
mod open_strings_in_brackets;
mod open_strings_in_headers;
mod slips_in_a_header;
mod stray_closers;
mod string_holes;
mod strings;
mod text_in_the_wrong_place;
mod text_still_being_typed;
mod unclosed;
mod unclosed_comments;
