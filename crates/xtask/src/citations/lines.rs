//! Finding the citations of `docs/design.md` by line number, however they're written.
//!
//! Three forms, where N is a number:
//!
//! - the document's name, then a colon and N, or then `LN`, `#LN`, `line N` or `lines N`, with
//!   only punctuation and a word like "at" between them;
//! - `line N of` the document, in a sentence or at the start of one;
//! - `LN` or `#LN` alone, from three digits: the form a link to a line has. A shorter one is a
//!   name in too much code, and only the document's first hundred lines have such a number.
//!
//! After the document's name, a `{` stands for N too: a line formatted in at run time, which
//! only [`laros_docs::DocLine`] writes.

/// The document's name, in every path to it.
const NAME: &str = "design.md";

/// The offset in `text`, a passage without its backticks, of each citation by line number.
pub(super) fn line_citations(text: &str) -> Vec<usize> {
    let after_name = text
        .match_indices(NAME)
        .filter(|&(at, _)| starts_with_a_line(&text[at + NAME.len()..]))
        .map(|(at, _)| at);
    let before_name = ["line", "Line"]
        .into_iter()
        .flat_map(|word| text.match_indices(word))
        .filter(|&(at, _)| starts_word(text, at) && is_a_line_of_the_document(&text[at..]))
        .map(|(at, _)| at);
    let alone = text
        .match_indices('L')
        .filter(|&(at, _)| starts_word(text, at) && is_a_link_to_a_line(text, at))
        .map(|(at, _)| at);
    after_name.chain(before_name).chain(alone).collect()
}

/// Whether `rest`, what follows the document's name, goes on with a line of it.
fn starts_with_a_line(rest: &str) -> bool {
    if rest.strip_prefix(':').is_some_and(is_number_or_hole) {
        return true;
    }
    let mut rest = rest;
    loop {
        rest = rest.trim_start_matches(|c: char| c == ' ' || ",;:()[]#\"'".contains(c));
        let Some(after) = ["at ", "on ", "around ", "near ", "from "]
            .iter()
            .find_map(|word| rest.strip_prefix(word))
        else {
            break;
        };
        rest = after;
    }
    rest.strip_prefix('L').is_some_and(is_number_or_hole)
        || after_line_word(rest).is_some_and(is_number_or_hole)
}

/// Whether `text` starts `line N of` the document, or `lines N to M of` it.
fn is_a_line_of_the_document(text: &str) -> bool {
    let Some(numbers) = after_line_word(text).filter(|rest| is_number_or_hole(rest)) else {
        return false;
    };
    let rest = numbers.trim_start_matches(|c: char| !c.is_alphabetic());
    let rest = rest.strip_prefix("to ").map_or(rest, |to| {
        to.trim_start_matches(|c: char| !c.is_alphabetic())
    });
    ["of ", "in ", "from "]
        .iter()
        .find_map(|word| rest.strip_prefix(word))
        .and_then(|rest| rest.split_whitespace().next())
        .is_some_and(|word| word.contains(NAME))
}

/// Whether the `L` at `at` starts a link's line, `L` and three digits or more, that no number
/// starting with 0 is, like a code's; and not in the address of another site's file.
fn is_a_link_to_a_line(text: &str, at: usize) -> bool {
    let digits = text[at + 1..]
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    let after = &text[at + 1 + digits..];
    let word_start = text[..at].rfind(char::is_whitespace).map_or(0, |i| i + 1);
    digits >= 3
        && !text[at + 1..].starts_with('0')
        && !after.starts_with(|c: char| c.is_alphanumeric() || c == '_')
        && !text[word_start..at].contains("://")
}

/// What follows the word `line` or `lines`, and a space, at the start of `text`.
fn after_line_word(text: &str) -> Option<&str> {
    ["lines ", "line ", "Lines ", "Line "]
        .iter()
        .find_map(|word| text.strip_prefix(word))
        .map(str::trim_start)
}

fn is_number_or_hole(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit() || c == '{')
}

/// Whether the text at `at` doesn't go on with a name that starts before it.
fn starts_word(text: &str, at: usize) -> bool {
    !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
}
