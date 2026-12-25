//! The name of a message, as the text files write it.

use std::collections::BTreeMap;
use std::fmt;

/// What an error says: the name of its message, and every word that's filled in. Together they give
/// exactly one text, which stands in the snapshot of all messages. So a better text changes no program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// `G001.near`, or for a word of another language its row: `statement: elif`.
    pub name: String,
    /// What each of its gaps is filled with, by the gap's name.
    pub filled: BTreeMap<String, String>,
}

impl Message {
    /// Whether it's a row of the words table: a place and a word, as a block of `words/` starts.
    #[must_use]
    pub fn is_row(&self) -> bool {
        let place = self.name.split_once(": ").map_or("", |(place, _)| place);
        !place.is_empty() && place.chars().all(|c| c.is_ascii_lowercase() || c == ' ')
    }

    /// Reads `G001.near  name: publicUlr, near: publicUrl`. A line of `more` has one filled-in word,
    /// whose value is all of the line's rest: `example: offline { enabled: true, fallback: "/" }`.
    pub(super) fn read(first: &str, more: &[&str]) -> Result<Self, String> {
        let (name, words) = first.split_once("  ").unwrap_or((first, ""));
        let mut message = Self {
            name: name.to_owned(),
            filled: BTreeMap::new(),
        };
        if !message.is_row() && !is_name(name) {
            return Err(format!("{name:?} is no message and no row"));
        }
        let words = words.split(", ").filter(|word| !word.is_empty());
        for word in words.chain(more.iter().copied()) {
            let Some((gap, value)) = word.split_once(": ") else {
                return Err(format!(
                    "{word:?} is no filled-in word, like `name: elif`. A value with a `, ` stands on \
                     a line of its own"
                ));
            };
            let before = message.filled.insert(gap.to_owned(), value.to_owned());
            if before.is_some() {
                return Err(format!("`{gap}` is filled in twice"));
            }
        }
        Ok(message)
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        for (n, (gap, value)) in self.filled.iter().enumerate() {
            let before = if n == 0 { "  " } else { ", " };
            write!(f, "{before}{gap}: {value}")?;
        }
        Ok(())
    }
}

/// Whether `name` is a code, or a code and what tells its messages apart: `S024`, `G001.near`.
fn is_name(name: &str) -> bool {
    let (code, message) = name.split_once('.').unwrap_or((name, "a"));
    let mut code = code.chars();
    code.next().is_some_and(|area| area.is_ascii_uppercase())
        && code.clone().count() == 3
        && code.all(|digit| digit.is_ascii_digit())
        && !message.is_empty()
        && message.chars().all(|c| c.is_ascii_lowercase() || c == '-')
}
