//! The elements open around the cursor: which names close one, and which closing tags in its
//! content are part of a mistake already said (Language specification → Markup → Tags, rule 5).

use std::collections::BTreeMap;

use laros_base::TextRange;
use laros_diagnostics::{Diagnostic, words::Place};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;

use super::closing::misspells;
use super::tag::{StartTag, one_name};
use super::tag_in_code::parse_late_close;

/// An element open around the cursor.
#[derive(Debug, Clone)]
pub(crate) struct OpenElement {
    /// Its name: the one its tag was meant to have, when no tag is named what was written. Empty
    /// for JSX's `<>`.
    pub(crate) name: String,
    /// Its tag's name, as written.
    written: String,
    /// Where its `<` stands.
    at: usize,
    /// The closing tags its content may still hold that close nothing and need no error of their
    /// own.
    late: LateCloses,
    /// Whether the error that its closing tag is missing has been said, or isn't to be: a string
    /// left open on its line swallowed what follows it there, or another closing tag stands in
    /// its place, with an error of its own.
    pub(super) close_reported: bool,
    /// Whether another closing tag, which closes nothing, stands in its content, as in `<b>3</i>`:
    /// most likely the one typed for its own.
    pub(super) wrongly_closed: bool,
}

impl OpenElement {
    pub(super) fn new(tag: &StartTag, at: usize) -> Self {
        Self {
            name: tag.name.clone(),
            written: tag.written.clone(),
            at,
            late: LateCloses::default(),
            close_reported: false,
            wrongly_closed: false,
        }
    }

    /// Lets one closing tag for `name` stand in the element's content with no error.
    pub(super) fn expect_late_close(&mut self, name: &str) {
        self.late.add(name);
    }

    /// Whether a closing tag with this `name` is the element's: the name its start tag has, or
    /// the one that was meant there (`<Card.Header>` with `</CardHeader>`).
    pub(crate) fn is_closed_by(&self, name: &str) -> bool {
        name == self.name || name == self.written
    }
}

/// The names whose closing tags may still follow with no error, each with how often: of an
/// element that a closing tag further out has closed, with its error (`</i>` in `<b><i>x</b></i>`),
/// and of what was no tag, and has its error too (`</1a>` after `<1a>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LateCloses(BTreeMap<String, usize>);

impl LateCloses {
    fn add(&mut self, name: &str) {
        *self.0.entry(one_name(name)).or_default() += 1;
    }

    fn has(&self, name: &str) -> bool {
        !self.0.is_empty() && self.0.contains_key(&one_name(name))
    }

    /// Whether a closing tag for `name` is one of these, which it then is no more.
    fn take(&mut self, name: &str) -> bool {
        let name = one_name(name);
        let Some(count) = self.0.get_mut(&name) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            self.0.remove(&name);
        }
        true
    }
}

impl Parser<'_> {
    /// Whether the content of the innermost element, whose `<` stands at byte `start`, is being read,
    /// and not its start tag.
    pub(in crate::parser) fn is_in_content_of(&self, start: usize) -> bool {
        self.open_elements
            .last()
            .is_some_and(|open| open.at == start)
    }

    /// Whether a closing tag with this `name` is that of an element open around the cursor.
    pub(in crate::parser) fn has_open_element(&self, name: &str) -> bool {
        self.open_elements
            .iter()
            .any(|open| open.is_closed_by(name))
    }

    /// Whether `name`, a closing tag's, is most likely the innermost open element's written wrong.
    pub(in crate::parser) fn misspells_innermost_element(&self, name: &str) -> bool {
        let innermost = self.open_elements.last();
        !name.is_empty() && innermost.is_some_and(|open| misspells(name, &open.name))
    }

    /// Records that a string left open swallowed the rest of the line that starts at byte
    /// `line_start`, and with it the closing tag of each element opened there, unless a later line
    /// has one (Compiler → 10. The front end → The parser → Recovery, rule 3).
    pub(in crate::parser) fn note_swallowed_closing_tags(&mut self, line_start: usize) {
        for open in self.open_elements.iter_mut().rev() {
            if open.at < line_start {
                break;
            }
            open.close_reported = true;
        }
    }

    /// The late closes of the content being read: the innermost element's, or those of content
    /// that no element is open around.
    fn late_closes_here(&mut self) -> &mut LateCloses {
        match self.open_elements.last_mut() {
            Some(open) => &mut open.late,
            None => &mut self.late_closes,
        }
    }

    /// Lets one closing tag for `name` stand in the content being read with no error.
    pub(super) fn expect_late_close(&mut self, name: &str) {
        self.late_closes_here().add(name);
    }

    /// Whether a closing tag for `name` may stand in the content being read with no error.
    pub(super) fn expects_late_close(&self, name: &str) -> bool {
        let here = self.open_elements.last();
        here.map_or(&self.late_closes, |open| &open.late).has(name)
    }

    /// Whether a closing tag for `name` is a late close of the content being read, which it then
    /// has one less of.
    pub(super) fn take_late_close(&mut self, name: &str) -> bool {
        self.late_closes_here().take(name)
    }

    /// Records that a closing tag that closes nothing stands in the innermost element's content,
    /// with its error. Where that element's own never comes, it was typed in its place
    /// (`<b>3</i>`), and that's one mistake.
    pub(super) fn note_wrong_close(&mut self) {
        if let Some(open) = self.open_elements.last_mut() {
            open.close_reported = true;
            open.wrongly_closed = true;
        }
    }

    /// Reports JSX's `<>` at `range`, which opens a group of children. The quick fix takes it out, and its
    /// `</>` too once that's [read](Self::close_group). There's none for a value, as in `x = <>…</>`, which
    /// has to stay one thing.
    pub(super) fn report_group(&mut self, range: TextRange) {
        let error = Diagnostic::of_known_word("<>", Place::MarkupWord, self.anchor(range));
        let before = self.text()[..range.start().into()].trim_end();
        let value_follows = ["=", "=>", "return", "(", "[", ",", "?", ":"];
        if value_follows.iter().any(|it| before.ends_with(it)) {
            self.record(error, range);
            self.open_groups.push(None);
            return;
        }
        let edit = self.edit_of([(range, String::new())]);
        let error = self.record_to_amend(error.with_edit(edit), range);
        self.open_groups.push(Some((range, error)));
    }

    /// Notes that the `</>` at `range` closes the `<>` opened last, if one is open.
    pub(super) fn close_group(&mut self, range: TextRange) {
        if let Some(Some((open, error))) = self.open_groups.pop() {
            self.give_edit(error, [open, range].map(|tag| (tag, String::new())));
        }
    }

    /// Leaves the element that ends at the cursor: the closing tags still to come of those it
    /// closed before their own go to the content around it, or, in code, where only one right
    /// after it is certainly theirs, are taken here, inside its node.
    pub(super) fn leave_element(&mut self, around: Mode) {
        let Some(OpenElement { mut late, .. }) = self.open_elements.pop() else {
            return;
        };
        if around != Mode::Code {
            let here = self.late_closes_here();
            for (name, count) in late.0 {
                *here.0.entry(name).or_default() += count;
            }
            return;
        }
        while !late.0.is_empty() && self.at(SyntaxKind::LT) {
            let at = self.current_token_start();
            if !self.closing_tag_at(at).is_some_and(|name| late.take(name)) {
                return;
            }
            parse_late_close(self);
        }
    }
}
