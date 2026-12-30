//! The help of a message: a line for each thing that the reader could have meant, as the terminal shows
//! it (`docs/errors.md`, What an error looks like). A message with nothing to add has none.
//!
//! A row's `fix` holds all its lines as one text, with a `\n` between two. What fills a hole of it has
//! none ([`crate::Arg::print`]), so no code of the project can look like a line of the help.

use crate::source_line::width;
use crate::text::for_terminal;

/// The most columns that a line takes, the space in front of it included.
const MOST_COLUMNS: usize = 100;

/// Prints `help`, `indent` columns in. Each of several lines has a `- ` in front.
pub(crate) fn print(out: &mut String, help: &str, indent: usize) {
    if help.is_empty() {
        return;
    }
    let mark = if help.contains('\n') { "- " } else { "" };
    for line in help.split('\n') {
        out.push_str(&format!("{:indent$}{mark}", ""));
        push_broken(out, &for_terminal(line), indent + mark.len());
        out.push('\n');
    }
}

/// Adds `line`, which starts `start` columns in. Before a word that doesn't fit any more, it goes on
/// below, under its own first word.
fn push_broken(out: &mut String, line: &str, start: usize) {
    let mut column = start;
    let mut spaces = 0;
    for word in words(line) {
        // Between two spaces in a row.
        if word.is_empty() {
            spaces += 1;
            continue;
        }
        let columns: usize = word.chars().map(width).sum();
        if column + spaces + columns > MOST_COLUMNS && column > start {
            out.push_str(&format!("\n{:start$}", ""));
            column = start;
        } else {
            out.push_str(&" ".repeat(spaces));
            column += spaces;
        }
        out.push_str(word);
        column += columns;
        spaces = 1;
    }
}

/// What stands between the spaces of `line`. Code in backticks is one word, together with what touches
/// it, like a period.
fn words(line: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    let mut code_end = 0;
    for (at, ch) in line.char_indices() {
        if at < code_end {
            continue;
        }
        match ch {
            ' ' => {
                words.push(&line[start..at]);
                start = at + 1;
            }
            '`' => {
                if let Some(len) = line[at + 1..].find('`') {
                    code_end = at + 1 + len + 1;
                }
            }
            _ => {}
        }
    }
    words.push(&line[start..]);
    words
}
