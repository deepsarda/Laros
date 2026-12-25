//! The word that a loop starts with, for what its errors write.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::parser::Parser;

use super::header::Header;
use super::names::{key_of, one_of, type_of};
use super::pieces::Tokens;

/// The word a loop starts with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LoopStart {
    word: &'static str,
    /// Where the word stands, whichever is written there.
    at: TextRange,
    /// Its block shows markup, so its items need keys (Language specification → Statements → for,
    /// rule 3).
    shows: bool,
    /// The word is another language's: its own error stands for whatever is wrong in the header.
    said: bool,
    /// Its header has no parentheses. The one error is at the word.
    without_parens: bool,
}

impl LoopStart {
    /// The `@for` of markup, whose word stands `at`.
    pub(crate) const fn markup(at: TextRange) -> Self {
        Self {
            word: "@for",
            at,
            shows: true,
            said: false,
            without_parens: false,
        }
    }

    /// The `for` of code, whose word stands `at` and whose block `shows` markup or doesn't.
    pub(crate) const fn code(at: TextRange, shows: bool) -> Self {
        Self {
            word: "for",
            at,
            shows,
            said: false,
            without_parens: false,
        }
    }

    /// The same loop, when another language's word that starts it has had its error, if it `is_said`.
    pub(crate) const fn with_word_said(self, is_said: bool) -> Self {
        Self {
            said: is_said,
            ..self
        }
    }

    /// The same loop, when its header has no parentheses.
    pub(crate) const fn without_parens(self) -> Self {
        Self {
            without_parens: true,
            ..self
        }
    }

    pub(crate) const fn word(self) -> &'static str {
        self.word
    }

    pub(super) const fn shows(self) -> bool {
        self.shows
    }

    pub(crate) const fn is_said(self) -> bool {
        self.said
    }

    /// The `@for` whose header has no parentheses.
    pub(crate) fn lacks_parens(self) -> Option<TextRange> {
        self.without_parens.then_some(self.at)
    }

    /// The loop from its word to the end of its `header`, as an error quotes it.
    pub(crate) fn up_to(self, header: TextRange) -> TextRange {
        self.at.cover(header)
    }

    /// The advice to write `line` for the loop.
    pub(crate) fn write(self, line: String) -> Arg {
        let advice = if self.without_parens {
            NoteId::WriteIt
        } else {
            NoteId::WriteInstead
        };
        Arg::Note(advice, [Arg::Text(line.into())].into())
    }

    /// The loop over `list` with that `item`, a type and a name, whose `key` is written where the
    /// items need one.
    pub(super) fn line(self, item: &str, list: &str, key: &str) -> String {
        let key = if self.shows {
            format!("; key {key}")
        } else {
            String::new()
        };
        self.with_header(&format!("{item} of {list}{key}"))
    }

    fn with_header(self, header: &str) -> String {
        let block = if self.without_parens { "{" } else { "{ … }" };
        format!("{} ({header}) {block}", self.word)
    }

    /// The loop over the items of `list`, a value by its name: `for (Row row of rows)`.
    pub(crate) fn line_over(self, list: &str) -> String {
        let item = one_of(list);
        self.line_over_each(&type_of(item), item, list)
    }

    /// The loop over the items of `list`, each a `ty` called `item`.
    pub(crate) fn line_over_each(self, ty: &str, item: &str, list: &str) -> String {
        self.line(&format!("{ty} {item}"), list, &key_of(ty, item))
    }

    /// The loop to write in place of one with `header`, if that tells its list. One that's a name
    /// or a call alone is a list too.
    pub(super) fn line_instead(self, p: &Parser<'_>, header: Tokens<'_, '_>) -> Option<String> {
        let header = Header::of(p, header).or_else(|| Header::of_list(p, header))?;
        let Header {
            ty,
            name,
            list,
            key,
        } = header;
        Some(self.line(&format!("{ty} {name}"), &list, &key))
    }

    /// The loop to write where the person's own tells nothing: the spec's.
    pub(crate) fn example(self) -> String {
        if self.without_parens {
            self.with_header("T x of xs; key x.id")
        } else {
            self.line_over("todos")
        }
    }
}
