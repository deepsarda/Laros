//! Declaration `signature` query — references other types strictly by [`TypeDefId`], never
//! expanding their fields or union members (the `signature` Salsa firewall).

use std::collections::BTreeMap;

use laros_base::{ItemKey, Name};
use laros_diagnostics::{BodyRef, Diagnostic};
use laros_hir::{
    Body, BodyResolution, ClauseTypes, FileKind, InnerBody, Item, ItemKind, LocalId, LocalOrigin,
    Resolution, Signature, TypeRef, TypeRefId,
};

use crate::library::type_params_of;
use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::DeclDb;
use super::lower_ty::{TyLowerCtx, resolve_namespace_item, signature_body_ref};
use super::runs::Runs;

/// A generic type parameter declared on a function, record, union, or component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeParamSig {
    pub id: TypeParamId,
    pub name: Name,
    /// What it is where nothing in a call says it. `None` in Laros, which wants to be told then; a package's
    /// always has one.
    pub left_open: Option<Ty>,
}

/// A `where T is Interface` constraint in a function's signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConstraintSig {
    pub param: TypeParamId,
    pub param_name: Name,
    pub interface: Option<TypeDefId>,
    pub interface_name: Name,
    /// Index of the interface `TypeRef` inside the signature body, for diagnostics.
    pub interface_ty_ref: TypeRefId,
}

/// A parameter in a function, component, page, layout, or tag signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParamSig {
    pub name: Name,
    pub ty: Ty,
    pub has_default: bool,
    pub is_lost: bool,
}

impl ParamSig {
    /// Whether it's the one that `name` means. Two names that are missing are two mistakes, and not the same name.
    #[must_use]
    pub fn is_called(&self, name: &Name) -> bool {
        !name.is_missing() && self.name == *name
    }
}

/// Signature of a `function`, `impl` method, or `interface` method.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FnSig {
    pub runs: Runs,
    pub type_params: Vec<TypeParamSig>,
    pub params: Vec<ParamSig>,
    pub return_ty: Ty,
    pub constraints: Vec<ConstraintSig>,
    pub requires: Vec<Ty>,
    pub uses: Vec<Ty>,
    pub reports: Vec<Ty>,
}

/// Signature of a `component`, `page`, or `layout`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CallableSig {
    pub type_params: Vec<TypeParamSig>,
    pub params: Vec<ParamSig>,
    pub requires: Vec<Ty>,
    pub uses: Vec<Ty>,
}

/// Position-free, Salsa-free signature of one declaration.
///
/// Firewall invariant: for `Record`, `Union`, `Newtype`, `Interface`, and `Collection`, field and
/// member types live strictly in [`TypeDecl`](super::TypeDecl), never here.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemSignatureKind {
    Function(FnSig),
    Component(CallableSig),
    Page(CallableSig),
    Layout(CallableSig),
    Record {
        type_params: Vec<TypeParamSig>,
    },
    Union {
        type_params: Vec<TypeParamSig>,
    },
    Newtype,
    Interface,
    Collection,
    Tag {
        params: Vec<ParamSig>,
    },
    Impl {
        interface: Option<TypeDefId>,
        target_def: Option<TypeDefId>,
        target: Ty,
    },
    Constant {
        ty: Ty,
    },
    Cookie {
        ty: Ty,
    },
    Metric {
        ty: Ty,
    },
    Session {
        ty: Ty,
    },
    Store,
    Config {
        /// The type of each `env` entry, by its name.
        env: BTreeMap<Name, Ty>,
    },
    Tokens,
    Theme,
    Test,
    Setup,
    Missing,
}

/// Complete cached result of `signature(item)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ItemSignature {
    pub kind: ItemSignatureKind,
    /// Whether it has an attribute or a default, whose code `infer` checks. Only then does `infer` read the
    /// signature's body, which also changes with the type of each field.
    pub has_code: bool,
    /// Diagnostics emitted while lowering written types in this declaration's signature header.
    pub diagnostics: Vec<Diagnostic>,
}

