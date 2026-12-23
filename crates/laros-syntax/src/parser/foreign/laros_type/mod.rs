//! A type written as in another language, `int[]`, `Array<bool>`, `string | null`, `{ id: string }`,
//! as Laros writes it, so that what a message says to write is never refused in turn.
//!
//! The type may be as long and as deep as its writer likes, so this is a loop over its tokens with
//! a stack of what's open, and each is written once.

mod pieces;
mod union;
mod writer;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::foreign::laros_type::writer::Writer;

/// A type as Laros writes it.
#[derive(Debug, Clone)]
pub(crate) struct LarosType {
    pub(crate) text: String,
    /// What has to be declared before a type can be written there.
    pub(crate) declares: Option<Declared>,
    /// Whether a type of any value was in it. Laros has none, so its text has one that could be
    /// meant.
    pub(crate) holds_anything: bool,
    /// Whether it was written another way.
    pub(crate) changed: bool,
    /// The type with no `?` and no parentheses around it that it doesn't need.
    bare: String,
    is_function: bool,
    is_nullable: bool,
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

    /// Whether the type is one to declare and nothing more, as `string | number` is.
    pub(crate) fn is_to_declare(&self) -> bool {
        self.declares.is_some() && self.text == NAME
    }
}

/// A declaration that a type written in place of its name needs.
#[derive(Debug, Clone)]
pub(crate) struct Declared {
    /// The error for such a type.
    pub(crate) code: Code,
    /// Where it's written.
    pub(crate) written: TextRange,
    /// `union Value = string | number`.
    pub(crate) example: String,
}

impl Declared {
    /// Its example, which declares a type called `name`.
    pub(crate) fn named(&self, name: &str) -> String {
        self.example.replacen(NAME, name, 1)
    }
}

/// The name a message gives a type that has none.
const NAME: &str = "Value";

/// The type written in `written`, which [reads as one](super::type_at), as Laros writes it.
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
    let mut writer = Writer::new(p.text(), tokens);
    writer.write();
    writer.finish(&p.text()[written])
}
