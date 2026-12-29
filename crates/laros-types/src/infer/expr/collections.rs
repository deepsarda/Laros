//! Collection/record literals (`[]`, `{ ... }`, `{}`, `Record { ... }`) and unifying join helper.

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T015};
use laros_hir::{Expr, ExprId, TypeRefId};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::{FitSite, as_list_ty, join_types, std_adt_named};
use crate::library::is_written_with_braces;
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// Resolves `InferVar`s, unifies compatible container shapes containing `InferVar`s
    /// (e.g. `if (b) Ok(1) else Err("bad")` -> `Result<number, string>`, `[Ok(1), Err("bad")]`),
    /// and then runs order-independent [`join_types`].
    pub(in crate::infer::expr) fn join_with_unify(
        &mut self,
        tys: &[Ty],
        site: FitSite,
    ) -> Result<Ty, (Ty, Ty)> {
        let anchor_idx = tys.iter().position(|t| {
            let r = self.unifier.resolve_deep(t);
            !matches!(r, Ty::Never | Ty::Unknown)
        });
        if let Some(idx) = anchor_idx {
            for (i, raw) in tys.iter().enumerate() {
                if i == idx {
                    continue;
                }
                let anchor = self.unifier.resolve_deep(&tys[idx]);
                let next = self.unifier.resolve_deep(raw);
                if matches!(next, Ty::Never | Ty::Unknown) {
                    continue;
                }
                if anchor.contains_var() || next.contains_var() {
                    let _ = self.unifier.unify(&anchor, &next);
                }
            }
        }
        let resolved: Vec<Ty> = tys.iter().map(|t| self.unifier.resolve_deep(t)).collect();
        join_types(self.db, &resolved, site)
    }

    pub(in crate::infer::expr) fn type_list(
        &mut self,
        expr_id: ExprId,
        items: &[ExprId],
        expected: Option<&Ty>,
    ) -> Ty {
        let elem_exp = expected.and_then(|e| {
            let r = self.unifier.resolve_deep(e);
            as_list_ty(&r).cloned()
        });

        if items.is_empty() {
            if let Some(elem) = elem_exp {
                return std_adt_named("List", [elem]);
            }
            if let Some(exp) = expected {
                let mut r = self.unifier.resolve_deep(exp);
                // Peel `Nullable` / `Pii` / `Owned` wrappers to check if a `List` fits.
                while let Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) = r {
                    r = inner.as_ref().clone();
                }
                if let Some(elem) = as_list_ty(&r).cloned() {
                    return std_adt_named("List", [elem]);
                }
                if !r.contains_unknown() && !matches!(r, Ty::Var(_)) {
                    let orig = self.unifier.resolve_deep(exp);
                    self.emit_expr(
                        expr_id,
                        T010::Mismatch {
                            found: Arg::Ty("List".into()),
                            expected: Arg::Ty(self.print_ty(&orig)),
                        },
                    );
                    return Ty::Unknown;
                }
            } else {
                self.emit_expr(expr_id, T010::UnreadableEmptyList {});
                return std_adt_named("List", [Ty::Unknown]);
            }
            return std_adt_named("List", [Ty::Var(self.unifier.fresh())]);
        }

        if let Some(elem) = elem_exp {
            for &item in items {
                let _ = self.check_expr(item, &elem, FitSite::Normal);
            }
            return std_adt_named("List", [elem]);
        }

        let mut item_tys = Vec::with_capacity(items.len());
        for &item in items {
            item_tys.push(self.type_expr(item, None));
        }
        match self.join_with_unify(&item_tys, FitSite::Normal) {
            Ok(elem) => std_adt_named("List", [elem]),
            Err((first, second)) => {
                self.emit_expr(
                    expr_id,
                    T010::ListJoinMismatch {
                        first: Arg::Ty(self.print_ty(&first)),
                        second: Arg::Ty(self.print_ty(&second)),
                    },
                );
                std_adt_named("List", [Ty::Unknown])
            }
        }
    }

    pub(in crate::infer::expr) fn type_map(
        &mut self,
        expr_id: ExprId,
        entries: &[(ExprId, ExprId)],
        expected: Option<&Ty>,
    ) -> Ty {
        let is_pkg_expected = expected.is_some_and(|e| matches!(e, Ty::Package(_)));
        if !is_pkg_expected {
            for &(k, _) in entries {
                self.emit_key_error_if_any(k);
            }
        }

        let (key_exp, val_exp) = match expected.map(|e| self.unifier.resolve_deep(e)) {
            Some(Ty::Adt(adt)) if adt.def.is_std_named("Map") && adt.args.len() == 2 => {
                (Some(adt.args[0].clone()), Some(adt.args[1].clone()))
            }
            Some(_) | None => (None, None),
        };

        let mut ktys = Vec::with_capacity(entries.len());
        let mut vtys = Vec::with_capacity(entries.len());
        for &(k, v) in entries {
            let kt = if let Some(ke) = &key_exp {
                self.check_expr(k, ke, FitSite::Normal)
            } else {
                self.type_expr(k, None)
            };
            let vt = if let Some(ve) = &val_exp {
                self.check_expr(v, ve, FitSite::Normal)
            } else {
                self.type_expr(v, None)
            };
            ktys.push(kt);
            vtys.push(vt);
        }

        let k_out = if let Some(ke) = key_exp {
            ke
        } else {
            match self.join_with_unify(&ktys, FitSite::Normal) {
                Ok(t) => t,
                Err((first, second)) => {
                    self.emit_expr(
                        expr_id,
                        T010::MapKeyJoinMismatch {
                            first: Arg::Ty(self.print_ty(&first)),
                            second: Arg::Ty(self.print_ty(&second)),
                        },
                    );
                    Ty::Unknown
                }
            }
        };
        let v_out = if let Some(ve) = val_exp {
            ve
        } else {
            match self.join_with_unify(&vtys, FitSite::Normal) {
                Ok(t) => t,
                Err((first, second)) => {
                    self.emit_expr(
                        expr_id,
                        T010::MapValueJoinMismatch {
                            first: Arg::Ty(self.print_ty(&first)),
                            second: Arg::Ty(self.print_ty(&second)),
                        },
                    );
                    Ty::Unknown
                }
            }
        };

        std_adt_named("Map", [k_out, v_out])
    }

    pub(in crate::infer::expr) fn type_empty_braces(
        &mut self,
        expr_id: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(exp) = expected {
            let r = self.unifier.resolve_deep(exp);
            if matches!(&r, Ty::Adt(adt) if adt.def.is_std_named("Map"))
                || matches!(r, Ty::Package(_) | Ty::Void)
                || r.contains_unknown()
                || r.contains_var()
            {
                return r;
            }
            // Concrete non-Map expected type (e.g. `number x = {}` or zero-field record `Empty e = {}`).
            self.emit_expr(
                expr_id,
                T010::Mismatch {
                    found: Arg::Ty("Map".into()),
                    expected: Arg::Ty(self.print_ty(&r)),
                },
            );
            return Ty::Unknown;
        }
        self.emit_expr(expr_id, T010::UnreadableEmptyMap {});
        Ty::Unknown
    }

    pub(in crate::infer::expr) fn type_record_lit(
        &mut self,
        expr_id: ExprId,
        ty_ref: TypeRefId,
        fields: &[(Name, ExprId)],
    ) -> Ty {
        let rec_ty = self.lower_type_ref(ty_ref);
        let rec_r = self.unifier.resolve_deep(&rec_ty);
        if let Ty::Adt(adt) = &rec_r
            && is_written_with_braces(&adt.def)
            && let Some(key) = adt.def.key()
            && let Some(decl) = self.db.type_decl(key)
            && let TypeDeclKind::Record {
                fields: decl_fields,
                ..
            } = &decl.kind
        {
            let mut provided = Vec::new();
            let has_lost = fields.iter().any(|(name, _)| name.is_missing());
            for (fname, fval) in fields {
                provided.push(fname.as_str());
                if let Some(df) = decl_fields
                    .iter()
                    .find(|df| df.name.as_str() == fname.as_str())
                {
                    let fty = df.ty.subst_params(&adt.args);
                    let _ = self.check_expr(*fval, &fty, FitSite::Normal);
                } else {
                    let anchor_expr = if matches!(self.body.exprs[*fval], Expr::Missing) {
                        expr_id
                    } else {
                        *fval
                    };
                    if !fname.is_missing() && !decl.has_lost_part {
                        self.emit_expr(
                            anchor_expr,
                            T015::UnknownField {
                                record: Arg::Ty(self.print_ty(&rec_r)),
                                field: fname.clone(),
                            },
                        );
                    }
                    let _ = self.type_expr(*fval, None);
                }
            }
            for df in decl_fields {
                if !has_lost
                    && !df.has_default
                    && !df.name.is_missing()
                    && !provided.contains(&df.name.as_str())
                {
                    self.emit_expr(
                        expr_id,
                        T015::MissingField {
                            record: Arg::Ty(self.print_ty(&rec_r)),
                            field: df.name.clone(),
                        },
                    );
                }
            }
            return rec_r;
        }
        for (_, fval) in fields {
            let _ = self.type_expr(*fval, None);
        }
        rec_r
    }

    pub(in crate::infer::expr) fn type_braces(
        &mut self,
        _expr_id: ExprId,
        entries: &[(Name, ExprId)],
        expected: Option<&Ty>,
    ) -> Ty {
        for (_, v) in entries {
            let _ = self.type_expr(*v, None);
        }
        expected.cloned().unwrap_or(Ty::Unknown)
    }
}