impl ItemSignature {
    /// Returns the number of generic type parameters declared on this item.
    #[must_use]
    pub fn type_param_count(&self) -> usize {
        self.type_params().len()
    }

    /// The generic type parameters declared on this item.
    #[must_use]
    pub fn type_params(&self) -> &[TypeParamSig] {
        match &self.kind {
            ItemSignatureKind::Function(sig) => &sig.type_params,
            ItemSignatureKind::Component(sig)
            | ItemSignatureKind::Page(sig)
            | ItemSignatureKind::Layout(sig) => &sig.type_params,
            ItemSignatureKind::Record { type_params }
            | ItemSignatureKind::Union { type_params } => type_params,
            ItemSignatureKind::Newtype
            | ItemSignatureKind::Interface
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Impl { .. }
            | ItemSignatureKind::Constant { .. }
            | ItemSignatureKind::Cookie { .. }
            | ItemSignatureKind::Metric { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => &[],
        }
    }

    /// What its `requires` names, and what its `uses` does.
    #[must_use]
    pub fn requires_and_uses(&self) -> (&[Ty], &[Ty]) {
        if let ItemSignatureKind::Function(sig) = &self.kind {
            (&sig.requires, &sig.uses)
        } else if let ItemSignatureKind::Component(sig)
        | ItemSignatureKind::Page(sig)
        | ItemSignatureKind::Layout(sig) = &self.kind
        {
            (&sig.requires, &sig.uses)
        } else {
            (&[], &[])
        }
    }

    /// If this is an `impl` item, returns its resolved target [`TypeDefId`].
    #[must_use]
    pub fn impl_target(&self) -> Option<&TypeDefId> {
        match &self.kind {
            ItemSignatureKind::Impl { target_def, .. } => target_def.as_ref(),
            ItemSignatureKind::Function(_)
            | ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
            | ItemSignatureKind::Record { .. }
            | ItemSignatureKind::Union { .. }
            | ItemSignatureKind::Newtype
            | ItemSignatureKind::Interface
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Constant { .. }
            | ItemSignatureKind::Cookie { .. }
            | ItemSignatureKind::Metric { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => None,
        }
    }
}

/// Computes the Salsa-free [`ItemSignature`] for `key`, whose file is of the kind `file`.
#[must_use]
pub fn compute_signature(db: &dyn DeclDb, key: &ItemKey, file: FileKind) -> ItemSignature {
    let Some(item) = db.item(key) else {
        return ItemSignature {
            kind: ItemSignatureKind::Missing,
            has_code: false,
            diagnostics: Vec::new(),
        };
    };

    let sig_body = db.signature_body(key);
    let sig_res = db.signature_resolution(key);
    let mut diagnostics = Vec::new();
    let body_ref = signature_body_ref(key);

    let type_params_names = sig_body.type_params.clone();
    let type_params = numbered(&type_params_names);

    let mut ctx = TyLowerCtx {
        db,
        body_ref,
        body: &sig_body,
        resolution: &sig_res,
        type_params: &type_params_names,
        prop: None,
        diagnostics: &mut diagnostics,
    };

    let kind = match key.kind {
        ItemKind::Function => {
            let return_ty = sig_body
                .signature_types
                .returns
                .map_or(Ty::Unknown, |r| ctx.lower(r));
            let params = lower_params(&item, &mut ctx);
            let (constraints, requires, uses, reports) =
                lower_clauses(&sig_body.signature_types.clauses, &mut ctx);
            ItemSignatureKind::Function(FnSig {
                runs: Runs::of(file, &item),
                type_params,
                params,
                return_ty,
                constraints,
                requires,
                uses,
                reports,
            })
        }
        ItemKind::Component => {
            ItemSignatureKind::Component(lower_callable(&item, type_params, &mut ctx))
        }
        ItemKind::Page => ItemSignatureKind::Page(lower_callable(&item, type_params, &mut ctx)),
        ItemKind::Layout => ItemSignatureKind::Layout(lower_callable(&item, type_params, &mut ctx)),
        ItemKind::Record => ItemSignatureKind::Record { type_params },
        ItemKind::Union => ItemSignatureKind::Union { type_params },
        ItemKind::Newtype => ItemSignatureKind::Newtype,
        ItemKind::Interface => ItemSignatureKind::Interface,
        ItemKind::Collection => ItemSignatureKind::Collection,
        ItemKind::Tag => ItemSignatureKind::Tag {
            params: lower_params(&item, &mut ctx),
        },
        ItemKind::Impl => {
            let interface = sig_body
                .signature_types
                .interface
                .and_then(|ty_id| resolve_def(db, &sig_body, &sig_res, ty_id));
            let target_ty_ref = sig_body.signature_types.declared;
            let (target_def, target) = target_ty_ref.map_or((None, Ty::Unknown), |ty_id| {
                // `impl` headers forbid `<T>` (enforced by `S114`), so resolve the bare target
                // name directly without running `T001` arity checks. Avoid emitting duplicate
                // `T002` when `F061` or `T005` already handles built-in/external/non-type targets.
                let def = resolve_def(db, &sig_body, &sig_res, ty_id);
                let ty = match def.clone() {
                    Some(TypeDefId::Item(k))
                        if matches!(
                            k.kind,
                            ItemKind::Record | ItemKind::Union | ItemKind::Newtype
                        ) =>
                    {
                        let param_count = ctx.db.signature(&k).type_param_count();
                        let args: Box<[Ty]> = (0..param_count)
                            .map(|i| Ty::Param(TypeParamId(i as u32)))
                            .collect();
                        Ty::adt(TypeDefId::Item(k), args)
                    }
                    _ => Ty::Unknown,
                };
                (def, ty)
            });
            ItemSignatureKind::Impl {
                interface,
                target_def,
                target,
            }
        }
        ItemKind::Constant => ItemSignatureKind::Constant {
            ty: sig_body
                .signature_types
                .declared
                .map_or(Ty::Unknown, |r| ctx.lower(r)),
        },
        ItemKind::Cookie => ItemSignatureKind::Cookie {
            ty: sig_body
                .signature_types
                .declared
                .map_or(Ty::Unknown, |r| ctx.lower(r)),
        },
        ItemKind::Metric => ItemSignatureKind::Metric {
            ty: sig_body
                .signature_types
                .declared
                .map_or(Ty::Unknown, |r| ctx.lower(r)),
        },
        ItemKind::Session => ItemSignatureKind::Session {
            // `session` headers take only a bare type name (type arguments are already rejected
            // with `S112` and stripped by the parser), so avoid emitting a contradictory `T001`.
            ty: sig_body
                .signature_types
                .declared
                .map_or(Ty::Unknown, |ty_id| lower_session_target(ty_id, &mut ctx)),
        },
        ItemKind::Store => ItemSignatureKind::Store,
        ItemKind::Config => {
            let mut env = BTreeMap::new();
            let entries = item.signature.env_entries().into_iter();
            for (entry, &ty) in entries.zip(&sig_body.signature_types.env) {
                let ty = ctx.lower(ty);
                env.entry(entry.name.clone()).or_insert(ty);
            }
            ItemSignatureKind::Config { env }
        }
        ItemKind::Tokens => ItemSignatureKind::Tokens,
        ItemKind::Theme => ItemSignatureKind::Theme,
        ItemKind::Test => ItemSignatureKind::Test,
        ItemKind::Setup => ItemSignatureKind::Setup,
    };

    ItemSignature {
        kind,
        has_code: !sig_body.signature_entries.is_empty(),
        diagnostics,
    }
}

/// The signature of `inner`, a function inside `body`. `type_params` are all that it sees: those of the
/// functions around it, and then its own.
pub fn signature_of_inner(
    db: &dyn DeclDb,
    body_ref: BodyRef,
    (body, resolution): (&Body, &BodyResolution),
    type_params: &[Name],
    inner: &InnerBody,
    diagnostics: &mut Vec<Diagnostic>,
) -> FnSig {
    let mut ctx = TyLowerCtx {
        db,
        body_ref,
        body,
        resolution,
        type_params,
        diagnostics,
        prop: None,
    };
    let params = inner.params.iter().map(|&(local, ty)| {
        let mut defaults = inner.param_defaults.iter();
        lower_param(local, ty, defaults.any(|(of, _)| *of == local), &mut ctx)
    });
    let params = params.collect();
    let returns = inner.return_type;
    let return_ty = returns.map_or(Ty::Unknown, |ty| ctx.lower(ty));
    let (constraints, requires, uses, reports) = lower_clauses(&inner.clauses, &mut ctx);
    FnSig {
        runs: Runs::Caller,
        type_params: numbered(type_params),
        params,
        return_ty,
        constraints,
        requires,
        uses,
        reports,
    }
}

/// Type parameters are told apart by their place among those that a function sees.
fn numbered(names: &[Name]) -> Vec<TypeParamSig> {
    let ids = (0..).map(TypeParamId).zip(names);
    ids.map(|(id, name)| TypeParamSig {
        id,
        name: name.clone(),
        left_open: None,
    })
    .collect()
}

fn lower_param(
    local: LocalId,
    ty: TypeRefId,
    has_default: bool,
    ctx: &mut TyLowerCtx<'_>,
) -> ParamSig {
    let local = &ctx.body.locals[local];
    ParamSig {
        name: local.name.clone(),
        has_default,
        is_lost: matches!(local.origin, LocalOrigin::LostParam { .. }),
        ty: ctx.lower(ty),
    }
}

fn lower_params(item: &Item, ctx: &mut TyLowerCtx<'_>) -> Vec<ParamSig> {
    let sig_params = match &item.signature {
        Signature::Function(s) => s.params.as_slice(),
        Signature::Component(s) | Signature::Page(s) | Signature::Layout(s) => s.params.as_slice(),
        Signature::Tag { params } => params.as_slice(),
        Signature::Store
        | Signature::Record(_)
        | Signature::Union(_)
        | Signature::Newtype
        | Signature::Interface
        | Signature::Impl
        | Signature::Collection(_)
        | Signature::Session
        | Signature::Cookie
        | Signature::Metric
        | Signature::Config { .. }
        | Signature::Tokens { .. }
        | Signature::Theme { .. }
        | Signature::Test
        | Signature::Constant { .. }
        | Signature::Setup => &[],
    };

    let is_component = matches!(item.signature, Signature::Component(_));
    ctx.body
        .params
        .iter()
        .zip(&ctx.body.signature_types.params)
        .enumerate()
        .map(|(idx, (&local, &ty))| {
            let has_default = sig_params.get(idx).is_some_and(|p| p.has_default);
            ctx.prop = is_component.then_some(ty);
            if is_component && let TypeRef::Nullable(inner) = ctx.body.types[ty] {
                ctx.prop = Some(inner);
            }
            let param = lower_param(local, ty, has_default, ctx);
            ctx.prop = None;
            param
        })
        .collect()
}

fn lower_callable(
    item: &Item,
    type_params: Vec<TypeParamSig>,
    ctx: &mut TyLowerCtx<'_>,
) -> CallableSig {
    let params = lower_params(item, ctx);
    let clauses = &ctx.body.signature_types.clauses;
    let (_, requires, uses, _) = lower_clauses(clauses, ctx);
    CallableSig {
        type_params,
        params,
        requires,
        uses,
    }
}

fn lower_clauses(
    clauses: &[ClauseTypes],
    ctx: &mut TyLowerCtx<'_>,
) -> (Vec<ConstraintSig>, Vec<Ty>, Vec<Ty>, Vec<Ty>) {
    let mut constraints = Vec::new();
    let mut requires = Vec::new();
    let mut uses = Vec::new();
    let mut reports = Vec::new();

    for clause in clauses {
        match clause {
            ClauseTypes::Requires(tys) => {
                for &ty_id in tys {
                    requires.push(lower_clause_ref(ty_id, ItemKind::Function, ctx));
                }
            }
            ClauseTypes::Uses(tys) => {
                for &ty_id in tys {
                    uses.push(lower_clause_ref(ty_id, ItemKind::Store, ctx));
                }
            }
            ClauseTypes::Reports(tys) => {
                for &ty_id in tys {
                    reports.push(ctx.lower(ty_id));
                }
            }
            ClauseTypes::Where(list) => {
                for c in list {
                    let Some(Resolution::TypeParam(param_name)) =
                        ctx.resolution.type_resolutions.get(c.param)
                    else {
                        continue;
                    };
                    let Some(param_idx) = ctx.type_params.iter().rposition(|tp| tp == param_name)
                    else {
                        continue;
                    };
                    let interface_name = match &ctx.body.types[c.interface] {
                        laros_hir::TypeRef::Named { path, .. } => {
                            path.segments.last().cloned().unwrap_or_else(Name::missing)
                        }
                        laros_hir::TypeRef::Nullable(_)
                        | laros_hir::TypeRef::Function { .. }
                        | laros_hir::TypeRef::Missing => Name::missing(),
                    };
                    let interface = resolve_def(ctx.db, ctx.body, ctx.resolution, c.interface);
                    constraints.push(ConstraintSig {
                        param: TypeParamId(param_idx as u32),
                        param_name: param_name.clone(),
                        interface,
                        interface_name,
                        interface_ty_ref: c.interface,
                    });
                }
            }
        }
    }

    (constraints, requires, uses, reports)
}

fn lower_session_target(ty_id: TypeRefId, ctx: &mut TyLowerCtx<'_>) -> Ty {
    match ctx.resolution.type_resolutions.get(ty_id) {
        Some(Resolution::Item(k)) if k.kind.is_type() => {
            if ctx.db.signature(k).type_param_count() == 0 {
                Ty::adt(TypeDefId::Item(k.clone()), [])
            } else {
                Ty::Unknown
            }
        }
        Some(Resolution::Std(id)) => {
            if type_params_of(*id).is_none_or(<[Name]>::is_empty) {
                ctx.lower(ty_id)
            } else {
                Ty::Unknown
            }
        }
        _ => ctx.lower(ty_id),
    }
}

fn lower_clause_ref(ty_id: TypeRefId, allowed_kind: ItemKind, ctx: &mut TyLowerCtx<'_>) -> Ty {
    if let TypeRef::Nullable(inner) = ctx.body.types[ty_id] {
        return Ty::nullable(lower_clause_ref(inner, allowed_kind, ctx));
    }
    match ctx.resolution.type_resolutions.get(ty_id) {
        Some(Resolution::Item(key)) if key.kind == allowed_kind => {
            return Ty::adt(TypeDefId::Item(key.clone()), []);
        }
        Some(Resolution::External(ext)) => {
            if let laros_hir::TypeRef::Named { path, .. } = &ctx.body.types[ty_id]
                && let Some(key) = resolve_namespace_item(ctx.db, ext, &path.segments)
                && key.kind == allowed_kind
            {
                return Ty::adt(TypeDefId::Item(key), []);
            }
        }
        Some(
            Resolution::Item(_)
            | Resolution::Local(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::Std(_)
            | Resolution::Currency(_)
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::Unknown,
        )
        | None => {}
    }
    ctx.lower(ty_id)
}

pub(super) fn resolve_def(
    db: &dyn DeclDb,
    body: &laros_hir::Body,
    resolution: &laros_hir::BodyResolution,
    ty_id: TypeRefId,
) -> Option<TypeDefId> {
    match resolution.type_resolutions.get(ty_id) {
        Some(Resolution::Item(key)) => Some(TypeDefId::Item(key.clone())),
        Some(Resolution::Std(id)) => Some(TypeDefId::Std(*id)),
        Some(Resolution::Currency(id)) => Some(TypeDefId::Currency(*id)),
        Some(Resolution::External(ext)) => {
            if let laros_hir::TypeRef::Named { path, .. } = &body.types[ty_id] {
                resolve_namespace_item(db, ext, &path.segments).map(TypeDefId::Item)
            } else {
                None
            }
        }
        Some(
            Resolution::Local(_)
            | Resolution::TypeParam(_)
            | Resolution::SelfType
            | Resolution::CaseWaiting
            | Resolution::FieldWaiting
            | Resolution::Unknown,
        )
        | None => None,
    }
}
