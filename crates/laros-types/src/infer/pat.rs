//! Pattern typing for `match` arms (bindings, typed patterns, union cases, literals, `null`,
//! or-patterns).

use laros_hir::{Pat, PatId, Resolution};

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::fits::std_adt_named;
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::narrow::NarrowLifetime;

impl InferCtx<'_> {
    /// Types pattern `pat_id` against the matched value type `scrutinee_ty`, recording `pat_ty`
    /// and binding any pattern locals in `self.local_ty`.
    pub(super) fn check_pat(&mut self, pat_id: PatId, scrutinee_ty: &Ty) {
        laros_base::maybe_grow(|| self.check_pat_inner(pat_id, scrutinee_ty));
    }

    /// Whether every `null` matches the pattern.
    pub(super) fn takes_null(&self, pat_id: PatId) -> bool {
        match &self.body.pats[pat_id] {
            Pat::Null => true,
            Pat::Or(alternatives) => alternatives.iter().any(|&pat| self.takes_null(pat)),
            Pat::Missing
            | Pat::Wildcard
            | Pat::Bind(_)
            | Pat::Typed { .. }
            | Pat::Lit(_)
            | Pat::Case { .. } => false,
        }
    }

    fn check_pat_inner(&mut self, pat_id: PatId, scrutinee_ty: &Ty) {
        let scrut = self.unifier.resolve_deep(scrutinee_ty);
        self.pat_ty.insert(pat_id, scrut.clone());

        let pat = self.body.pats[pat_id].clone();
        match pat {
            Pat::Missing | Pat::Wildcard => {}
            Pat::Null => {}
            Pat::Bind(local_id) => {
                self.local_ty.insert(local_id, scrut);
                let lifetime = if self.scope.in_markup_or_init && self.scope.in_component {
                    NarrowLifetime::Reactive
                } else {
                    NarrowLifetime::Immutable
                };
                self.local_lifetime.insert(local_id, lifetime);
            }
            Pat::Typed { ty, local } => {
                let lowered = self.lower_type_ref(ty);
                self.pat_ty.insert(pat_id, lowered.clone());
                self.local_ty.insert(local, lowered);
                let lifetime = if self.scope.in_markup_or_init && self.scope.in_component {
                    NarrowLifetime::Reactive
                } else {
                    NarrowLifetime::Immutable
                };
                self.local_lifetime.insert(local, lifetime);
            }
            Pat::Lit(lit) => {
                let lit_ty = match lit {
                    laros_hir::Literal::String(_) => Ty::Prim(Prim::String),
                    laros_hir::Literal::Number(_) => Ty::Prim(Prim::Number),
                    laros_hir::Literal::Bool(_) => Ty::Prim(Prim::Boolean),
                    laros_hir::Literal::Duration { .. } => std_adt_named("Duration", []),
                    laros_hir::Literal::Size { .. } => std_adt_named("Size", []),
                    laros_hir::Literal::Percent(_) => std_adt_named("Percent", []),
                    laros_hir::Literal::Rate { .. } => std_adt_named("Rate", []),
                };
                self.pat_ty.insert(pat_id, lit_ty);
            }
            Pat::Or(alts) => {
                for alt in alts {
                    self.check_pat(alt, &scrut);
                }
            }
            Pat::Case { path, args } => {
                let Some(case_name) = path.segments.last() else {
                    return;
                };
                let base_scrut = match &scrut {
                    Ty::Nullable(inner) => inner.as_ref(),
                    other @ (Ty::Prim(_)
                    | Ty::Void
                    | Ty::Never
                    | Ty::Unknown
                    | Ty::JsValue
                    | Ty::SelfTy
                    | Ty::Param(_)
                    | Ty::Var(_)
                    | Ty::Package(_)
                    | Ty::CatchErr(_)
                    | Ty::Adt(_)
                    | Ty::Fn(_)
                    | Ty::Pii(_)
                    | Ty::Owned(_)) => other,
                };

                // Built-in `Result` cases: `Ok(v)` / `Err(e)`.
                if let Ty::Adt(adt) = base_scrut
                    && adt.def.is_std_named("Result")
                    && adt.args.len() == 2
                {
                    match case_name.as_str() {
                        "Ok" => {
                            if let Some(&arg) = args.first() {
                                self.check_pat(arg, &adt.args[0]);
                            }
                            return;
                        }
                        "Err" => {
                            if let Some(&arg) = args.first() {
                                self.check_pat(arg, &adt.args[1]);
                            }
                            return;
                        }
                        _ => {}
                    }
                }

                // Built-in `Async` / `Stream` live states: `Pending`, `Done(v)`, `Failed(e, ...)`
                if let Ty::Adt(adt) = base_scrut
                    && adt.def.is_std_named("Async")
                    && !adt.args.is_empty()
                {
                    match case_name.as_str() {
                        "Pending" => return,
                        "Done" => {
                            if let Some(&arg) = args.first() {
                                self.check_pat(arg, &adt.args[0]);
                            }
                            return;
                        }
                        "Failed" => {
                            let err_arg = adt.args.get(1).cloned().unwrap_or(Ty::Never);
                            let req_err = std_adt_named("RequestError", [err_arg]);
                            if let Some(&arg) = args.first() {
                                self.check_pat(arg, &req_err);
                            }
                            if let Some(&arg) = args.get(1) {
                                let info = std_adt_named("FailureGroup", []);
                                self.check_pat(arg, &info);
                            }
                            return;
                        }
                        _ => {}
                    }
                }

                // Built-in `RequestError` cases: `App(e)`, `Denied(...)`, `NotFound`, `Gone`, etc.
                if let Ty::Adt(adt) = base_scrut
                    && adt.def.is_std_named("RequestError")
                {
                    if case_name.as_str() == "App"
                        && let Some(&arg) = args.first()
                    {
                        let inner = adt.args.first().cloned().unwrap_or(Ty::Unknown);
                        self.check_pat(arg, &inner);
                        return;
                    }
                    for arg in args {
                        self.check_pat(arg, &Ty::Unknown);
                    }
                    return;
                }

                // User-declared union case matching.
                if let Ty::Adt(adt) = base_scrut
                    && let Some(key) = adt.def.key()
                    && let Some(decl) = self.db.type_decl(key)
                    && let TypeDeclKind::Union { members, .. } = &decl.kind
                {
                    for member in members {
                        match &member.kind {
                            UnionMemberKind::NewCase { name, fields }
                                if name.as_str() == case_name.as_str() =>
                            {
                                for (idx, &arg) in args.iter().enumerate() {
                                    let f_ty = fields
                                        .get(idx)
                                        .map_or(Ty::Unknown, |f| f.ty.subst_params(&adt.args));
                                    self.check_pat(arg, &f_ty);
                                }
                                return;
                            }
                            UnionMemberKind::TypeCase { ty } => {
                                let inst = ty.subst_params(&adt.args);
                                if let Ty::Adt(m_adt) = &inst
                                    && m_adt.def.name() == case_name.as_str()
                                {
                                    if let Some(&arg) = args.first() {
                                        self.check_pat(arg, &inst);
                                    }
                                    return;
                                }
                            }
                            UnionMemberKind::NewCase { .. } => {}
                        }
                    }
                }

                // Qualified case via resolution (`Shape.Circle(r)`).
                if let Some(Resolution::Item(union_key)) = self.res.pat_resolutions.get(pat_id)
                    && let Some(decl) = self.db.type_decl(union_key)
                    && let TypeDeclKind::Union { members, .. } = &decl.kind
                {
                    for member in members {
                        if let UnionMemberKind::NewCase { name, fields } = &member.kind
                            && name.as_str() == case_name.as_str()
                        {
                            for (idx, &arg) in args.iter().enumerate() {
                                let f_ty = fields.get(idx).map_or(Ty::Unknown, |f| f.ty.clone());
                                self.check_pat(arg, &f_ty);
                            }
                            return;
                        }
                    }
                }

                // Unknown/unmatched case: still type sub-patterns to avoid cascading.
                for arg in args {
                    self.check_pat(arg, &Ty::Unknown);
                }
            }
        }
    }
}
