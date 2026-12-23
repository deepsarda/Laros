//! Error recovery: what is never closed, recovery that never reads a string's contents as
//! code, and the second, indentation-guided parse.

mod brackets_lost_or_left_over;
mod brackets_open_before_a_blocks_brace;
mod broken_input_parses_losslessly;
mod broken_text_in_skipped_text;
mod closers_of_the_wrong_kind;
mod comments_open_in_a_hole;
mod comments_opened_in_a_strings_hole;
mod cut_short_closing_tags;
mod declared_names_with_other_letters;
mod errors_in_text_order;
mod extra_closers;
mod extra_closers_before_an_operator;
mod holes_in_code_read_ahead;
mod holes_open_above_a_bracket;
mod holes_over_a_line;
mod imports_in_a_body;
mod indentation;
mod junk_runs;
mod lists_cut_off_by_a_semicolon;
mod mistakes_in_a_hole_closed_later;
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
mod types_and_names_in_every_place;
mod unclosed;
mod unclosed_comments;
