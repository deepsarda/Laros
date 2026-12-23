//! The call read last: what stands straight after one may be meant for it, like the block in
//! `retry(3) { … }`.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::{Checkpoint, Parser};

/// A call, as it's written.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Call {
    /// What it calls, with its type arguments.
    pub(crate) callee: TextRange,
    /// Its arguments, with their parentheses.
    pub(crate) args: TextRange,
}

/// What the nodes completed so far say of the call read last.
#[derive(Debug, Default)]
pub(super) struct Calls {
    /// The arguments read last: a call's own, once the call completes.
    args: Option<TextRange>,
    last: Option<Call>,
}

impl Parser<'_> {
    /// Keeps the node of `kind` that was opened at `opened` and is complete now, if it's a call or
    /// its arguments.
    pub(super) fn note_call(&mut self, kind: SyntaxKind, opened: Checkpoint) {
        match kind {
            SyntaxKind::ARG_LIST => self.consumed.calls.args = self.span_since(opened),
            SyntaxKind::CALL_EXPR => {
                let whole = self.span_since(opened);
                let args = self.consumed.calls.args;
                self.consumed.calls.last = whole
                    .zip(args)
                    .filter(|(whole, args)| {
                        whole.end() == args.end() && whole.start() < args.start()
                    })
                    .map(|(whole, args)| Call {
                        callee: TextRange::new(whole.start(), args.start()),
                        args,
                    });
            }
            _ => {}
        }
    }

    /// The call that the token consumed last closes.
    pub(crate) fn call_before_cursor(&self) -> Option<Call> {
        let last = self.last_token_range()?;
        self.consumed
            .calls
            .last
            .filter(|call| call.args.end() == last.end() && &self.text()[last] == ")")
    }
}
