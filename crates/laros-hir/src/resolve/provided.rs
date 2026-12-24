//! The provided values a declaration's clauses name (Effects and contexts → Clauses): `Viewer` of
//! `requires Viewer` is a value in the body too. When the clause's type is found nowhere, its
//! error is the one, and each use of the name in the code the clause is for, as the value of
//! `Viewer.userId` or as the type of `Viewer v`, is `Unknown` with no error of its own.

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::BodyPart;

use crate::body::{Body, ClauseTypes, TypeRef, TypeRefId};

use super::ctx::ResolveCtx;

/// The names that the `requires` and `uses` clauses of the declaration whose signature body this
/// is give its body as values: a type's own, or the module's that a dotted one starts with.
#[must_use]
pub fn provided_names(signature: &Body) -> BTreeSet<Name> {
    provided_by(signature, &signature.signature_types.clauses)
        .cloned()
        .collect()
}

fn provided_by<'a>(
    body: &'a Body,
    clauses: &'a [ClauseTypes],
) -> impl Iterator<Item = &'a Name> + 'a {
    clauses
        .iter()
        .flat_map(|clause| match clause {
            ClauseTypes::Requires(types) | ClauseTypes::Uses(types) => types.as_slice(),
            // What a function reports and what a type parameter must fit are no values.
            ClauseTypes::Reports(_) | ClauseTypes::Where(_) => &[],
        })
        .filter_map(|&ty| provided_name(body, ty))
}

/// `Viewer` of `Viewer` and of `Viewer?`.
fn provided_name(body: &Body, mut ty: TypeRefId) -> Option<&Name> {
    loop {
        match &body.types[ty] {
            TypeRef::Nullable(inner) | TypeRef::Valueless(inner) => ty = *inner,
            TypeRef::Named { path, .. } => return path.segments.first(),
            TypeRef::Function { .. } | TypeRef::Missing => return None,
        }
    }
}

impl<'a> ResolveCtx<'a> {
    /// Resolves with `resolve` the code that `clauses` are for: a declaration's defaults and its
    /// attributes' arguments, and the block of a function in a body too. The types beside a clause
    /// in its signature are no code (Compiler → 10. The front end → Bodies): a missing one has
    /// its error there as well.
    pub(super) fn under_clauses(
        &mut self,
        clauses: &'a [ClauseTypes],
        resolve: impl FnOnce(&mut Self),
    ) {
        self.clauses_around.push(clauses);
        resolve(self);
        self.clauses_around.pop();
    }

    /// Whether `name`, found nowhere, is one that a clause the code is under names, whatever its
    /// first letter: the clause has the error. A type parameter is found there. A declaration's
    /// block is under the clauses of its signature, which is another body.
    pub(super) fn is_missing_in_a_clause(&self, name: &Name) -> bool {
        if self.is_type_param(name) {
            return false;
        }
        self.clauses_around
            .iter()
            .any(|clauses| provided_by(self.body, clauses).any(|provided| provided == name))
            || (self.at.part == BodyPart::Block
                && self
                    .project
                    .is_some_and(|project| project.provided_names().contains(name)))
    }
}
