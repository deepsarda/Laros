//! The table of words: what people write as another language has it, and what Laros has for it
//! (`docs/errors.md`, "What a row holds").
//!
//! A row holds its words and its sentences as they're printed, and apart from them only what the quick fix
//! writes. Every example in them comes after "for example:", so none can pass for the reader's own code.
//!
//! [`row`] finds the row of a word, by the [`Place`] where the word stands, and [`Diagnostic::of_word`]
//! makes the error. [`explain`] prints the page of a word.

mod explain;
mod members;
mod place;
mod row;
mod rows;
mod steps;
mod topic;

pub use explain::explain;
pub use members::{MemberWord, member_word};
pub use place::Place;
pub use row::{QuickFix, ReadAs, WordRow};
pub use steps::{Step, step_between};
pub use topic::Topic;

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::{Anchor, Diagnostic, Edit, Message};

/// Names a row of the table. It holds for one version of the compiler, so nothing stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RowId {
    group: u8,
    nth: u16,
}

impl RowId {
    /// The row that this names.
    #[must_use]
    pub const fn row(self) -> &'static WordRow {
        &rows::GROUPS[self.group as usize][self.nth as usize]
    }
}

/// The rows by what finds them, so that a look-up doesn't go through the whole table: the parser asks about
/// nearly every name of a program.
struct Index {
    /// The row of each word that stands in one.
    words: HashMap<(Place, &'static str), RowId>,
    /// The rows with a rule for [other words](WordRow::others), in the table's order.
    rules: Vec<(RowId, &'static WordRow)>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| Index {
    words: all()
        .flat_map(|(id, row)| row.words.iter().map(move |&word| ((row.place, word), id)))
        .collect(),
    rules: all().filter(|(_, row)| row.others.is_some()).collect(),
});

/// The row of `word` at `place`, if the table has one.
#[must_use]
pub fn row(word: &str, place: Place) -> Option<RowId> {
    // A word that stands in a row comes before the rule of another.
    INDEX.words.get(&(place, word)).copied().or_else(|| {
        let is_told = |row: &WordRow| row.others.is_some_and(|is_one| is_one(word));
        let mut rules = INDEX.rules.iter();
        let found = rules.find(|(_, row)| row.place == place && is_told(row));
        found.map(|&(id, _)| id)
    })
}

/// Whether an error at `word` [gives way](WordRow::yields) to the row of a name on its line.
#[must_use]
pub fn yields(word: &str) -> bool {
    all().any(|(_, row)| row.yields && row.words.contains(&word))
}

/// Every row, in the table's order.
pub fn all() -> impl Iterator<Item = (RowId, &'static WordRow)> + Clone {
    (0..).zip(rows::GROUPS).flat_map(|(group, rows)| {
        (0..)
            .zip(*rows)
            .map(move |(nth, row)| (RowId { group, nth }, row))
    })
}

impl Diagnostic {
    /// The error of `row` for `word`, as it's written at `at`, with the row's own quick fix. The code
    /// is that of the row's place.
    ///
    /// Where the reader may have meant several things, the quick fix goes by one of them, so it isn't
    /// safe.
    #[must_use]
    pub fn of_word(row: RowId, word: &str, at: Anchor) -> Self {
        let mut error = Self::new(Message::of_word(row, word), at.clone());
        error.yields = row.row().yields;
        match row.row().swapped(word) {
            Some(code) => error.with_edit(Edit {
                safe: row.row().help.len() == 1,
                ..Edit::safe_replace(at, code)
            }),
            None => error,
        }
    }

    /// [`Self::of_word`] for a `word` that whoever asks knows to have a row at `place`, as each sign that
    /// the lexer or the parser takes for another language's has.
    ///
    /// # Panics
    ///
    /// Panics when the table has none.
    #[must_use]
    pub fn of_known_word(word: &str, place: Place, at: Anchor) -> Self {
        let row = row(word, place).expect("each sign of another language has a row");
        Self::of_word(row, word, at)
    }
}
