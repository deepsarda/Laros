//! Collection/record literals (`[]`, `{ ... }`, `{}`, `Record { ... }`) and unifying join helper.

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T015};
use laros_hir::{Expr, ExprId, Resolution, TypeRefId};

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

    /// Whether `expr` can't say its own type, so the place it stands in has to: a `null`, `[]`, `{}` or a bare case
    /// (Language specification → Types → The expected type).
    pub(in crate::infer::expr) fn says_no_type(&self, expr: ExprId) -> bool {
        let written = &self.body.exprs[expr];
        let case = if let Expr::Call { callee, .. } = written {
            *callee
        } else {
            expr
        };
        matches!(written, Expr::Null | Expr::EmptyBraces)
            || matches!(written, Expr::List(items) if items.is_empty())
            || matches!(
                self.res.expr_resolutions.get(case),
                Some(Resolution::CaseWaiting)
            )
    }

    /// Reads several expressions that have one type: the `expected` one, or the one of their own types that each of
    /// them fits (the same section, rule 3). `says_no_type` tells which of them are read last, by the others' type.
    pub(in crate::infer::expr) fn type_as_one(
        &mut self,
        count: usize,
        expected: Option<&Ty>,
        says_no_type: impl Fn(&Self, usize) -> bool,
        mut read: impl FnMut(&mut Self, usize, Option<&Ty>) -> Ty,
    ) -> Result<Ty, (Ty, Ty)> {
        if let Some(expected) = expected {
            for at in 0..count {
                read(self, at, Some(expected));
            }
            return Ok(expected.clone());
        }
        let (last, first): (Vec<usize>, Vec<usize>) =
            (0..count).partition(|&at| says_no_type(self, at));
        let mut types: Vec<Ty> = first.iter().map(|&at| read(self, at, None)).collect();
        let joined = self.join_with_unify(&types, FitSite::Normal);
        if last.is_empty() {
            return joined;
        }
        let expected = match &joined {
            Ok(Ty::Never) => None,
            Ok(joined) => Some(joined),
            Err(_) => Some(&Ty::Unknown),
        };
        types.extend(last.iter().map(|&at| read(self, at, expected)));
        joined?;
        self.join_with_unify(&types, FitSite::Normal)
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

        let item_type = self.type_as_one(
            items.len(),
            elem_exp.as_ref(),
            |this, at| this.says_no_type(items[at]),
            |this, at, expected| this.type_or_check(items[at], expected),
        );
        match item_type {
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

        let key = self.type_as_one(
            entries.len(),
            key_exp.as_ref(),
            |this, at| this.says_no_type(entries[at].0),
            |this, at, expected| this.type_or_check(entries[at].0, expected),
        );
        let key = key.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapKeyJoinMismatch { first, second });
            Ty::Unknown
        });
        let value = self.type_as_one(
            entries.len(),
            val_exp.as_ref(),
            |this, at| this.says_no_type(entries[at].1),
            |this, at, expected| this.type_or_check(entries[at].1, expected),
        );
        let value = value.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapValueJoinMismatch { first, second });
            Ty::Unknown
        });
        std_adt_named("Map", [key, value])
    }

    /// Whether `{}` is a value where `expected` is: a map, or a package's object.
    pub(in crate::infer) fn takes_braces(&self, expected: &Ty) -> bool {
        let mut ty = self.unifier.resolve_deep(expected);
        while let Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) = ty {
            ty = inner.as_ref().clone();
        }
        matches!(&ty, Ty::Adt(adt) if adt.def.is_std_named("Map"))
            || matches!(ty, Ty::Package(_))
            || ty.contains_unknown()
            || ty.contains_var()
    }

    pub(in crate::infer::expr) fn type_empty_braces(
        &mut self,
        expr_id: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(exp) = expected {
            let r = self.unifier.resolve_deep(exp);
            if self.takes_braces(&r) {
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
