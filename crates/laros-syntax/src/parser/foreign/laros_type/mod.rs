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
    /// Whether a `…` stands in its text, for a type that only the reader knows.
    pub(crate) is_untold: bool,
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

    /// Its text, with `name` for the type that [has to be declared](Self::declares) first.
    pub(crate) fn text_naming(&self, name: &str) -> String {
        if self.declares.is_some() {
            self.text.replacen(NAME, name, 1)
        } else {
            self.text.clone()
        }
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

/// What an advice writes for a type of any value, which Laros has none of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AnyValue {
    /// `string`, as an example, beside the words that say it's one. In a record that's to be
    /// declared, no words do, so there it's left out.
    AsExample,
    /// `…`.
    LeftOut,
}

/// The type written in `written`, which [reads as one](super::type_at), as Laros writes it.
///
/// Every advice that writes out a type gets it from here, so none has a type of another language's.
pub(crate) fn in_laros(p: &Parser<'_>, written: TextRange) -> LarosType {
    write(p, written, AnyValue::AsExample)
}

/// [`in_laros`] for an advice that writes out more than the type, and doesn't say that a type of
/// any value was in it: a `…` stands for that one.
pub(crate) fn in_laros_leaving_any_out(p: &Parser<'_>, written: TextRange) -> LarosType {
    write(p, written, AnyValue::LeftOut)
}

fn write(p: &Parser<'_>, written: TextRange, any: AnyValue) -> LarosType {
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
    let mut writer = Writer::new(p.text(), tokens, any);
    writer.write();
    writer.finish(&p.text()[written])
}
