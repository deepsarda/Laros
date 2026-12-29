//! The values in a text that Laros fills in: one of `runtimeText`, or the `message:` of a built-in check. Which values
//! each text has is said once, in [`laros_syntax::values_of_runtime_text`] and the same for a check.

use laros_diagnostics::{Anchor, Arg, Diagnostic, Edit, NoteId, messages::F007};

use crate::body::{Body, Expr, ExprId, StrPart};
use crate::resolve::bare_value_name;

/// A text that Laros fills in.
pub(crate) struct FilledText {
    /// What a message calls it: `tooShort`, or `@length`.
    pub(crate) name: &'static str,
    pub(crate) values: Vec<&'static str>,
}

impl FilledText {
    /// The error for what's written at `place`, whose anchor is `at`, if that isn't one of the text's values.
    /// `write` says how a value is written there.
    pub(crate) fn wrong_value(
        &self,
        body: &Body,
        place: ExprId,
        at: Anchor,
        write: fn(&str) -> String,
    ) -> Option<Diagnostic> {
        let text = self.name;
        let has_its_error = matches!(body.exprs[place], Expr::Missing | Expr::Refused { .. });
        let name = bare_value_name(body, place);
        if has_its_error || name.is_some_and(|name| self.values.contains(&name.as_str())) {
            return None;
        }
        let Some(&first) = self.values.first() else {
            return Some(Diagnostic::new(F007::TextHasNone { text }, at));
        };
        let message = F007::NotInText {
            text,
            name: Arg::Quote(at.clone()),
            has: NoteId::Names.with(self.values.iter().copied()),
            example: write(first),
        };
        let edit = Edit::safe_replace(at.clone(), first);
        let error = Diagnostic::new(message, at);
        Some(if self.values.len() == 1 {
            error.with_edit(edit)
        } else {
            error
        })
    }
}

/// What stands in each `@{ }` of the string `text`.
pub(crate) fn holes_of(body: &Body, text: ExprId) -> impl Iterator<Item = ExprId> {
    let parts = if let Expr::Str { parts, tag: None } = &body.exprs[text] {
        parts.as_slice()
    } else {
        &[]
    };
    parts.iter().filter_map(|part| match part {
        StrPart::Interp(hole) => Some(*hole),
        StrPart::Text(_) => None,
    })
}

/// `value` as it's written in a string.
pub(crate) fn in_a_hole(value: &str) -> String {
    format!("@{{{value}}}")
}
