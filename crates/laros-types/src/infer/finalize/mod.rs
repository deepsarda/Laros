//! What the walk through a body found out, once every type is known. Giving an error its place and asking for a type that
//! nothing says are in files of their own.

mod emit;
mod open;

use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::T045;

use crate::decl::is_told;

use super::InferCtx;
use super::result::{BodyTypes, CatchBlockInfo};

impl InferCtx<'_> {
    /// What the walk through one body found out, with every type known: what nothing decided is `Unknown`.
    pub(in crate::infer) fn into_result(
        mut self,
    ) -> (BodyTypes, Vec<CatchBlockInfo>, Vec<Diagnostic>) {
        self.ask_for_open_type_args();
        self.types.instantiations = self.instantiate();
        self.types.each_ty(|ty| *ty = self.unifier.finalize_ty(ty));
        let too_large = self.types.expr_ty.iter().find(|(_, ty)| ty.is_too_large());
        if let Some((id, _)) = too_large
            && !is_told(&self.diagnostics)
        {
            self.emit_expr(id, T045 {});
        }
        (self.types, self.catch_blocks, self.diagnostics)
    }
}
