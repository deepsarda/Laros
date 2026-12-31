//! Providers that need each other, so none of them can go first (Language specification → Effects and contexts →
//! requires, rule 6).

use std::collections::BTreeSet;

use laros_base::{ItemKey, Name};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, Link, Message, NoteId, messages::A002};
use laros_hir::ClauseTypes;

use crate::ty::Ty;

use super::DeclDb;
use super::lower_ty::signature_body_ref;
use super::once_per_app::OncePerApp;
use super::provided::Clauses;

/// A provider, by its place in the list of all, and which of the values that it names leads on from it.
type Step = (usize, usize);

impl OncePerApp {
    /// The error of each circle, at the provider in it that's written first, with the shortest way round.
    #[must_use]
    pub fn circles(&self, db: &dyn DeclDb) -> Vec<Diagnostic> {
        let mut told = BTreeSet::new();
        let mut errors = Vec::new();
        for first in 0..self.clauses.len() {
            if told.contains(&first) {
                continue;
            }
            if let Some(way) = self.way_back_to(first) {
                told.extend(way.iter().map(|&(provider, _)| provider));
                errors.extend(self.error_of(db, &way));
            }
        }
        errors
    }

    fn way_back_to(&self, first: usize) -> Option<Vec<Step>> {
        let mut seen = BTreeSet::new();
        // Each provider that the way gets to, with the place in this list of the one before it, and the step from there.
        let mut found: Vec<(usize, Option<(usize, Step)>)> = vec![(first, None)];
        let mut at = 0;
        while let Some(&(provider, _)) = found.get(at) {
            for (nth, value) in self.clauses[provider].named().enumerate() {
                let mut providers = self.clauses.iter();
                let Some(next) = providers.position(|it| it.gives(value)) else {
                    continue;
                };
                let step = Some((at, (provider, nth)));
                if next == first {
                    let mut way = Vec::new();
                    let mut last = step;
                    while let Some((before, step)) = last {
                        way.push(step);
                        last = found[before].1;
                    }
                    way.reverse();
                    return Some(way);
                }
                if seen.insert(next) {
                    found.push((next, step));
                }
            }
            at += 1;
        }
        None
    }

    fn error_of(&self, db: &dyn DeclDb, way: &[Step]) -> Option<Diagnostic> {
        let &(first, nth) = way.first()?;
        let first = &self.clauses[first];
        let function = name_of(&first.provider);
        let value = first.of.name();
        let steps = way.iter();
        let steps = steps.filter_map(|&(it, nth)| self.clauses[it].named_at(db, nth));
        let at = first.named_at(db, nth)?.at;
        if way.len() == 1 {
            return Some(Diagnostic::new(A002::Itself { function, value }, at));
        }
        let Some(Ty::Adt(needs)) = first.named().nth(nth).map(Ty::behind_null) else {
            return None;
        };
        let needs = needs.def.name();
        let error: Message = A002::Circle {
            function,
            needs,
            value,
        }
        .into();
        Some(Diagnostic::new(error, at).with_chain(steps.collect::<Vec<Link>>()))
    }
}

impl Clauses {
    /// The values that it needs first: those behind `requires`, then those behind `uses`.
    fn named(&self) -> impl Iterator<Item = &Ty> {
        self.requires.iter().chain(&self.uses)
    }

    fn gives(&self, value: &Ty) -> bool {
        matches!(value.behind_null(), Ty::Adt(value) if value.def == self.of)
    }

    /// Where the one at `nth` of [`Self::named`] stands.
    fn named_at(&self, db: &dyn DeclDb, nth: usize) -> Option<Link> {
        let signature = db.signature_body(&self.provider);
        let clauses = signature.signature_types.clauses.iter();
        let required = clauses.clone().filter_map(|clause| match clause {
            ClauseTypes::Requires(types) => Some(types),
            ClauseTypes::Uses(_) | ClauseTypes::Reports(_) | ClauseTypes::Where(_) => None,
        });
        let used = clauses.filter_map(|clause| match clause {
            ClauseTypes::Uses(types) => Some(types),
            ClauseTypes::Requires(_) | ClauseTypes::Reports(_) | ClauseTypes::Where(_) => None,
        });
        let written = required.chain(used).flatten().nth(nth)?;
        let at = Anchor::Body {
            body: signature_body_ref(&self.provider),
            node: BodyNode::Type(written.into_raw()),
        };
        let name = name_of(&self.provider);
        let note = Arg::Note(NoteId::StandsIn, [name.into()].into());
        Some(Link { at, note })
    }
}

fn name_of(item: &ItemKey) -> Name {
    item.name.ident().cloned().unwrap_or_else(Name::missing)
}
