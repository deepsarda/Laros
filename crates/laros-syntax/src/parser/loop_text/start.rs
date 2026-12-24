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
    /// Its block shows markup, so its items need keys (Language specification → Statements → for,
    /// rule 3).
    shows: bool,
    /// The word is another language's: its own error stands for whatever is wrong in the header.
    said: bool,
    /// The `@for` whose header has no parentheses. The one error is there.
    without_parens: Option<TextRange>,
}

impl LoopStart {
    /// The `@for` of markup.
    pub(crate) const MARKUP: Self = Self {
        word: "@for",
        shows: true,
        said: false,
        without_parens: None,
    };

    /// The `for` of code, whose block `shows` markup or doesn't.
    pub(crate) const fn code(shows: bool) -> Self {
        Self {
            word: "for",
            shows,
            said: false,
            without_parens: None,
        }
    }

    /// The same loop, when another language's word that starts it has had its error, if it `is_said`.
    pub(crate) const fn with_word_said(self, is_said: bool) -> Self {
        Self {
            said: is_said,
            ..self
        }
    }

    /// The loop of the `@for` at `keyword`, whose header has no parentheses.
    pub(crate) const fn without_parens_after(keyword: TextRange) -> Self {
        Self {
            without_parens: Some(keyword),
            ..Self::MARKUP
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
    pub(crate) const fn lacks_parens(self) -> Option<TextRange> {
        self.without_parens
    }

    /// The advice to write `line` for the loop.
    pub(crate) fn write(self, line: String) -> Arg {
        let advice = if self.without_parens.is_some() {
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
        let block = if self.without_parens.is_some() {
            "{"
        } else {
            "{ … }"
        };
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
        if self.without_parens.is_some() {
            self.with_header("T x of xs; key x.id")
        } else {
            self.line_over("todos")
        }
    }
}
