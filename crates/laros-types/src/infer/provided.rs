//! A provided value, which code reads by the name of its type (Language specification → Effects and contexts →
//! Clauses).

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::ty::Ty;

use super::InferCtx;

impl InferCtx<'_> {
    /// The type of the provided value that has the type `ty`. Under `uses Viewer?` it's a `Viewer?`, since nobody
    /// may be signed in.
    pub(super) fn type_of_provided(&self, ty: Ty) -> Ty {
        let nullable = Ty::nullable(ty.clone());
        if self.is_used(|used| *used == nullable) {
            nullable
        } else {
            ty
        }
    }

    /// Whether a `uses` of the function names a type that isn't known. That has its error there, and a name in the
    /// body that isn't known either may be the same one.
    pub(super) fn uses_an_unknown_type(&self) -> bool {
        self.is_used(Ty::contains_unknown)
    }

    fn is_used(&self, is_it: impl Fn(&Ty) -> bool) -> bool {
        let signature = self.db.signature(self.item);
        matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.uses.iter().any(is_it))
    }
}
