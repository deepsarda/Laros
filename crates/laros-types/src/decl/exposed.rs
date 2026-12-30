//! What an exposed function may take and return: Laros checks what a browser sends by its type, so the type has to be a
//! real one (Language specification → Types → Where a type parameter can't go).

use laros_base::ItemKey;
use laros_diagnostics::{Diagnostic, messages::T038};
use laros_hir::Body;

use super::runs::Runs;
use super::signature::FnSig;
use super::written::at_type;

/// Reports the first type of the exposed function `key` that mentions a type parameter. One error is enough: they all
/// go away with the parameter.
pub(super) fn check_exposed(key: &ItemKey, sig: &FnSig, body: &Body, out: &mut Vec<Diagnostic>) {
    let Some(function) = key.name.ident().filter(|_| sig.runs == Runs::Exposed) else {
        return;
    };
    let written = &body.signature_types;
    let params = sig.params.iter().map(|it| &it.ty).zip(&written.params);
    let mut types = params.chain(std::iter::once(&sig.return_ty).zip(&written.returns));
    let found = types.find_map(|(ty, written)| Some((ty.first_param()?, written)));
    if let Some((param, written)) = found
        && let Some(param) = sig.type_params.get(param.0 as usize)
    {
        let (function, param) = (function.clone(), param.name.clone());
        out.push(at_type(
            key,
            T038::Exposed { function, param }.into(),
            *written,
        ));
    }
}
