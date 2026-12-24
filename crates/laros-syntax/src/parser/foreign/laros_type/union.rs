//! Types joined by `|`: the one type they are, or the union Laros declares for them.

use std::collections::BTreeSet;

use laros_diagnostics::Code;

use crate::lexer::range_usize;
use crate::name_case::in_upper_camel_case;
use crate::parser::foreign::examples::union_example;
use crate::parser::foreign::laros_type::pieces::{Kind, Written};
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::laros_type::{Declared, NAME};

impl Writer<'_> {
    pub(super) fn end_member(&mut self) {
        if let Some(ty) = self.now.take() {
            self.innermost().members.push(ty);
        }
    }

    /// Ends the types joined at the cursor's place, which are one type.
    pub(super) fn end_union(&mut self) -> Option<Written> {
        self.end_member();
        let open = self.innermost();
        let start = open.start.take()?;
        let members = std::mem::take(&mut open.members);
        let nullable = std::mem::take(&mut open.nullable);
        let ty = match members[..] {
            [] => Written {
                first: self.push("string"),
                kind: Kind::OfLanguage,
                nullable,
            },
            [only] => only,
            _ => self.join(&members, start),
        };
        Some(Written {
            nullable: ty.nullable || nullable,
            ..ty
        })
    }

    /// The type that the several `members` written from `start` on are: the one they all are, or
    /// the name of a union of them.
    fn join(&mut self, members: &[Written], start: usize) -> Written {
        let nullable = members.iter().any(|ty| ty.nullable);
        let mut texts = Vec::new();
        for ty in members.iter().rev() {
            texts.push(self.take_text(ty.first));
        }
        let mut seen = BTreeSet::new();
        let mut distinct = Vec::new();
        for (at, (ty, text)) in members.iter().zip(texts.into_iter().rev()).enumerate() {
            let written = match ty.kind {
                Kind::OneValue(token) => self.text_of(self.tokens[token]).to_owned(),
                Kind::NoMember if text == NAME => format!("{NAME} {at}"), // each is a record
                _ => text.clone(),
            };
            if seen.insert(written) {
                distinct.push((ty.kind, text));
            }
        }
        if distinct.len() == 1
            && let Some((kind, text)) = distinct.pop()
        {
            let first = self.push(text);
            return Written {
                first,
                kind,
                nullable,
            };
        }
        // One of them needs a declaration of its own: then only the form of the union is told.
        let cases = if self.declares_since(start) {
            None
        } else {
            self.members_of_union(&distinct)
        };
        let end = self.tokens[self.read - 1].end;
        self.declare(Declared {
            code: Code::S153,
            written: range_usize(start, end),
            example: union_example(NAME, &cases.unwrap_or_default()),
            values: type_of_values(&distinct),
        });
        Written {
            first: self.push(NAME),
            kind: Kind::Name,
            nullable,
        }
    }

    /// `types` as a union's members, unless one can't be.
    fn members_of_union(&self, types: &[(Kind, String)]) -> Option<Vec<String>> {
        let members: Vec<String> = types
            .iter()
            .map(|(kind, text)| match kind {
                Kind::OfLanguage | Kind::Other => Some(text.clone()),
                Kind::Name => Some(format!("type {text}")),
                Kind::Function => Some(format!("type ({text})")),
                Kind::OneValue(token) => in_upper_camel_case(self.text_of(self.tokens[*token])),
                Kind::NoMember => None,
            })
            .collect::<Option<_>>()?;
        let distinct: BTreeSet<&String> = members.iter().collect();
        (distinct.len() == members.len()).then_some(members)
    }

    /// Whether a type written from `start` on needs a declaration.
    pub(super) fn declares_since(&self, start: usize) -> bool {
        self.declares
            .as_ref()
            .is_some_and(|declared| usize::from(declared.written.start()) >= start)
    }

    /// Notes that a type needs to be `declared`. The first of several is the one a message is about.
    pub(super) fn declare(&mut self, declared: Declared) {
        if self.declares.is_none() || self.declares_since(declared.written.start().into()) {
            self.declares = Some(declared);
        }
    }
}

/// The type that the values have which `types` are, where each is one value.
fn type_of_values(types: &[(Kind, String)]) -> Option<&'static str> {
    let is_all = |name: &str| {
        let mut types = types.iter();
        types.all(|(kind, text)| matches!(kind, Kind::OneValue(_)) && text == name)
    };
    ["string", "number"].into_iter().find(|name| is_all(name))
}
