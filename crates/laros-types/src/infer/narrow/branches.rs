//! What's known behind an `if` or a `match`: what is at the end of every branch that doesn't leave. Code that may not
//! run is such a branch too (Language specification → Expressions → is, rule 3).

use std::collections::{BTreeMap, BTreeSet};

use crate::decl::DeclDb;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::cases_left::Narrowed;
use super::{ChangedPlace, NarrowEnv, Place, one_of};

/// The end of a branch of an `if` or of an arm of a `match`.
pub(in crate::infer) struct End {
    known: NarrowEnv,
    assigned: BTreeSet<ChangedPlace>,
}

impl NarrowEnv {
    /// What's known where one of the two is.
    fn or(self, other: &Self, db: &dyn DeclDb, tested_as: &BTreeMap<Place, Ty>) -> Self {
        let one_of_both = |these: BTreeMap<Place, Narrowed>, others: &BTreeMap<Place, Narrowed>| {
            let both = these.into_iter().filter_map(|(place, this)| {
                let one = one_of(db, tested_as.get(&place), &this, others.get(&place)?)?;
                Some((place, one))
            });
            both.collect()
        };
        Self {
            active: one_of_both(self.active, &other.active),
            ended_by_loop: one_of_both(self.ended_by_loop, &other.ended_by_loop),
            ended_by_handler: one_of_both(self.ended_by_handler, &other.ended_by_handler),
        }
    }
}

impl InferCtx<'_> {
    /// Reads one of several branches as if no other had run: with what was known `before` them, and what a test says that
    /// `holds` in this one. Gives its type, and its end unless it always leaves.
    pub(in crate::infer) fn read_branch(
        &mut self,
        before: &NarrowEnv,
        holds: &[(Place, Narrowed)],
        read: impl FnOnce(&mut Self) -> Ty,
    ) -> (Ty, Option<End>) {
        let assigned_before = std::mem::take(&mut self.assigned);
        self.narrow = before.clone();
        self.narrow_by(holds);
        let ty = read(self);
        let end = End {
            known: std::mem::take(&mut self.narrow),
            assigned: std::mem::replace(&mut self.assigned, assigned_before),
        };
        let end = (ty != Ty::Never).then_some(end);
        (ty, end)
    }

    /// Goes on behind several branches with their `ends`, `None` for one that always leaves. What was known `before` them
    /// still is, but for what one of them assigned. What's known at the end of each one that goes on is known here too.
    /// Gives whether they all leave.
    pub(in crate::infer) fn go_on_behind(
        &mut self,
        before: NarrowEnv,
        ends: impl IntoIterator<Item = Option<End>>,
    ) -> bool {
        self.narrow = before;
        let mut known: Option<NarrowEnv> = None;
        let mut one_leaves = false;
        for end in ends {
            let Some(end) = end else {
                one_leaves = true;
                continue;
            };
            for changed in end.assigned {
                self.end_narrowing_of(Some(changed));
            }
            known = Some(match known {
                Some(known) => known.or(&end.known, self.db, &self.tested_as),
                None => end.known,
            });
        }
        let Some(known) = known else {
            return one_leaves;
        };
        // Where the branches together leave everything open, it says nothing. That's so for a wrong test too, of which
        // nobody knows what it leaves open, unless one of them leaves.
        let tested_as = &self.tested_as;
        let says = |(place, known): &(Place, Narrowed)| {
            let is_whole = |whole: &Ty| *known == Narrowed::to(whole.clone());
            let is_open = !one_leaves && known.ty.contains_unknown();
            !is_open && !tested_as.get(place).is_some_and(is_whole)
        };
        self.narrow.ended_by_loop.extend(known.ended_by_loop);
        let ended = known.ended_by_handler.into_iter().filter(says);
        self.narrow.ended_by_handler.extend(ended);
        for (place, known) in known.active.into_iter().filter(says) {
            self.narrow.apply(place, known);
        }
        false
    }

    /// Reads code that may not run, like the right side of a `??`, and gives its type. It's a branch like that of an `if`
    /// without an `else`: behind it holds what's known whether it ran or not. In front of it, a test says what `holds`
    /// where it runs.
    pub(in crate::infer) fn read_maybe(
        &mut self,
        holds: &[(Place, Narrowed)],
        read: impl FnOnce(&mut Self) -> Ty,
    ) -> Ty {
        let before = self.narrow.clone();
        let (ty, end) = self.read_branch(&before, holds, read);
        let skipped = End {
            known: before.clone(),
            assigned: BTreeSet::new(),
        };
        self.go_on_behind(before, [end, Some(skipped)]);
        ty
    }
}
