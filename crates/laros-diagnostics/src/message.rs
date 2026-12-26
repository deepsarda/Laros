//! What an error says: one of the [messages](crate::messages), with its words filled in.

use std::fmt;
use std::hash::{Hash, Hasher};

use crate::text::{Source, fill, hole_name, holes_used};
use crate::words::RowId;
use crate::{Arg, Code, MessageLine};

/// A message of the compiler, as its table has it. In its sentences, `«name»` is a hole: a word that's
/// filled in where the error is found. Everything else stands there as it's printed.
#[derive(Debug, Clone, Copy)]
pub struct MessageRow {
    pub code: Code,
    /// What tells it from the other messages of its code: `Near`. Empty for the only one.
    pub(crate) variant: &'static str,
    pub(crate) holes: &'static [&'static str],
    /// The first line: what's wrong.
    pub text: &'static str,
    /// What to do: a line for each thing that the reader could have meant, the likeliest first.
    pub help: &'static [&'static str],
    pub quick_fix: Option<QuickFixOf>,
}

/// What a message says about its quick fix.
#[derive(Debug, Clone, Copy)]
pub struct QuickFixOf {
    /// The line of the help that it carries out, counted from 0.
    pub line: usize,
    /// What it writes, for the list of all messages: ``writes `«near»` ``.
    pub writes: &'static str,
}

/// The same message, whatever its sentences are.
impl PartialEq for MessageRow {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code && self.variant == other.variant
    }
}

impl Eq for MessageRow {}

impl Hash for MessageRow {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.code.hash(state);
        self.variant.hash(state);
    }
}

impl MessageRow {
    /// This row. The build stops at one with a `«…»` that isn't in its list of holes, and at one with a hole
    /// that no sentence has, unless `unsaid` names it: `"«text» «fix»"`. That list has to be right as well.
    pub(crate) const fn checked(self, unsaid: &str) -> Self {
        let mut used = holes_used(self.text, self.holes);
        let mut line = 0;
        while line < self.help.len() {
            used |= holes_used(self.help[line], self.holes);
            line += 1;
        }
        let unsaid = holes_used(unsaid, self.holes);
        assert!(used & unsaid == 0, "a sentence has a hole that's `unsaid`");
        assert!(
            (used | unsaid).count_ones() as usize == self.holes.len(),
            "no sentence of this message has one of its holes"
        );
        if let Some(fix) = self.quick_fix {
            assert!(
                fix.line < self.help.len(),
                "a quick fix for no line of the help"
            );
            let _ = holes_used(fix.writes, self.holes);
        }
        self
    }

    /// Its name, as `laros-test-support` and `docs/errors.md` write it: `S022`, or for one of several
    /// `F007.new-variable`.
    #[must_use]
    pub fn name(&self) -> String {
        let mut name = self.code.as_str().to_owned();
        for (at, ch) in self.variant.char_indices() {
            if ch.is_ascii_uppercase() {
                name.push(if at == 0 { '.' } else { '-' });
            }
            name.push(ch.to_ascii_lowercase());
        }
        name
    }
}

/// What an error says. It's made where the error is found, from the message's name and its words, so one
/// that's missing doesn't compile:
///
/// ```
/// use laros_diagnostics::{Message, messages::S022};
///
/// let message = Message::from(S022 { close: "}", open: "{" });
/// assert_eq!(message.name(), "S022");
/// ```
///
/// ```compile_fail,E0063
/// use laros_diagnostics::{Message, messages::S022};
///
/// let message = Message::from(S022 { close: "}" });
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Message {
    sentences: Sentences,
    args: Box<[Arg]>,
}

/// Where a message has its sentences from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Sentences {
    /// One of the [messages](crate::messages), for its code alone.
    Own(&'static MessageRow),
    /// A row of the [table of words](crate::words), whose one hole is the word.
    Word(RowId),
}

impl Message {
    pub(crate) const fn new(row: &'static MessageRow, args: Box<[Arg]>) -> Self {
        Self {
            sentences: Sentences::Own(row),
            args,
        }
    }

    /// What `row` says of `word`, as the reader wrote it.
    #[must_use]
    pub fn of_word(row: RowId, word: &str) -> Self {
        Self {
            sentences: Sentences::Word(row),
            args: Box::new([Arg::from(word)]),
        }
    }

