//! A type written as in another language, `int[]`, `Array<bool>`, `string | null`, `{ id: string }`,
//! as Laros writes it, so that what a message says to write is never refused in turn.
//!
//! The type may be as long and as deep as its writer likes, so this is a loop over its tokens with
//! a stack of what's open, and each is written once.

mod joined;
mod names;
mod optional;
mod pieces;
mod union;
mod writer;

use std::collections::BTreeSet;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::is_type_of_file;
use crate::parser::foreign::laros_type::joined::join;
use crate::parser::foreign::laros_type::optional::read_optional;
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::names::may_be_foreign;
use laros_base::TextRange;

/// A type as Laros writes it.
#[derive(Debug, Clone)]
pub(crate) struct LarosType {
    pub(crate) text: String,
    /// Whether it was written another way.
    pub(crate) changed: bool,
}

/// What an advice writes for a type that only the reader knows.
const UNTOLD: &str = "…";

/// The type that an advice has as an example, for one that only the reader knows.
const EXAMPLE: &str = "string";

/// The name a message gives a type that has none.
const NAME: &str = "Value";

/// The type written in `written`, which [reads as one](super::type_at), as Laros writes it.
///
/// Every advice that writes out a type gets it from here, so none has a type of another language's.
pub(crate) fn in_laros(p: &Parser<'_>, written: TextRange) -> LarosType {
    let end = usize::from(written.end());
    let mut tokens = Vec::new();
    let mut at = usize::from(written.start());
    loop {
        let token = code_at(p, at);
        if token.start >= end || token.kind == SyntaxKind::EOF {
            break;
        }
        tokens.push(token);
        at = token.end;
    }
    read_optional(p, &mut tokens);
    join(&mut tokens);
    let own = own_types(p, &tokens);
    let mut writer = Writer::new(p.text(), tokens, own);
    writer.write();
    writer.finish(&p.text()[written])
}

/// Where a type of the file's own starts in `tokens` that another language has by the same name.
fn own_types(p: &Parser<'_>, tokens: &[Ahead]) -> BTreeSet<usize> {
    let mut before = SyntaxKind::EOF;
    let mut own = BTreeSet::new();
    for token in tokens {
        if token.kind == SyntaxKind::NAME && before != SyntaxKind::DOT {
            let name = &p.text()[token.start..token.end];
            if may_be_foreign(name) && is_type_of_file(p, name) {
                own.insert(token.start);
            }
        }
        before = token.kind;
    }
    own
}
