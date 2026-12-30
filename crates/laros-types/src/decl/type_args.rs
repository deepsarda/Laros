//! What stands in the `< >` of a written type: how many types, and which ones where not every type goes.

use laros_base::ItemKind;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T001, T010};
use laros_hir::{Body, BodyResolution, Resolution, StdId, TypeRef, TypeRefId};

use crate::library::{is_written_with_braces, members_of};
use crate::ty::{Ty, TypeDefId};

use super::DeclDb;
use super::lower_ty::{TyLowerCtx, resolve_namespace_item};

impl TyLowerCtx<'_> {
    /// Checks the type arguments of the library's `of`, written as `args` and lowered to `lowered`. A wrong one is
    /// `Unknown` from here on, so that nothing else is said about it.
    pub(super) fn check_args(&mut self, of: StdId, args: &[TypeRefId], lowered: &mut [Ty]) {
        // Its type argument is one currency, or `Currency` (Types → Money and Currency, rule 1).
        if of == StdId::MONEY
            && let ([currency], [at]) = (lowered, args)
            && !matches!(currency, Ty::Param(_))
            && !currency.contains_unknown()
            && members_of(currency).is_none_or(|(def, _)| !def.is_std(StdId::CURRENCY))
            && let Some(found) = self.body.written_type(*at)
        {
            let [found, expected] = [found.as_str(), "Currency"].map(|ty| Arg::Ty(ty.into()));
            self.emit_body(T010::Mismatch { found, expected }, *at);
            *currency = Ty::Unknown;
        }
    }

    pub(super) fn emit_arity_error(
        &mut self,
        ty_id: TypeRefId,
        name: String,
        min: usize,
        max: usize,
        found: usize,
    ) {
        if max == 0 {
            self.emit_body(
                T001::TakesNone {
                    name,
                    count: Arg::Count(found as u32),
                },
                ty_id,
            );
        } else {
            let expected = if min == max {
                if min == 1 {
                    "1 type".to_owned()
                } else {
                    format!("{min} types")
                }
            } else {
                format!("{min} to {max} types")
            };
            self.emit_body(
                T001::Range {
                    name,
                    expected,
                    found: Arg::Count(found as u32),
                },
                ty_id,
            );
        }
    }
}

/// The generic record that a literal names without its type arguments: `Page` in `Page { items: users }`.
pub fn generic_record_of_literal(
    db: &dyn DeclDb,
    body: &Body,
    resolution: &BodyResolution,
    ty_id: TypeRefId,
) -> Option<TypeDefId> {
    let TypeRef::Named { path, args } = &body.types[ty_id] else {
        return None;
    };
    let named = resolution.type_resolutions.get(ty_id)?;
    let def = match named {
        Resolution::Item(key) => TypeDefId::Item(key.clone()),
        Resolution::Std(id) => TypeDefId::Std(*id),
        Resolution::External(binding) => {
            TypeDefId::Item(resolve_namespace_item(db, binding, &path.segments)?)
        }
        Resolution::Local(_)
        | Resolution::TypeParam(_)
        | Resolution::SelfType
        | Resolution::Currency(_)
        | Resolution::CaseWaiting
        | Resolution::FieldWaiting
        | Resolution::Unknown => return None,
    };
    let key = def.key()?;
    let is_record = key.kind == ItemKind::Record && is_written_with_braces(&def);
    let is_generic = is_record && !db.signature(key).type_params().is_empty();
    (args.is_empty() && is_generic).then_some(def)
}
