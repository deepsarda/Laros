//! Reading text whose one error is another's to say: what the grammar finds wrong in it is found
//! and not reported (Compiler → 10. The front end → The parser → Recovery, rule 1). Whether the
//! other error was said is often known only after the text, so what was swallowed is handed back,
//! and a mistake never goes without an error.

use laros_base::TextRange;
use laros_diagnostics::{Code, Diagnostic};

use crate::lexer::Mode;

use super::Parser;

/// The first mistake a [quiet read](Parser::quietly) found and didn't report, if it found one.
#[derive(Debug)]
#[must_use = "a mistake found in a quiet read has no error until another one stands for it"]
pub(crate) struct Swallowed(Option<Diagnostic>);

impl Swallowed {
    /// Whether the read found nothing wrong.
    pub(crate) const fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}

impl Parser<'_> {
    /// Runs `f`, which reads text whose one error is another's to say, and gives back what it
    /// found wrong there, for [`Self::report_unless_said`].
    pub(crate) fn quietly<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> (R, Swallowed) {
        let around = self.errors.swallowed.take();
        let quiet = self.ctx().quiet();
        let result = self.with_ctx(quiet, f);
        let swallowed = std::mem::replace(&mut self.errors.swallowed, around);
        (result, Swallowed(swallowed))
    }

    /// Ends the quiet read that `swallowed` came from. `said` is whether the error that stands for
    /// everything in the text was reported: where it wasn't, the first mistake found there is.
    pub(crate) fn report_unless_said(&mut self, swallowed: Swallowed, said: bool) {
        if let Some(error) = swallowed.0.filter(|_| !said) {
            self.record(error);
        }
    }

    /// Records, in a quiet read, that what stands at `open` was skipped and is left open at its
    /// line's end: a string, or a hole in one. It took what follows it on the line, so where no
    /// error stands for the skipped text, it's the mistake to report. Outside a quiet read, the
    /// text was skipped for an error of its own.
    pub(in crate::parser) fn note_skipped_opening(&mut self, open: TextRange, around: Mode) {
        if !self.ctx().is_quiet() {
            return;
        }
        let error = if self.text()[open].starts_with(['$', '@']) {
            let (code, args) = self.error_of_cut_hole(open, around);
            Diagnostic::new(code, self.anchor(open), args)
        } else if let Some(wrong_quotes) = self.last_token_error(open) {
            wrong_quotes
        } else {
            Diagnostic::new(Code::S007, self.anchor(open), [])
        };
        self.record(error);
    }

    /// Adds `error` to those of the file, or, in a quiet read, to what that one swallowed, which
    /// keeps the first.
    pub(super) fn record(&mut self, error: Diagnostic) {
        if self.ctx().is_quiet() {
            self.errors.swallowed.get_or_insert(error);
        } else {
            self.push_error(error);
        }
    }
}
