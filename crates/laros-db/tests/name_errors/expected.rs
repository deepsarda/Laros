//! An error that a test expects at a mark of its project: what it says, and what `laros fix` writes for it.

use std::ops::Range;

use laros_diagnostics::{Code, Message, NoSource};

use crate::edits::{Insertion, Replacement, with_rename, with_rewrites, with_safety};
use crate::projects::in_full;

/// An error a marked project expects at one of its marks.
#[derive(Debug, Clone)]
pub(crate) struct Expected {
    pub(crate) code: Code,
    pub(crate) message: String,
    fix: String,
    /// What `laros fix` writes in place of the marked text, for an error whose edit is that.
    pub(crate) rewrite: Option<String>,
    /// Whether that isn't a safe edit: "the program does something else after the edit" (Compiler →
    /// Diagnostics → What a diagnostic is, the table of `safe`).
    pub(crate) changes_the_program: bool,
    /// Where `rewrite` is written.
    pub(crate) over: Over,
    /// What `laros fix` writes somewhere else in the file, above what it writes in place of the marked text.
    insertion: Option<Insertion>,
    /// The path `laros fix` gives the file, for an error at a file whose name is the mistake.
    rename: Option<String>,
}

/// What a quick fix replaces.
#[derive(Debug, Clone)]
pub(crate) enum Over {
    TheMark,
    /// The mark, and this text behind it.
    TheMarkAnd(String),
    /// This text in front of the mark, and not the mark.
    InFront(String),
    /// The mark, the first text in front of it, and the second one behind it.
    Around(String, String),
    /// This text, the last part of the mark.
    TheEnd(String),
    /// Nothing: it's written right behind the mark.
    Behind,
}

/// An error that says `message`. It has the message's own words, and what the words stand in is
/// written out once, in `all_messages` of `laros-diagnostics`.
pub(crate) fn error(message: impl Into<Message>) -> Expected {
    let message = message.into();
    error_in_full(
        message.code(),
        &message.text(&NoSource),
        &message.help(&NoSource),
    )
}

/// An error, with its sentences as a test writes them.
pub(crate) fn error_in_full(code: Code, message: &str, fix: &str) -> Expected {
    Expected {
        code,
        message: String::from(message),
        fix: String::from(fix),
        rewrite: None,
        changes_the_program: false,
        over: Over::TheMark,
        insertion: None,
        rename: None,
    }
}

impl Expected {
    pub(crate) fn rewritten_as(self, text: &str) -> Self {
        Self {
            rewrite: Some(String::from(text)),
            ..self
        }
    }

    /// [`rewritten_as`](Self::rewritten_as) for an edit that changes what the program does, or that is what
    /// only some readers mean.
    pub(crate) fn rewritten_to_do(self, text: &str) -> Self {
        Self {
            changes_the_program: true,
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` writes `text` in place of the marked text and of `after`, which stands behind
    /// the mark.
    pub(crate) fn rewritten_with(self, after: &str, text: &str) -> Self {
        Self {
            over: Over::TheMarkAnd(String::from(after)),
            ..self.rewritten_as(text)
        }
    }

    /// An edit that isn't safe, and writes `text` in place of `before`, which stands in front of the mark.
    pub(crate) fn rewritten_in_front(self, before: &str, text: &str) -> Self {
        Self {
            over: Over::InFront(String::from(before)),
            ..self.rewritten_to_do(text)
        }
    }

    /// `laros fix` writes `text` in place of the mark, of `before` in front of it, and of `after` behind it.
    pub(crate) fn rewritten_around(self, before: &str, after: &str, text: &str) -> Self {
        Self {
            over: Over::Around(String::from(before), String::from(after)),
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` writes `text` right behind the mark.
    pub(crate) fn rewritten_behind(self, text: &str) -> Self {
        Self {
            over: Over::Behind,
            ..self.rewritten_as(text)
        }
    }

    /// `laros fix` takes out `end`, the last part of the marked text.
    pub(crate) fn without(self, end: &str) -> Self {
        Self {
            over: Over::TheEnd(String::from(end)),
            ..self.rewritten_as("")
        }
    }

    /// `laros fix` writes `import` above the file's first import, or at the top of a file with none.
    pub(crate) fn importing(self, import: &str) -> Self {
        Self {
            insertion: Some(Insertion::Import(String::from(import))),
            ..self
        }
    }

    /// `laros fix` writes `text` in front of the first `before` in the file.
    pub(crate) fn inserting(self, text: &str, before: &str) -> Self {
        let (before, text) = (String::from(before), String::from(text));
        Self {
            insertion: Some(Insertion::Before { before, text }),
            ..self
        }
    }

    /// `laros fix` writes `text` in place of the first `over` in the file, and leaves the rest of the mark.
    pub(crate) fn rewriting(self, over: &str, text: &str) -> Self {
        let (over, text) = (String::from(over), String::from(text));
        Self {
            insertion: Some(Insertion::Over { over, text }),
            ..self
        }
    }

    /// The edit goes by one of several meanings, so it isn't a safe one.
    pub(crate) fn that_some_mean(self) -> Self {
        Self {
            changes_the_program: true,
            ..self
        }
    }

    /// `laros fix` renames the file it's at to `path`.
    pub(crate) fn renamed_to(self, path: &str) -> Self {
        Self {
            rename: Some(String::from(path)),
            ..self
        }
    }

    /// Its code and its sentences.
    pub(crate) fn words(&self) -> String {
        in_full(self.code, &self.message, &self.fix)
    }

    /// What it says at `at`, a mark of the file `text`.
    #[track_caller]
    pub(crate) fn said_at(&self, text: &str, at: &Range<u32>) -> String {
        let (before, after) = (&text[..at.start as usize], &text[at.end as usize..]);
        let length = |beside: &str| u32::try_from(beside.len()).expect("a short text");
        let over = match &self.over {
            Over::TheMark => at.clone(),
            Over::TheMarkAnd(beside) => {
                assert!(
                    after.starts_with(beside),
                    "{beside:?} isn't behind the mark"
                );
                at.start..at.end + length(beside)
            }
            Over::InFront(beside) => {
                assert!(
                    before.ends_with(beside),
                    "{beside:?} isn't in front of the mark"
                );
                at.start - length(beside)..at.start
            }
            Over::Around(in_front, behind) => {
                assert!(before.ends_with(in_front) && after.starts_with(behind));
                at.start - length(in_front)..at.end + length(behind)
            }
            Over::TheEnd(part) => {
                let marked = &text[at.start as usize..at.end as usize];
                assert!(marked.ends_with(part), "{part:?} doesn't end the mark");
                at.end - length(part)..at.end
            }
            Over::Behind => at.end..at.end,
        };
        assert_eq!(self.rename, None);
        let inserted = self.insertion.clone().map(|it| it.into_file(text));
        let rewritten = self.rewrite.clone().map(|text| (text, over));
        let rewrites: Vec<Replacement> = inserted.into_iter().chain(rewritten).collect();
        let words = with_rewrites(self.words(), &rewrites, Some(at));
        with_safety(words, self.changes_the_program)
    }

    /// What it says at a file as a whole, where there's nothing to rewrite.
    pub(crate) fn said_of_a_file(&self) -> String {
        assert_eq!(self.rewrite, None);
        let words = with_rename(self.words(), self.rename.as_deref());
        with_safety(words, self.changes_the_program)
    }
}
