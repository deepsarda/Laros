//! What a store has for the code that uses it: `Theme.mode` and `Theme.toggle()` (Language specification →
//! Declarations → Stores). Its block says so, and writes the type of each: of a value before its name, of a
//! function before its `{`. What's inside a function isn't read, so an edit there leaves the answer as it was, and
//! nothing that uses the store is checked again.

use laros_base::ItemKey;
use laros_diagnostics::{BodyPart, BodyRef};
use laros_hir::{Body, BodyResolution, InnerBody, LocalId, LocalOrigin, Stmt, TypeRefId};

use crate::ty::Ty;

use super::DeclDb;
use super::lower_ty::lower_body_type_ref;
use super::signature::ParamSig;
use super::type_decl::{StoreFunctionDecl, StoreValueDecl, TypeDecl, TypeDeclKind};

/// The [`TypeDecl`] of the store `key`, from its own block `body` and the names in it. `None` if there's no such
/// store.
#[must_use]
pub fn compute_store_decl(
    db: &dyn DeclDb,
    key: &ItemKey,
    body: &Body,
    names: &BodyResolution,
) -> Option<TypeDecl> {
    db.item(key)?;
    let body_ref = BodyRef {
        item: key.clone(),
        part: BodyPart::Block,
    };
    // `infer` of the store reads the same types, and reports what's wrong with one.
    let mut reported_there = Vec::new();
    let mut lower = |ty: TypeRefId| {
        let at = body_ref.clone();
        lower_body_type_ref(db, at, body, names, &[], ty, &mut reported_there)
    };

    let mut values = Vec::new();
    let mut functions = Vec::new();
    let mut has_lost_part = false;
    for &stmt in &body.blocks[body.root].stmts {
        if let Stmt::Value {
            kind, ty, local, ..
        } = body.stmts[stmt]
        {
            let name = body.locals[local].name.clone();
            has_lost_part |= name.is_missing();
            let ty = lower(ty);
            values.push(StoreValueDecl { name, kind, ty });
        } else if let Stmt::Function(function) = body.stmts[stmt]
            && let function = &body.inner[function]
            && let Some(name) = &function.name
        {
            has_lost_part |= name.is_missing();
            functions.push(StoreFunctionDecl {
                name: name.clone(),
                params: params_of(body, function, &mut lower),
                return_ty: function.return_type.map_or(Ty::Unknown, &mut lower),
            });
        } else {
            // Nothing else may stand here, so it has its error, and may be what a name means.
            has_lost_part = true;
        }
    }

    Some(TypeDecl {
        kind: TypeDeclKind::Store { values, functions },
        has_lost_part,
        diagnostics: Vec::new(),
    })
}

fn params_of(
    body: &Body,
    function: &InnerBody,
    mut lower: impl FnMut(TypeRefId) -> Ty,
) -> Vec<ParamSig> {
    let has_default = |param: LocalId| function.param_defaults.iter().any(|&(it, _)| it == param);
    let params = function.params.iter().map(|&(param, ty)| ParamSig {
        name: body.locals[param].name.clone(),
        ty: lower(ty),
        has_default: has_default(param),
        is_lost: matches!(body.locals[param].origin, LocalOrigin::LostParam { .. }),
    });
    params.collect()
}
