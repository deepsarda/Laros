//! A row of the table.

use super::{Place, Topic};
use crate::{MessageLine, ShownCode};

/// A word, or several with one answer, and what Laros has in its place.
///
/// Its sentences stand here as they're printed. `{0}` in one is the word, as the reader wrote it.
#[derive(Debug, Clone, Copy)]
pub struct WordRow {
    /// Every spelling with this answer: `["elif", "elsif", "elseif"]`. A name read through another has
    /// both: `"JSON.parse"`.
    pub words: &'static [&'static str],
    /// Which other words have this answer too, where their spelling tells: every `HTML…Element`.
    pub others: Option<fn(&str) -> bool>,
    pub place: Place,
    /// What's wrong, with no period: the place comes behind it.
    pub wrong: &'static str,
    /// What to do: a line for each thing that the reader could have meant, the likeliest first.
    pub help: &'static [&'static str],
    pub quick_fix: QuickFix,
    /// The line of the help that the quick fix carries out, counted from 0.
    pub fix_line: usize,
    pub topic: Topic,
    /// How the parser reads on behind a word that starts a statement or a declaration.
    pub read_as: ReadAs,
    /// Whether it gives way to the row of a name on its line, like `new` in `new Date()`.
    pub yields: bool,
}

/// What the quick fix writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickFix {
    No,
    /// This in place of the word, `{0}` being the word. Nothing, to take it out.
    Swap(&'static str),
    /// What finds the word makes the edit where it can, since more than the word changes.
    Own,
}

/// What the parser reads behind the word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadAs {
    /// Nothing that belongs to the word: what follows is read as if it weren't there.
    Word,
    If,
    ElseIf,
    While,
    For,
    Match,
    /// A block, and what may follow it: `do { … } while (…)`.
    Block,
    /// `try { … } catch (e) { … } finally { … }`, from any of its words on.
    Try,
    Value,
    Declaration,
}

impl WordRow {
    pub(super) const fn new(
        words: &'static [&'static str],
        place: Place,
        wrong: &'static str,
        topic: Topic,
        help: &'static [&'static str],
    ) -> Self {
        Self {
            words,
            others: None,
            place,
            wrong,
            help,
            quick_fix: QuickFix::No,
            fix_line: 0,
            topic,
            read_as: ReadAs::Word,
            yields: false,
        }
    }

    /// With a quick fix that writes `code` in place of the word.
    pub(super) const fn swap(mut self, code: &'static str) -> Self {
        self.quick_fix = QuickFix::Swap(code);
        self
    }

    pub(super) const fn own_fix(mut self) -> Self {
        self.quick_fix = QuickFix::Own;
        self
    }

    /// With a quick fix for another line of the help than the first.
    pub(super) const fn for_line(mut self, line: usize) -> Self {
        self.fix_line = line;
        self
    }

    pub(super) const fn and_each(mut self, others: fn(&str) -> bool) -> Self {
        self.others = Some(others);
        self
    }

    pub(super) const fn reads(mut self, read_as: ReadAs) -> Self {
        self.read_as = read_as;
        self
    }

    pub(super) const fn yielding(mut self) -> Self {
        self.yields = true;
        self
    }

    /// What's wrong, for `word` as it's written.
    pub(crate) fn message(&self, word: &str) -> String {
        self.wrong
            .replace("{0}", &ShownCode::of(word, MessageLine::First).into_text())
    }

    /// What to do, as [`CodeRow::fix`](crate::CodeRow::fix) has it.
    pub(crate) fn fix(&self, word: &str) -> String {
        let help = self.help.join("\n");
        let word = ShownCode::of(word, MessageLine::Fix);
        help.replace("{0}", &word.into_one_line())
    }

    /// What the quick fix writes in place of `word`, when the row has one that's the same everywhere.
    #[must_use]
    pub fn swapped(&self, word: &str) -> Option<String> {
        match self.quick_fix {
            QuickFix::Swap(code) => Some(code.replace("{0}", word)),
            QuickFix::No | QuickFix::Own => None,
        }
    }
}
