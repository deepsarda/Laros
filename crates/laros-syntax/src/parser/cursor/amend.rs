//! Changing an error that was recorded before, once what's read after it says the mistake more exactly.
//!
//! **It's found by its code and its text**, and never by its place alone: the errors of the blanks and the
//! comments before a token are recorded with the token's own, and before them.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, Diagnostic};

use crate::parser::{Checkpoint, Parser};

/// A recorded error, by where it stands in the list. Only a search for it gives one, and it stays there:
/// the checkpoints around it count from its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) struct ErrorId(usize);

impl Parser<'_> {
    /// The error of `code` about the text at `range`, if one was recorded since `cp`.
    pub(in crate::parser) fn error_since(
        &self,
        cp: Checkpoint,
        code: Code,
        range: TextRange,
    ) -> Option<ErrorId> {
        let mut since = self.errors.list.iter().skip(cp.errors());
        let nth = since.position(|rec| rec.error.code == code && rec.range == range)?;
        Some(ErrorId(cp.errors() + nth))
    }

    /// The first [mistake](Self::mistakes_since) recorded since `cp`, and its code.
    pub(in crate::parser) fn first_mistake_since(&self, cp: Checkpoint) -> Option<(ErrorId, Code)> {
        let mut since = self.errors.list.iter().enumerate().skip(cp.errors());
        let (at, first) = since.find(|(_, rec)| !rec.in_blanks)?;
        Some((ErrorId(at), first.error.code))
    }

    /// The code of each error recorded after `error`, in the order found.
    pub(in crate::parser) fn codes_after(&self, error: ErrorId) -> impl Iterator<Item = Code> + '_ {
        self.codes_since(error.0 + 1)
    }

    /// Gives `error` the text in `range` to be about, and `args` to print: for one said at a token, whose
    /// mistake takes in what follows it.
    pub(in crate::parser) fn widen_error(
        &mut self,
        error: ErrorId,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
    ) {
        let code = self.errors.list[error.0].error.code;
        self.replace_error(error, code, range, args);
    }

    /// Has one of `code` about the text in `range` stand in the place of `error`: for a mistake that the
    /// text read after it names more exactly.
    pub(in crate::parser) fn replace_error(
        &mut self,
        error: ErrorId,
        code: Code,
        range: TextRange,
        args: impl Into<Box<[Arg]>>,
    ) {
        let anchor = self.anchor(range);
        let recorded = &mut self.errors.list[error.0];
        recorded.range = range;
        recorded.error = Diagnostic::new(code, anchor, args);
    }

    /// Gives `error` another advice: its last argument, which `advice` works out from the error, or leaves
    /// as it is. For one whose own advice is right only where its text could stand.
    pub(in crate::parser) fn amend_advice(
        &mut self,
        error: ErrorId,
        advice: impl FnOnce(&Diagnostic) -> Option<Arg>,
    ) {
        let error = &mut self.errors.list[error.0].error;
        if let Some(advice) = advice(error)
            && let Some(last) = error.args.last_mut()
        {
            *last = advice;
            error.edit = None;
        }
    }

    /// The error recorded last, when it's one of `code` about the text at `range`. The one about a value
    /// that's missing may be about the same text.
    pub(in crate::parser) fn last_error_at(&self, code: Code, range: TextRange) -> Option<ErrorId> {
        let at = self.errors.list.len().checked_sub(1)?;
        let last = &self.errors.list[at];
        (last.error.code == code && last.range == range).then_some(ErrorId(at))
    }

    /// Gives `error` other `args` to print, now that more of the code is read. What its edit writes stays
    /// right.
    pub(in crate::parser) fn write_args(&mut self, error: ErrorId, args: impl Into<Box<[Arg]>>) {
        self.errors.list[error.0].error.args = args.into();
    }

    /// Takes the edit off each error of a `::` recorded since `cp`, where the name before it is no type's.
    /// In an index that's most likely a slice with a step, `xs[a::b]`, and `xs[a.b]` means something else.
    pub(in crate::parser) fn drop_edits_of_joints(&mut self, cp: Checkpoint) {
        let of_type = |joint: usize| {
            let mut names = self.text[..joint].rsplit(|c: char| !c.is_alphanumeric() && c != '_');
            names
                .next()
                .is_some_and(|name| name.starts_with(char::is_uppercase))
        };
        for rec in self.errors.list.iter_mut().skip(cp.errors()) {
            let is_joint = rec.error.code == Code::S149 && &self.text[rec.range] == "::";
            if is_joint && !of_type(rec.range.start().into()) {
                rec.error.edit = None;
            }
        }
    }

    /// Has the first error of `code` recorded since `cp` about text that starts at `start` only
    /// [repeat](Diagnostic::repeats) the mistake just found, when there's one. What else is wrong in that
    /// text is still a mistake, unlike with [`Self::make_part_of_error`].
    pub(crate) fn drop_as_said(&mut self, cp: Checkpoint, code: Code, start: TextSize) {
        let mut since = self.errors.list[cp.errors()..].iter_mut();
        if let Some(rec) = since.find(|rec| rec.error.code == code && rec.range.start() == start) {
            rec.error.repeats = true;
        }
    }
}
