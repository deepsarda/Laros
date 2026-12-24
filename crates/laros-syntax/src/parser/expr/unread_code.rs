//! Code that no value was read from, as advice writes it: what's skipped behind a `delete` or in an arm's
//! condition, and what's quoted once the file is read. It's read here for its [form](super::code_to_write), so no
//! advice shows it as it's written.

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Code, enough_to_show};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::code_to_write::{LEFT_OUT, on_its_line};
use crate::parser::expr::null_signs::is_path;
use crate::parser::expr::parse_expr;

/// The value `written`, code of `file`, as [the advice for a mistake beside it](super::code_to_write) writes it. A
/// `…` stands for one that has no form on one line, that would have a mistake there too, or that's longer
/// than a message shows and no name.
pub(crate) fn value_in_laros(file: &FilePath, written: &str) -> String {
    without_mistake(file, written).unwrap_or_else(|| LEFT_OUT.to_owned())
}

/// [`value_in_laros`], or `None` in place of its `…`.
fn without_mistake(file: &FilePath, written: &str) -> Option<String> {
    let shown = enough_to_show(written);
    if shown.len() < written.len() {
        // A message ends in a long name, which has no other form.
        return is_path(written).then(|| shown.to_owned());
    }
    let value = read(file, written)?;
    value.kind.map(|_| value.code)
}

/// A value that no node holds yet, as [advice quotes](super::code_to_write::quote_code) it.
#[derive(Debug)]
pub(in crate::parser) struct UnreadValue {
    pub(in crate::parser) code: String,
    /// Its kind. `None` with a mistake in it that Laros has no other form for, which stays as it's
    /// written and has an error of its own.
    pub(in crate::parser) kind: Option<SyntaxKind>,
}

/// The value that is all of `written`. `None` for one that's longer than a message shows, or that has no
/// form on one line.
fn read(file: &FilePath, written: &str) -> Option<UnreadValue> {
    if enough_to_show(written).len() < written.len() {
        return None;
    }
    let mut p = Parser::new(file, written, false, None);
    p.reads_back = true;
    let value = parse_expr(&mut p)?;
    let span = value.span(&p)?;
    // What an `i++` does goes on a line of its own, which no part of a line can say.
    let has_step = p.codes_since(0).any(|code| code == Code::S055);
    let is_right = !has_step && !p.has_mistake_in_advice(span);
    let code = on_its_line(&p, span).filter(|_| p.at_text_end())?;
    Some(UnreadValue {
        code,
        kind: is_right.then(|| value.kind(&p)),
    })
}

/// The value in `span`, which the parser hasn't read yet, as [`value_in_laros`] writes it. `None` in place of
/// its `…`.
pub(in crate::parser) fn code_ahead(p: &Parser<'_>, span: TextRange) -> Option<String> {
    // No one sees the advice of code that's read for its form. Reading what it holds once more would
    // double the work with each value inside a value.
    if p.reads_back {
        return None;
    }
    without_mistake(p.file(), p.text()[span].trim())
}

impl Parser<'_> {
    /// [`value_in_laros`] for the code in `span`, which was skipped, or isn't read yet.
    pub(in crate::parser) fn value_in_laros(&self, span: TextRange) -> String {
        code_ahead(self, span).unwrap_or_else(|| LEFT_OUT.to_owned())
    }

    /// The value in `span`, which isn't read yet. `None` for one with [no form](read) to show.
    pub(in crate::parser) fn unread_value(&self, span: TextRange) -> Option<UnreadValue> {
        self.unread_code(&self.text()[span])
    }

    /// [`Self::unread_value`] for `written`, code that stands nowhere.
    pub(in crate::parser) fn unread_code(&self, written: &str) -> Option<UnreadValue> {
        // As for code_ahead.
        if self.reads_back {
            return None;
        }
        read(self.file(), written.trim())
    }
}
