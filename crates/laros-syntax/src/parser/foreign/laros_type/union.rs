//! Types joined by `|`: the one type they are, or the union Laros declares for them.

use std::collections::BTreeSet;

use crate::parser::foreign::laros_type::NAME;
use crate::parser::foreign::laros_type::pieces::{Kind, Written};
use crate::parser::foreign::laros_type::writer::Writer;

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
        self.declare(start);
        Written {
            first: self.push(NAME),
            kind: Kind::Name,
            nullable,
        }
    }

    /// Whether a type written from `start` on needs a declaration.
    pub(super) fn declares_since(&self, start: usize) -> bool {
        self.declares.is_some_and(|declared| declared >= start)
    }

    /// Notes that the type written from `start` on needs a declaration. Of several, the first counts.
    pub(super) fn declare(&mut self, start: usize) {
        if self.declares.is_none() || self.declares_since(start) {
            self.declares = Some(start);
        }
    }
}
