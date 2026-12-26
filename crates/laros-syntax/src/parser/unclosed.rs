//! What's said of a bracket that's never closed, and where its close belongs
//! (Compiler → The front end → The parser → Recovery, rule 2).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Edit, Message, messages::S021};

use crate::SyntaxKind;
use crate::parser::closes::{close_text, is_close};
use crate::parser::cursor::ErrorId;
use crate::parser::nesting::Open;
use crate::parser::{Nest, Parser};

/// What's said of a bracket that's never closed.
pub(super) struct Unclosed {
    message: Message,
    /// Writes its close, where it's certain where that goes.
    edit: Option<Edit>,
}

impl Parser<'_> {
    /// Reports the bracket `open`, whose close is missing before the cursor.
    pub(super) fn report_never_closed(&mut self, open: Open) {
        let unclosed = self.unclosed(open);
        self.report_unclosed(unclosed.message, open.at);
        if let Some(edit) = unclosed.edit {
            self.fix_last_error(edit);
        }
    }

    /// What's said of the bracket `open`, whose close is missing before the cursor.
    pub(super) fn unclosed(&mut self, open: Open) -> Unclosed {
        let gap = self.place_of_missing();
        let next = self.current_range();
        let quoted = self.quote(open.at);
        let close = open.nest.close().map_or("}", close_text);
        if open.nest == Nest::Block {
            return Unclosed {
                message: S021::Brace {}.into(),
                edit: None,
            };
        }
        let inside = TextRange::new(open.at.end(), gap.end().max(open.at.end()));
        // The line may read as the end of the text, since it's what ends the bracket.
        let starts_line = self.current_break_before() && self.raw_token(0).0 != SyntaxKind::EOF;
        if starts_line && self.text()[inside].contains('\n') {
            // The reader sees the bracket's line, which isn't the one that lacks the close.
            let message = S021::BracketSomeLinesAbove {
                open: quoted,
                close,
                line: Arg::Line(self.anchor(next)),
            };
            return Unclosed {
                message: message.into(),
                edit: None,
            };
        }
        // Any other text beside the gap may belong in the bracket. At the end of the text, and where a header
        // has no body, more is missing than the close.
        let ends_there = (self.at(SyntaxKind::L_BRACE) && !starts_line)
            || (open.nest != Nest::Header
                && (starts_line || is_close(self.current()) || self.at(SyntaxKind::SEMI)));
        Unclosed {
            message: S021::Bracket {
                open: quoted,
                close,
            }
            .into(),
            edit: ends_there.then(|| Edit::safe_replace(self.anchor(gap), close)),
        }
    }

    /// Has the `error` about what stands inside the bracket `open` say that the bracket is `unclosed`: its
    /// close didn't follow.
    pub(super) fn replace_by_unclosed(&mut self, error: ErrorId, open: Open, unclosed: Unclosed) {
        self.replace_error(error, unclosed.message, open.at);
        if let Some(edit) = unclosed.edit {
            self.fix_error(error, edit);
        }
    }
}
