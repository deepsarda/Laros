//! The call read last: what stands straight after one may be meant for it, like the block in
//! `retry(3) { … }`.

use laros_base::TextSize;

use crate::SyntaxKind;
use crate::parser::{Checkpoint, Parser};

/// What the nodes completed so far say of the call read last.
#[derive(Debug, Default)]
pub(super) struct Calls {
    /// Where the arguments read last end: a call's own, once the call completes.
    args: Option<TextSize>,
    last: Option<TextSize>,
}

impl Parser<'_> {
    /// Keeps the node of `kind` that was opened at `opened` and is complete now, if it's a call or
    /// its arguments.
    pub(super) fn note_call(&mut self, kind: SyntaxKind, opened: Checkpoint) {
        match kind {
            SyntaxKind::ARG_LIST => self.consumed.calls.args = self.end_since(opened),
            SyntaxKind::CALL_EXPR => {
                let args = self.consumed.calls.args;
                self.consumed.calls.last = args.filter(|_| args == self.end_since(opened));
            }
            _ => {}
        }
    }

    /// Where what was read since `cp` ends.
    fn end_since(&self, cp: Checkpoint) -> Option<TextSize> {
        self.span_since(cp).map(|read| read.end())
    }

    /// Whether the token consumed last closes a call.
    pub(crate) fn is_after_call(&self) -> bool {
        self.last_token_range().is_some_and(|last| {
            self.consumed.calls.last == Some(last.end()) && &self.text()[last] == ")"
        })
    }
}
