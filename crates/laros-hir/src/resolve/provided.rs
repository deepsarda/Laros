//! The provided values a declaration's clauses name (Effects and contexts → Clauses): `Viewer` of
//! `requires Viewer` is a value in the body too. When the clause's type is found nowhere, its
//! error is the one, and each `Viewer.userId` in the code the clause is for is `Unknown` with no
//! error of its own.

use std::collections::BTreeSet;

use laros_base::Name;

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

impl ResolveCtx<'_> {
    /// Whether `name`, found nowhere, is one that a clause of the declaration, or of a function
    /// around the code, names: the clause has the error. A type parameter is found there, and a
    /// provided value has its type's name, so it starts with a capital letter.
    pub(super) fn is_missing_in_a_clause(&self, name: &Name) -> bool {
        if !name.is_capitalized() || self.is_type_param(name) {
            return false;
        }
        let around = self.clauses_around.iter().copied();
        around
            .chain([self.body.signature_types.clauses.as_slice()])
            .any(|clauses| provided_by(self.body, clauses).any(|provided| provided == name))
            || self
                .project
                .is_some_and(|project| project.provided_names().contains(name))
    }
}
