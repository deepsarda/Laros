//! Collection/record literals (`[]`, `{ ... }`, `{}`, `Record { ... }`) and unifying join helper.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::{T010, T015};
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic, Message};
use laros_hir::{BinaryOp, Expr, ExprId, MapKey, MatchArmBody, Resolution, TypeRefId};

use crate::decl::{DeclDb, TypeDeclKind, generic_record_of_literal};
use crate::fits::{FitSite, as_list_ty, join_types, std_adt_named};
use crate::library::is_written_with_braces;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::call::TypeParams;
use super::said_by;

impl InferCtx<'_> {
    /// Resolves `InferVar`s, unifies compatible container shapes containing `InferVar`s
    /// (e.g. `if (b) Ok(1) else Err("bad")` -> `Result<number, string>`, `[Ok(1), Err("bad")]`),
    /// and then runs order-independent [`join_types`].
    pub(in crate::infer) fn join_with_unify(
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

    /// Whether `expr` can be read by itself, so that nothing has to expect a type of it (Language specification →
    /// Types → The expected type). A `null`, `{}`, a lambda, and a bare case or field can't, and neither can what
    /// holds nothing else, like `[]` and `if (a) Low else High`.
    ///
    /// Each value that holds others asks it of them, so an answer is kept: `if (a) if (b) if (c) 1` would be walked
    /// again at each level.
    pub(in crate::infer) fn is_read_alone(&self, expr: ExprId) -> bool {
        let kept = self.read_alone.borrow().get(expr).copied();
        kept.unwrap_or_else(|| {
            let answer = laros_base::maybe_grow(|| self.can_be_read_alone(expr));
            self.read_alone.borrow_mut().insert(expr, answer);
            answer
        })
    }

    /// The answer of [`Self::is_read_alone`], from the parts of `expr`.
    fn can_be_read_alone(&self, expr: ExprId) -> bool {
        let is_any = |parts: &[ExprId]| parts.iter().any(|&part| self.is_read_alone(part));
        let of_block = |block| {
            let value = self.last_stmt_expr(block);
            value.is_none_or(|value| self.is_read_alone(value))
        };
        match &self.body.exprs[expr] {
            Expr::Null | Expr::EmptyBraces | Expr::Lambda(_) => false,
            Expr::Call { callee, .. } => self.is_read_alone(*callee),
            Expr::List(items) => is_any(items),
            Expr::Map(entries) => {
                let has_name = entries.iter().any(|(key, _)| key.is_name());
                !has_name && entries.iter().any(|(_, value)| self.is_read_alone(*value))
            }
            Expr::If {
                then_expr,
                else_expr,
                ..
            } => is_any(&[*then_expr, *else_expr]),
            Expr::Binary {
                op: BinaryOp::Nullish,
                lhs,
                rhs,
            } => is_any(&[*lhs, *rhs]),
            Expr::Match { arms, .. } => arms.iter().any(|arm| match arm.body {
                MatchArmBody::Expr(value) => self.is_read_alone(value),
                MatchArmBody::Block(block) => of_block(block),
            }),
            Expr::Block(block) => of_block(*block),
            Expr::Path(_) => !matches!(
                self.res.expr_resolutions.get(expr),
                Some(Resolution::CaseWaiting | Resolution::FieldWaiting)
            ),
            Expr::Missing
            | Expr::Refused { .. }
            | Expr::Lit(_)
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::Record { .. }
            | Expr::Str { .. }
            | Expr::Element(_)
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::SelfValue => true,
        }
    }

    /// The type that `expr`, which can't say its own, takes from the values beside it, which are `joined`. It's for a
    /// place whose type isn't known: `expr` needn't be one of them there, so where it can't be, it's unknown.
    fn type_beside(&self, expr: ExprId, joined: &Ty) -> Ty {
        let written = &self.body.exprs[expr];
        if matches!(written, Expr::Null) {
            return Ty::nullable(joined.clone());
        }
        let can_be_one = if matches!(written, Expr::List(_)) {
            as_list_ty(joined).is_some()
        } else if matches!(written, Expr::Lambda(_)) {
            matches!(joined, Ty::Fn(_))
        } else if matches!(written, Expr::EmptyBraces) {
            self.takes_braces(joined)
        } else {
            self.is_declared_union(joined)
        };
        if can_be_one {
            joined.clone()
        } else {
            Ty::Unknown
        }
    }

    /// Reads several values that have one type: the `expected` one, or the one of their own types that each of them
    /// fits (the same section, rule 3). `value` gives the expression of one, or the last one of a block that has one.
    /// Those that can't say their own type are read last, by the others' type.
    pub(in crate::infer) fn type_as_one(
        &mut self,
        count: usize,
        expected: Option<&Ty>,
        value: impl Fn(usize) -> Option<ExprId>,
        mut read: impl FnMut(&mut Self, usize, Option<&Ty>) -> Ty,
    ) -> Result<Ty, (Ty, Ty)> {
        // An address may have other types than the `Link` that's expected of it, so it says its own.
        let says_its_own = self.scope.address.is_some();
        if let Some(expected) = said_by(expected).filter(|_| !says_its_own) {
            for at in 0..count {
                read(self, at, Some(expected));
            }
            return Ok(expected.clone());
        }
        // One that has nothing beside it has nothing to wait for.
        let is_last =
            |at: &usize| count > 1 && value(*at).is_some_and(|value| !self.is_read_alone(value));
        let (last, first): (Vec<usize>, Vec<usize>) = (0..count).partition(is_last);
        let mut types: Vec<Ty> = first.iter().map(|&at| read(self, at, expected)).collect();
        let joined = self.join_with_unify(&types, FitSite::Normal);
        if let Some(expected) = expected {
            // Nobody says that they have one type, so it's no error if they don't.
            let joined = joined.unwrap_or(Ty::Unknown);
            for at in last {
                let beside = match value(at) {
                    Some(value) if joined != Ty::Never => self.type_beside(value, &joined),
                    _ => Ty::Unknown,
                };
                let beside = said_by(Some(&beside)).unwrap_or(expected);
                types.push(read(self, at, Some(beside)));
            }
            let joined = self.join_with_unify(&types, FitSite::Normal);
            // One that's no address has its error already.
            let is_right = |ty: &Ty| !says_its_own || self.is_address(ty, expected);
            return Ok(joined.ok().filter(is_right).unwrap_or(Ty::Unknown));
        }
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

    /// The type of an item where the list `expected` is wanted, if it's one or unknown.
    pub(in crate::infer) fn expected_item(&self, expected: Option<&Ty>) -> Option<Ty> {
        let list = self.unifier.resolve_deep(expected?);
        if list.is_unknown() {
            return Some(list);
        }
        as_list_ty(list.behind_null()).cloned()
    }

    pub(in crate::infer::expr) fn type_list(
        &mut self,
        expr_id: ExprId,
        items: &[ExprId],
        expected: Option<&Ty>,
    ) -> Ty {
        let elem_exp = self.expected_item(expected);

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
            |at| Some(items[at]),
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
        entries: &[(MapKey, ExprId)],
        expected: Option<&Ty>,
    ) -> Ty {
        let expected = expected.map(|e| self.unifier.resolve_deep(e));
        let (key_exp, val_exp) = match expected.as_ref().map(Ty::behind_null) {
            Some(Ty::Adt(adt)) if adt.def.is_std_named("Map") && adt.args.len() == 2 => {
                (Some(adt.args[0].clone()), Some(adt.args[1].clone()))
            }
            Some(Ty::Unknown) => (Some(Ty::Unknown), Some(Ty::Unknown)),
            Some(_) | None => (None, None),
        };

        let keys = entries.iter().filter_map(|(key, _)| match key {
            MapKey::Value(key) => Some(*key),
            MapKey::Name(_) => None,
        });
        let keys: Vec<ExprId> = keys.collect();

        // A type that isn't known may be a package's, and then braces with a bare name are its object.
        let has_names = keys.len() < entries.len();
        let object = expected.as_ref().filter(|ty| {
            let ty = ty.behind_null();
            matches!(ty, Ty::Package(_)) || (has_names && ty.is_unknown())
        });
        if object.is_some() || has_names {
            let value_ty = val_exp.or_else(|| expected.as_ref().map(|_| Ty::Unknown));
            // One error is enough, also where a part of the braces was lost to an error.
            let mut has_an_error = object.is_some()
                || entries.iter().any(|(key, value)| {
                    matches!(key, MapKey::Name(name) if name.is_missing())
                        || matches!(self.body.exprs[*value], Expr::Missing)
                });
            for (at, (key, value)) in (0..).zip(entries) {
                match key {
                    MapKey::Name(name) => {
                        if !has_an_error {
                            self.refuse_bare_key(expr_id, at, name);
                        }
                        has_an_error = true;
                    }
                    MapKey::Value(key) => {
                        let _ = self.type_expr(*key, Some(&Ty::Unknown));
                    }
                }
                let _ = self.type_expr(*value, value_ty.as_ref());
            }
            return object.cloned().unwrap_or(Ty::Unknown);
        }

        let key = self.type_as_one(
            keys.len(),
            key_exp.as_ref(),
            |at| Some(keys[at]),
            |this, at, expected| this.type_or_check(keys[at], expected),
        );
        let key = key.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapKeyJoinMismatch { first, second });
            Ty::Unknown
        });
        let value = self.type_as_one(
            entries.len(),
            val_exp.as_ref(),
            |at| Some(entries[at].1),
            |this, at, expected| this.type_or_check(entries[at].1, expected),
        );
        let value = value.unwrap_or_else(|(first, second)| {
            let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
            self.emit_expr(expr_id, T010::MapValueJoinMismatch { first, second });
            Ty::Unknown
        });
        let map = std_adt_named("Map", [key, value]);
        if key_exp.is_none() {
            let from = keys
                .into_iter()
                .chain(entries.iter().map(|(_, value)| *value));
            self.check_made_keys(expr_id, &map, from, None);
        }
        map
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

    /// "Where a map is meant, a key is a value, so a bare name there is an error" (Language specification →
    /// Expressions → Literals): `name`, in front of the entry `at` of the map `expr_id`.
    fn refuse_bare_key(&mut self, expr_id: ExprId, at: u32, name: &Name) {
        let name = name.clone();
        let message: Message = if name.is_capitalized() {
            T010::BareCaseKey { name }.into()
        } else {
            T010::BareKey { name }.into()
        };
        let node = BodyNode::ExprName {
            expr: expr_id.into_raw(),
            name: at,
        };
        let body = self.body_ref.clone();
        self.diagnostics
            .push(Diagnostic::new(message, Anchor::Body { body, node }));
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
        expected: Option<&Ty>,
    ) -> Ty {
        let left_open = generic_record_of_literal(self.db, self.body, self.res, ty_ref);
        let rec_ty = if let Some(def) = left_open {
            let signature = def.key().map(|key| self.db.signature(key));
            let targs = self.fresh_type_args(signature.as_ref().map_or(&[], |it| it.type_params()));
            let record = Ty::adt(def, targs);
            if let Some(expected) = said_by(expected) {
                self.unifier.solve_vars(&record, expected);
            }
            record
        } else {
            self.lower_type_ref(ty_ref)
        };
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
            let type_of = |name: &Name| {
                let field = decl_fields.iter().find(|field| field.name == *name)?;
                Some(field.ty.subst_params(&adt.args))
            };
            let values = fields.iter();
            let values: Vec<(ExprId, Ty)> = values
                .filter_map(|(name, value)| Some((*value, type_of(name)?)))
                .collect();
            let mut read = BTreeMap::new();
            let signature = self.db.signature(key);
            let type_params = TypeParams {
                of: adt.def.name(),
                params: signature.type_params(),
                tys: &adt.args,
                without_code: None,
            };
            for mistake in self.solve_type_params(&type_params, &values, &mut read) {
                self.emit_expr(expr_id, mistake);
            }

            let mut provided = Vec::new();
            let has_lost = fields.iter().any(|(name, _)| name.is_missing());
            for (fname, fval) in fields {
                provided.push(fname.as_str());
                if let Some(ty) = type_of(fname) {
                    self.check_value(*fval, &ty, &read);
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
}
