//! What stands in the `< >` of a written type: how many types, and which ones where not every type goes.

use std::sync::Arc;

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::messages::{T001, T002, T010};
use laros_diagnostics::{Arg, Diagnostic};
use laros_hir::{Body, BodyResolution, Resolution, StdId, TypeRef, TypeRefId};

use crate::cases::Union;
use crate::fits::is_std_named;
use crate::library::{is_written_with_braces, members_of};
use crate::packages::imported_type;
use crate::ty::{AdtTy, Ty, TypeDefId, print_ty};

use super::DeclDb;
use super::lower_ty::{TyLowerCtx, resolve_namespace_item};
use super::signature::TypeParamSig;
use super::type_decl::TypeDeclKind;
use super::written::at_type;

impl TyLowerCtx<'_> {
    /// Checks the type arguments of the library's `of`, written as `args` and lowered to `lowered`. A wrong one is
    /// `Unknown` from here on, so that nothing else is said about it.
    pub(super) fn check_args(&mut self, of: StdId, args: &[TypeRefId], lowered: &mut [Ty]) {
        for (n, (ty, &at)) in lowered.iter_mut().zip(args).enumerate() {
            // `Money<Currency.Usd>`: here a currency is written bare (rule 2).
            if of == StdId::MONEY
                && is_currency(ty)
                && let TypeRef::Named { path, .. } = &self.body.types[at]
                && let [of, name] = &path.segments[..]
            {
                let (name, of) = (name.clone(), of.clone());
                self.emit_body(T002::Alone { name, of }, at);
            }
            let expected = match (of.name(), n) {
                _ if matches!(ty, Ty::Param(_)) || ty.contains_unknown() => continue,
                // One currency, or `Currency` (Types → Money and Currency, rule 1).
                ("Money", _) if !is_currency(ty) => "Currency",
                // What a metric counts by, and what it measures (API reference → 16.2 Metrics).
                ("Counter" | "Gauge" | "Histogram", 0) if !is_label_record(ty) => "record",
                ("Gauge" | "Histogram", 1) if !is_measured(ty) => "number",
                _ => continue,
            };
            if let Some(found) = self.body.written_type(at) {
                let [found, expected] = [found.as_str(), expected].map(|ty| Arg::Ty(ty.into()));
                self.emit_body(T010::Mismatch { found, expected }, at);
                *ty = Ty::Unknown;
            }
        }
    }

    /// Lowers the type of a part of something: a field, a member of a union, a type in `< >`. None of them is an
    /// `Owned` (Types → Owned values).
    pub(super) fn lower_part(&mut self, ty_id: TypeRefId) -> Ty {
        let ty = self.lower(ty_id);
        if matches!(ty.behind_null(), Ty::Owned(_)) {
            self.emit_body(T001::OwnedIsAPart {}, ty_id);
            return Ty::Unknown;
        }
        ty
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

/// Checks the fields of the record by which the metric `key`, a `ty`, counts: each only has a few values, so that none
/// can say who someone is (API reference → 16.2 Metrics).
pub(super) fn check_labels(db: &dyn DeclDb, key: &ItemKey, ty: &Ty, out: &mut Vec<Diagnostic>) {
    let body = db.signature_body(key);
    let written = body.signature_types.declared.map(|ty| &body.types[ty]);
    let kinds = ["Counter", "Gauge", "Histogram"];
    if kinds.iter().any(|name| is_std_named(ty, name))
        && let Some(TypeRef::Named { args, .. }) = written
        && let (Some(&at), Ty::Adt(metric)) = (args.first(), ty)
        && let Some(labels @ Ty::Adt(record)) = metric.args.first()
        && let Some(decl) = record.def.key().and_then(|key| db.type_decl(key))
        && let TypeDeclKind::Record { fields, .. } = &decl.kind
    {
        let is_a_label = |ty: &Ty| {
            let has_few =
                |it: Union| it.has_lost_case() || it.cases().all(|case| case.holds_nothing(db));
            *ty == Ty::BOOLEAN || ty.contains_unknown() || Union::of(db, ty).is_some_and(has_few)
        };
        for field in fields {
            let ty = field.ty.subst_params(&record.args);
            if !is_a_label(&ty) {
                let (labels, ty) = (Arg::Ty(print_ty(labels)), Arg::Ty(print_ty(&ty)));
                let field = field.name.clone();
                let error = T010::NotALabel { labels, field, ty };
                out.push(at_type(key, error.into(), at));
                break;
            }
        }
    }
}

fn is_currency(ty: &Ty) -> bool {
    members_of(ty).is_some_and(|(def, _)| def.is_std(StdId::CURRENCY))
}

/// Whether `ty` is a record that code can write, or `void`, for a metric without labels.
fn is_label_record(ty: &Ty) -> bool {
    let Ty::Adt(adt) = ty else {
        return *ty == Ty::Void;
    };
    let kind = adt.def.key().map(|key| key.kind);
    kind == Some(ItemKind::Record) && is_written_with_braces(&adt.def)
}

fn is_measured(ty: &Ty) -> bool {
    let types = ["Duration", "Size", "Percent", "Money"];
    *ty == Ty::NUMBER || types.iter().any(|name| is_std_named(ty, name))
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

/// The type of a package that a literal names without its type arguments, `Column` in `Column { title: "Id" }`, with the
/// type parameters that this leaves open. One that an alias says isn't: the `Row` of a `RowColumn`.
pub(crate) fn generic_object_of_literal(
    db: &dyn DeclDb,
    body: &Body,
    resolution: &BodyResolution,
    ty_id: TypeRefId,
) -> Option<(Arc<AdtTy>, Vec<TypeParamSig>)> {
    let TypeRef::Named { path, args } = &body.types[ty_id] else {
        return None;
    };
    let named = resolution.type_resolutions.get(ty_id);
    let Some(Resolution::External(binding)) = named.filter(|_| args.is_empty()) else {
        return None;
    };
    let Ty::Adt(adt) = imported_type(db, binding, path.segments.get(1..)?)? else {
        return None;
    };
    let mut open = db.signature(adt.def.key()?).type_params().to_vec();
    open.retain(|param| {
        let by_default = param.left_open.as_ref();
        let by_default = by_default.map(|ty| ty.subst_params(&adt.args));
        by_default.as_ref() == adt.args.get(param.id.0 as usize)
    });
    (!open.is_empty()).then_some((adt, open))
}
