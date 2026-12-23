//! A type written as in another language, `int[]`, `Array<bool>`, `string | null`, `{ id: string }`,
//! as Laros writes it, so that what a message says to write is never refused in turn.
//!
//! The type may be as long and as deep as its writer likes, so this is a loop over its tokens with
//! a stack of what's open, and each is written once.

mod pieces;
mod refused;
mod union;
mod writer;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::laros_type::refused::RefusedType;
use crate::parser::foreign::laros_type::writer::Writer;

pub(crate) use self::refused::{RefusedTypes, refused_in_laros};

/// A type as Laros writes it.
#[derive(Debug, Clone)]
pub(crate) struct LarosType {
    pub(crate) text: String,
    /// What has to be declared before a type can be written there.
    pub(crate) declares: Option<Declared>,
    /// The first type in it that TypeScript makes out of another's fields, `Partial<User>`. A `…`
    /// stands for it.
    pub(crate) made_of_another: Option<TextRange>,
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

    /// Whether something has to be declared before a type can be written there.
    pub(crate) const fn needs_declaration(&self) -> bool {
        self.declares.is_some() || self.made_of_another.is_some()
    }

    /// Whether only the value of a declaration tells its type: a type of any value is in it, and
    /// nothing has to be declared.
    pub(crate) const fn is_told_by_value(&self) -> bool {
        self.holds_anything && self.declares.is_none()
    }

    /// The type `shown` by the value, which is the one meant by a type of any value in it. It
    /// allows `null` where this one does, unless it's a function's `void`.
    pub(super) fn meant_as(self, shown: String) -> Self {
        let allows_null = self.is_nullable && shown != "void";
        let ty = Self {
            bare: shown.trim_end_matches('?').to_owned(),
            is_nullable: shown.ends_with('?'),
            text: shown,
            is_untold: false,
            changed: true,
            is_function: false,
            ..self
        };
        if allows_null { ty.allowing_null() } else { ty }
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
    write(p, written, AnyValue::AsExample, &[])
}

/// [`in_laros`] for an advice that writes out more than the type, and doesn't say that a type of
/// any value was in it: a `…` stands for that one.
pub(crate) fn in_laros_leaving_any_out(p: &Parser<'_>, written: TextRange) -> LarosType {
    write(p, written, AnyValue::LeftOut, &[])
}

/// Writes the type in `written`, without reading what's inside those of `refused` that stand in it.
fn write(p: &Parser<'_>, written: TextRange, any: AnyValue, refused: &[RefusedType]) -> LarosType {
    let end = usize::from(written.end());
    let mut tokens = Vec::new();
    let mut at = usize::from(written.start());
    loop {
        let mut token = code_at(p, at);
        if token.start >= end || token.kind == SyntaxKind::EOF {
            break;
        }
        if let Some(ty) = refused_at(refused, token) {
            (token.kind, token.end) = (REFUSED_TYPE, ty.written.end().into());
        }
        tokens.push(token);
        at = token.end;
    }
    let mut writer = Writer::new(p.text(), tokens, any, refused);
    writer.write();
    writer.finish(&p.text()[written])
}

/// The kind of a token that is all of a refused type: a node's, which no other token has.
const REFUSED_TYPE: SyntaxKind = SyntaxKind::NULLABLE_TYPE;

/// The one of the types `refused`, in the order of the text, that `token` starts.
fn refused_at(refused: &[RefusedType], token: Ahead) -> Option<&RefusedType> {
    let at = refused.binary_search_by_key(&token.start, |ty| ty.written.start().into());
    at.ok().map(|at| &refused[at])
}
