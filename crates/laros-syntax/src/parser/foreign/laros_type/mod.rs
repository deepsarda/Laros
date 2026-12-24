//! A type written as in another language, `int[]`, `Array<bool>`, `string | null`, `{ id: string }`,
//! as Laros writes it, so that what a message says to write is never refused in turn.
//!
//! The type may be as long and as deep as its writer likes, so this is a loop over its tokens with
//! a stack of what's open, and each is written once.

mod joined;
mod names;
mod optional;
mod pieces;
mod refused;
mod tokens;
mod union;
mod writer;

use std::collections::BTreeSet;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::is_type_of_file;
use crate::parser::foreign::laros_type::joined::join;
use crate::parser::foreign::laros_type::optional::read_optional;
use crate::parser::foreign::laros_type::refused::RefusedType;
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::names::may_be_foreign;
use crate::parser::parts::end_of_brackets;
use crate::replaced_globals::Replacement;

pub(crate) use self::refused::{RefusedTypes, refused_in_laros};
pub use self::tokens::{TypeTokens, WrittenOut};

/// A type as Laros writes it.
#[derive(Debug, Clone)]
pub(crate) struct LarosType {
    pub(crate) text: String,
    /// What has to be declared before a type can be written there.
    pub(crate) declares: Option<Declared>,
    /// The first type in it that TypeScript makes out of another's fields, `Partial<User>`. A `…`
    /// stands for it.
    pub(crate) made_of_another: Option<TextRange>,
    /// The first type in it that Laros has none for, like `Date`. A `…` stands for it.
    pub(crate) lacks: Option<Lacked>,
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

    /// Whether something has to be declared before a type can be written there.
    pub(crate) const fn needs_declaration(&self) -> bool {
        self.declares.is_some() || self.made_of_another.is_some()
    }

    /// Whether only the value of a declaration tells its type: a type of any value is in it, or it's
    /// one that's not known, and nothing has to be declared.
    pub(crate) fn is_told_by_value(&self) -> bool {
        let is_open = self.holds_anything || self.has_example || self.bare == UNTOLD;
        is_open && !self.needs_declaration()
    }

    /// The type `shown` by the value, which is the one meant by a type of any value in it. It
    /// allows `null` where this one does, unless it's a function's `void`.
    pub(super) fn meant_as(self, shown: String) -> Self {
        let allows_null = self.is_nullable && shown != "void";
        let ty = Self {
            bare: shown.trim_end_matches('?').to_owned(),
            is_nullable: shown.ends_with('?'),
            text: shown,
            has_example: false,
            is_untold: false,
            lacks: None,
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

    /// Whether the type is [one to declare](Self::is_to_declare), or `null`, and not a list of them.
    pub(crate) fn is_one_to_declare(&self) -> bool {
        self.declares.is_some() && self.bare == NAME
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
    /// The type that each value has, where each member is one value: `string` for `"a" | "b"`.
    pub(crate) values: Option<&'static str>,
}

impl Declared {
    /// Its example, which declares a type called `name`.
    pub(crate) fn named(&self, name: &str) -> String {
        self.example.replacen(NAME, name, 1)
    }
}

/// A type that Laros has none for, and nothing to declare in its place.
#[derive(Debug, Clone)]
pub(crate) enum Lacked {
    /// A JavaScript global, and what a use of it is told.
    Global { name: String, instead: Replacement },
    /// One of React's.
    OfReact,
}

/// What an advice writes for a type that only the reader knows.
const UNTOLD: &str = "…";

/// The type that an advice has as an example, for one that only the reader knows.
const EXAMPLE: &str = "string";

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

/// The type in `written`, of which only its end is known: a `…`, but for the few that say what they
/// are. `a is User` is whether it's one, and `A & B` has the fields of both.
pub(super) fn in_laros_by_its_end(p: &mut Parser<'_>, written: TextRange) -> LarosType {
    let end = usize::from(written.end());
    let mut token = code_at(p, written.start().into());
    let (mut is_test, mut joins, mut is_plain) = (false, false, false);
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
            SyntaxKind::REFUSED_BIT_AND => joins = true,
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
                is_plain = true;
            }
            _ => {}
        }
        token = code_at(p, next);
    }
    let bare = if is_test { "boolean" } else { UNTOLD };
    LarosType {
        text: bare.to_owned(),
        declares: None,
        made_of_another: (joins && !is_plain).then_some(written),
        lacks: None,
        holds_anything: false,
        has_example: false,
        is_untold: !is_test,
        changed: true,
        bare: bare.to_owned(),
        is_function: false,
        is_nullable: false,
    }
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
    read_optional(p, &mut tokens);
    let joined = join(&mut tokens);
    let own = own_types(p, &tokens);
    let mut writer = Writer::new(p.text(), tokens, any, refused, own);
    writer.made_of_another = joined;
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

/// The kind of a token that stands for a part of a type which isn't there to be read: a node's,
/// which no other token has.
const LEFT_OUT: SyntaxKind = SyntaxKind::ERROR;

/// The kind of a token that is all of a refused type: a node's, which no other token has.
const REFUSED_TYPE: SyntaxKind = SyntaxKind::NULLABLE_TYPE;

/// The one of the types `refused`, in the order of the text, that `token` starts.
fn refused_at(refused: &[RefusedType], token: Ahead) -> Option<&RefusedType> {
    let at = refused.binary_search_by_key(&token.start, |ty| ty.written.start().into());
    at.ok().map(|at| &refused[at])
}