    /// The row of the table of words that says it, if it's about one of those.
    #[must_use]
    pub const fn row(&self) -> Option<RowId> {
        match self.sentences {
            Sentences::Own(_) => None,
            Sentences::Word(row) => Some(row),
        }
    }

    /// Whether it's the message `row`, whatever its holes are filled with.
    #[must_use]
    pub fn is(&self, row: &MessageRow) -> bool {
        matches!(self.sentences, Sentences::Own(own) if own == row)
    }

    #[must_use]
    pub const fn code(&self) -> Code {
        match self.sentences {
            Sentences::Own(row) => row.code,
            Sentences::Word(row) => row.row().place.code(),
        }
    }

    /// The name of its [row](MessageRow::name): `F007.near`. One about a word of the table has the word's
    /// place and the word, as the reader wrote it: `statement: elsif`.
    #[must_use]
    pub fn name(&self) -> String {
        match (self.sentences, &*self.args) {
            (Sentences::Word(row), [Arg::Text(word)]) => {
                format!("{}: {word}", row.row().place.name())
            }
            (Sentences::Word(row), _) => row.row().place.name().to_owned(),
            (Sentences::Own(row), _) => row.name(),
        }
    }

    /// Which of its words fills the hole called `name`.
    fn nth(&self, name: &str) -> Option<usize> {
        match self.sentences {
            Sentences::Own(row) => row.holes.iter().position(|hole| hole_name(hole) == name),
            Sentences::Word(_) => (name == "word").then_some(0),
        }
    }

    /// What its holes are filled with, in the order of the table.
    #[must_use]
    pub const fn args(&self) -> &[Arg] {
        &self.args
    }

    pub(crate) fn args_mut(&mut self) -> &mut [Arg] {
        &mut self.args
    }

    /// What the hole called `name` is filled with. `None` where the message has no such hole.
    #[must_use]
    pub fn word(&self, name: &str) -> Option<&Arg> {
        self.args.get(self.nth(name)?)
    }

    /// [`Self::word`], to be replaced.
    pub fn word_mut(&mut self, name: &str) -> Option<&mut Arg> {
        self.args.get_mut(self.nth(name)?)
    }

    /// Each hole's name, and the word that fills it, in the order of the table. One about a word of the table
    /// of words has none: the word is part of its name.
    pub fn holes(&self) -> impl Iterator<Item = (&'static str, &Arg)> {
        let holes: &[&str] = match self.sentences {
            Sentences::Own(row) => row.holes,
            Sentences::Word(_) => &[],
        };
        let names = holes.iter().map(|hole| hole_name(hole));
        names.zip(&self.args)
    }

    /// [`Self::holes`], each word as a line of help prints it: the first line may show less of it.
    pub fn words(&self, source: &dyn Source) -> impl Iterator<Item = (String, String)> {
        self.holes()
            .map(|(hole, arg)| (hole.to_owned(), arg.print(source, MessageLine::Fix)))
    }

    /// The first line, with code of the project quoted from `source`.
    #[must_use]
    pub fn text(&self, source: &dyn Source) -> String {
        let text = match self.sentences {
            Sentences::Own(row) => row.text,
            Sentences::Word(row) => row.row().wrong,
        };
        self.fill(text, source, MessageLine::First)
    }

    /// What to do, a `\n` between two lines.
    #[must_use]
    pub fn help(&self, source: &dyn Source) -> String {
        let help = match self.sentences {
            Sentences::Own(row) => row.help,
            Sentences::Word(row) => row.row().help,
        };
        let lines: Vec<String> = help
            .iter()
            .map(|line| self.fill(line, source, MessageLine::Fix))
            .collect();
        lines.join("\n")
    }

    fn fill(&self, sentence: &str, source: &dyn Source, line: MessageLine) -> String {
        fill(sentence, |name| self.word(name), source, line)
    }
}

/// Its name and its words, without its sentences: `F007.near { name: Name("cuont"), near: … }`.
impl fmt::Debug for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct(&self.name());
        for (hole, arg) in self.holes() {
            out.field(hole, arg);
        }
        out.finish()
    }
}
