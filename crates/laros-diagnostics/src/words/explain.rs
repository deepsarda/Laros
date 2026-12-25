//! What `laros explain` prints (API reference → 20.1 Commands).

use std::fmt::Write as _;

use super::{RowId, Topic, all, row};
use crate::{Code, Message, NoSource, help};

/// The page for `asked`: a code, the name of a lint, a word of the table, or a setting of `app.config.lr`,
/// whose text `setting` gives. A word that's several of them has a part for each. `None` for one that's
/// none of them.
#[must_use]
pub fn explain(asked: &str, setting: impl Fn(&str) -> Option<String>) -> Option<String> {
    let of_code = Code::ALL
        .iter()
        .find(|code| code.as_str() == asked || code.row().lint == Some(asked))
        .map(|&code| page_of_code(code));
    let parts: Vec<String> = [of_code, page_of_word(asked), setting(asked)]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

fn page_of_code(code: Code) -> String {
    let row = code.row();
    let lint = row
        .lint
        .map(|lint| format!(" ({lint})"))
        .unwrap_or_default();
    format!("{code}{lint}: {}\n\n{}", code.meaning(), row.explain)
}

/// What each place of `word` says, and then its topics, each once.
fn page_of_word(word: &str) -> Option<String> {
    let mut rows = rows_of(word);
    // A message about a name of React's shows it as it's written, like `React.useState`.
    if let Some(of_react) = word.strip_prefix("React.").filter(|_| rows.is_empty()) {
        rows = rows_of(of_react);
    }
    let mut page = String::new();
    let mut topics: Vec<Topic> = Vec::new();
    for &id in &rows {
        let (row, message) = (id.row(), Message::of_word(id, word));
        if rows.len() > 1 {
            let _ = write!(page, "{}: ", row.place.heading());
        }
        let _ = writeln!(page, "{}.", message.text(&NoSource));
        help::print(&mut page, &message.help(&NoSource), 0);
        if !topics.contains(&row.topic) {
            topics.push(row.topic);
        }
    }
    for topic in topics {
        page.push('\n');
        help::print(&mut page, topic.explanation(), 0);
        for line in topic.example().lines() {
            let _ = write!(page, "\n  {line}");
        }
        page.push('\n');
    }
    (!rows.is_empty()).then(|| page.trim_end().to_owned())
}

/// The row of `word` in each place that has one.
fn rows_of(word: &str) -> Vec<RowId> {
    all()
        .filter(|&(id, of_place)| row(word, of_place.place) == Some(id))
        .map(|(id, _)| id)
        .collect()
}
