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
use crate::parser::parts::end_of_brackets;
use laros_base::TextRange;

/// A type as Laros writes it.
#[derive(Debug, Clone)]
pub(crate) struct LarosType {
    pub(crate) text: String,
    /// What has to be declared before a type can be written there.
    pub(crate) declares: Option<Declared>,
    /// Whether a type of any value was in it. Laros has none, so its text has one that could be
    /// meant.
    pub(crate) holds_anything: bool,
    /// Whether its text has an example for a type argument that isn't there, as in `Array`.
    pub(crate) has_example: bool,
    /// Whether a `…` stands in its text, for a type that only the reader knows.
    pub(crate) is_untold: bool,
    /// Whether it was written another way.
    pub(crate) changed: bool,
    /// The type with no `?` and no parentheses around it that it doesn't need.
    bare: String,
    is_function: bool,
    /// Whether `null` is one of its values. The `?` in `() => string?` is its result's.
    pub(crate) is_nullable: bool,
}

impl LarosType {
    /// The type, which allows `null` too: `name?: Type`. A function's `?` stands outside
    /// parentheses: the one in `(number) => string?` is its return type's.
    pub(crate) fn allowing_null(mut self) -> Self {
        if !self.is_nullable {
            self.text = if self.is_function {
                format!("({})?", self.bare)
            } else {
                format!("{}?", self.bare)
            };
            (self.is_nullable, self.changed) = (true, true);
        }
        self
    }

    /// Whether its text is the type that's meant, with nothing left to the reader.
    pub(crate) const fn is_told(&self) -> bool {
        !(self.holds_anything || self.has_example || self.is_untold)
    }

    /// Its text, with `name` for the type that [has to be declared](Self::declares) first.
    pub(crate) fn text_naming(&self, name: &str) -> String {
        if self.declares.is_some() {
            self.text.replacen(NAME, name, 1)
        } else {
            self.text.clone()
        }
    }
}

/// A declaration that a type written in place of its name needs.
#[derive(Debug, Clone)]
pub(crate) struct Declared {
    /// Whether it's a record. Any other is a union.
    pub(crate) is_record: bool,
    /// Where it's written.
    pub(crate) written: TextRange,
    /// The type that each value has, where each member is one value: `string` for `"a" | "b"`.
    pub(crate) values: Option<&'static str>,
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

/// The type in `written`, of which only its end is known: a `…`, but for the few that say what they
/// are. `a is User` is whether it's one.
pub(super) fn in_laros_by_its_end(p: &mut Parser<'_>, written: TextRange) -> LarosType {
    let end = usize::from(written.end());
    let mut token = code_at(p, written.start().into());
    let mut is_test = false;
    let mut args = 0usize;
    while token.start < end && token.kind != SyntaxKind::EOF {
        let mut next = token.end;
        match token.kind {
            SyntaxKind::LT => args += 1,
            SyntaxKind::GT => args = args.saturating_sub(1),
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => {
                next = end_of_brackets(p, token.start).unwrap_or(next);
            }
            _ if args > 0 => {}
            SyntaxKind::KW_IS => is_test = true,
            _ => {}
        }
        token = code_at(p, next);
    }
    let bare = if is_test { "boolean" } else { UNTOLD };
    LarosType {
        text: bare.to_owned(),
        declares: None,
        holds_anything: false,
        has_example: false,
        is_untold: !is_test,
        changed: true,
        bare: bare.to_owned(),
        is_function: false,
        is_nullable: false,
    }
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
