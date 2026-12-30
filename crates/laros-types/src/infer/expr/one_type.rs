//! Several values that have one type: the items of a list, the branches of an `if`, both sides of `??`. Those that
//! can't say their own type take it from the others (Language specification → Types → The expected type, rule 3).

use laros_base::Name;
use laros_hir::{BinaryOp, CallArg, Expr, ExprId, Resolution};

use crate::fits::{
    FitSite, apply_pii, as_list_ty, fits, is_text_value, join_types, peel_pii, std_adt_named,
    with_labeled_parts,
};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::scope::SeveralIn;
use super::said_by;

/// What says the type of a value where nothing expects one, the surest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::infer) enum TypeFrom {
    Itself,
    /// It holds an `Ok(…)` or an `Err(…)`. Where the values beside it say no other union, that's `Result`'s.
    Result,
    /// It holds one, and also a value that only those beside it can say the type of: `if (a) Ok(1) else Err(Empty)`.
    ResultAndOthers,
    /// Only the values beside it.
    Others,
}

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
                // One that isn't known has an error, which may be why another one is open.
                if next == Ty::Never {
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
    /// Types → The expected type).
    pub(in crate::infer) fn is_read_alone(&self, expr: ExprId) -> bool {
        self.type_from(expr) == TypeFrom::Itself
    }

    /// What says the type of `expr`. A `null`, `{}`, a lambda, and a bare case or field can't, and neither can what
    /// holds nothing else, like `[]` and `if (a) Low else High`.
    ///
    /// Each value that holds others asks it of them, so an answer is kept: `if (a) if (b) if (c) 1` would be walked
    /// again at each level.
    pub(in crate::infer::expr) fn type_from(&self, expr: ExprId) -> TypeFrom {
        let kept = self.type_from.borrow().get(expr).copied();
        kept.unwrap_or_else(|| {
            let answer = laros_base::maybe_grow(|| self.type_from_parts(expr));
            self.type_from.borrow_mut().insert(expr, answer);
            answer
        })
    }

    /// The answer of [`Self::type_from`], from the parts of `expr`.
    fn type_from_parts(&self, expr: ExprId) -> TypeFrom {
        let first_of = |parts: &[ExprId]| {
            let parts = parts.iter().map(|&part| self.type_from(part));
            let surest = parts.clone().min().unwrap_or(TypeFrom::Others);
            if surest == TypeFrom::Result && parts.max() > Some(surest) {
                TypeFrom::ResultAndOthers
            } else {
                surest
            }
        };
        match &self.body.exprs[expr] {
            Expr::Null | Expr::EmptyBraces | Expr::Lambda(_) => TypeFrom::Others,
            Expr::Call { callee, args, .. } => {
                let is_said = |arg: &CallArg| self.type_from(arg.value) != TypeFrom::Others;
                // The library's `Set(…)` says what it makes.
                if let Some(Resolution::Std(_)) = self.res.expr_resolutions.get(*callee) {
                    TypeFrom::Itself
                } else if self.is_bare_result(*callee) && args.iter().all(is_said) {
                    TypeFrom::Result
                } else {
                    self.type_from(*callee)
                }
            }
            Expr::List(items) => first_of(items),
            Expr::Map(entries) if entries.iter().any(|(key, _)| key.is_name()) => TypeFrom::Others,
            Expr::Map(entries) => {
                let values: Vec<ExprId> = entries.iter().map(|(_, value)| *value).collect();
                first_of(&values)
            }
            Expr::If { .. }
            | Expr::Match { .. }
            | Expr::Block(_)
            | Expr::Binary {
                op: BinaryOp::Nullish,
                ..
            } => {
                let given = self.body.given_by(expr).unwrap_or_default();
                if given.is_empty() {
                    TypeFrom::Itself
                } else {
                    first_of(&given)
                }
            }
            Expr::Path(_) => {
                let named = self.res.expr_resolutions.get(expr);
                let is_waiting = matches!(
                    named,
                    Some(Resolution::CaseWaiting | Resolution::FieldWaiting)
                );
                // The place may ask for a union that has a case of this name.
                let is_type = matches!(named, Some(Resolution::Std(id)) if Name::new(id.name()).is_capitalized());
                if is_waiting || is_type {
                    TypeFrom::Others
                } else {
                    TypeFrom::Itself
                }
            }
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
            | Expr::SelfValue => TypeFrom::Itself,
        }
    }

    /// Whether `callee` is an `Ok` or an `Err` without its union.
    pub(in crate::infer) fn is_bare_result(&self, callee: ExprId) -> bool {
        let is_bare = self.res.expr_resolutions.get(callee) == Some(&Resolution::CaseWaiting);
        let Expr::Path(path) = &self.body.exprs[callee] else {
            return false;
        };
        let name = path.segments.last().map(Name::as_str);
        is_bare && matches!(name, Some("Ok" | "Err"))
    }

    /// The type that `value`, which can't say its own, takes from the values beside it, which are `joined`: theirs,
    /// with a `?` if it may be `null`. `None` if they say none.
    pub(in crate::infer::expr) fn type_beside(&self, value: ExprId, joined: &Ty) -> Option<Ty> {
        if *joined == Ty::Never {
            return None;
        }
        let mut given = self.body.values_of(value).into_iter();
        let may_be_null = given.any(|it| matches!(self.body.exprs[it], Expr::Null));
        Some(if may_be_null {
            Ty::nullable(joined.clone())
        } else {
            joined.clone()
        })
    }

    /// Whether `value` can be a `joined`, the type of the values beside it. In a place whose type isn't known, it
    /// needn't be one of them.
    fn can_be_one(&self, value: ExprId, joined: &Ty) -> bool {
        let can = |value: ExprId| {
            let written = &self.body.exprs[value];
            if matches!(written, Expr::Null) {
                true
            } else if matches!(written, Expr::List(_)) {
                as_list_ty(joined).is_some()
            } else if matches!(written, Expr::Lambda(_)) {
                matches!(joined, Ty::Fn(_))
            } else if matches!(written, Expr::EmptyBraces) {
                self.takes_braces(joined)
            } else {
                self.is_declared_union(joined)
            }
        };
        self.body.values_of(value).into_iter().all(can)
    }

    /// Reads several values that have one type: the `expected` one, or the one of their own types that each of them
    /// fits (the same section, rule 3). `given` has the expression of one, or for a block those that it may end in.
    /// Those that can't say their own type are read last, by the others' type, and an `Ok(…)` before a `null`.
    pub(in crate::infer) fn type_as_one<'v>(
        &mut self,
        count: usize,
        expected: Option<&Ty>,
        given: impl Fn(usize) -> &'v [ExprId],
        mut read: impl FnMut(&mut Self, usize, Option<&Ty>) -> Ty,
    ) -> Result<Ty, (Ty, Ty)> {
        let value = |at: usize| match given(at) {
            [value] => Some(*value),
            _ => None,
        };
        // An address may have other types than the `Link` that's expected of it, so it says its own.
        let says_its_own = self.scope.address().is_some();
        if let Some(expected) = said_by(expected).filter(|_| !says_its_own) {
            let mut all: Vec<usize> = (0..count).collect();
            // Where it's open, as a `Result` with any error is, the first ones say the rest of it.
            if self.unifier.resolve_deep(expected).contains_var() {
                all.sort_by_key(|&at| value(at).map(|value| self.type_from(value)));
            }
            for at in all {
                read(self, at, Some(expected));
            }
            return Ok(expected.clone());
        }
        let is_open = expected.is_some() || self.scope.several_in.is_some();
        // One that has nothing beside it has nothing to wait for.
        let from = |this: &Self, at: usize| {
            let value = value(at).filter(|_| count > 1);
            value.map_or(TypeFrom::Itself, |value| this.type_from(value))
        };
        let (first, last): (Vec<usize>, Vec<usize>) =
            (0..count).partition(|&at| from(self, at) == TypeFrom::Itself);
        let mut types: Vec<Ty> = first.iter().map(|&at| read(self, at, expected)).collect();
        let of_first = self.join_with_unify(&types, FitSite::Normal);
        let mut joined = of_first.clone();
        for surest in [
            TypeFrom::Result,
            TypeFrom::ResultAndOthers,
            TypeFrom::Others,
        ] {
            let next: Vec<usize> = (last.iter().copied())
                .filter(|&at| from(self, at) == surest)
                .collect();
            if next.is_empty() {
                continue;
            }
            let others = joined.unwrap_or_else(|_| self.type_of_several(&types, expected));
            // Beside one that isn't known, nobody can say what it is.
            let alone = expected.or(others.is_unknown().then_some(&Ty::Unknown));
            for at in next {
                let mut beside = value(at).and_then(|value| self.type_beside(value, &others));
                if is_open {
                    let can_be_one = value(at).is_some_and(|value| self.can_be_one(value, &others));
                    let said = said_by(beside.as_ref()).filter(|_| can_be_one);
                    beside = said.or(alone).cloned();
                }
                types.push(read(self, at, beside.as_ref()));
            }
            joined = self.join_with_unify(&types, FitSite::Normal);
        }
        let joined = if is_open {
            // Nobody says that they have one type, so it's no error if they don't. One that's no address has its error
            // already.
            let link = expected.filter(|_| says_its_own);
            let is_right = |ty: &Ty| link.is_none_or(|link| self.is_address(ty, link));
            // A branch that gives nothing has no value that could be asked by itself.
            let asks_each = link.is_none() && self.scope.several_in.is_some();
            match joined {
                Err(mismatch) if asks_each && types.contains(&Ty::Void) => {
                    return Err(mismatch);
                }
                Ok(joined) if is_right(&joined) => joined,
                Ok(_) | Err(_) => self.type_of_several(&types, expected),
            }
        } else {
            of_first.and(joined)?
        };
        // Of the left side of a `??`, what's behind the `null` goes in.
        let or_null = Ty::nullable(joined.clone());
        self.note_ways_into((0..count).flat_map(given).copied(), &or_null);
        Ok(joined)
    }

    /// `ty`, by which the `values` of a choice or a lambda were read, with its label where they have theirs: on the whole,
    /// on its parts, or nowhere. A place that takes a label doesn't say that there is one.
    pub(in crate::infer::expr) fn with_own_label(&self, ty: Ty, values: &[ExprId]) -> Ty {
        let Ty::Pii(plain) = &ty else {
            return ty;
        };
        let given = values.iter().filter_map(|&it| self.types.expr_ty.get(it));
        let given: Vec<Ty> = given.map(|ty| self.unifier.resolve_deep(ty)).collect();
        // One that may be `null` stands left of a `??`.
        let on_its_parts = Ty::nullable(with_labeled_parts(plain));
        let fits = |ty: &Ty| fits(self.db, ty, &on_its_parts, FitSite::Normal).is_ok();
        let mut labeled = given.iter().filter(|ty| ty.contains_label()).peekable();
        if labeled.peek().is_none() {
            plain.as_ref().clone()
        } else if labeled.all(fits) {
            on_its_parts.behind_null().clone()
        } else {
            ty
        }
    }

    /// The type of a choice between values of these `types`, which have none together, where an `expected` goes: markup
    /// if one of them can only stand between tags, and a text otherwise, which has the label of any of them. It has the
    /// `?` of any too. `Unknown` would hide them from the graph, so only a place that nobody knows, like a package's,
    /// has that.
    fn type_of_several(&self, types: &[Ty], expected: Option<&Ty>) -> Ty {
        let types = types.iter().map(|ty| self.unifier.resolve_deep(ty));
        let types: Vec<Ty> = types.collect();
        let is_text = |ty: &Ty| {
            let (value, _) = peel_pii(ty.behind_null());
            *value == Ty::Never || is_text_value(self.db, value)
        };
        let whole = match &self.scope.several_in {
            Some(SeveralIn::Address(_)) => return expected.cloned().unwrap_or(Ty::Unknown),
            Some(SeveralIn::Page) if !types.iter().all(is_text) => std_adt_named("Markup", []),
            Some(SeveralIn::Page | SeveralIn::Text) => {
                apply_pii(Ty::STRING, types.iter().any(Ty::contains_label))
            }
            None => return Ty::Unknown,
        };
        if types.iter().any(|ty| matches!(ty, Ty::Nullable(_))) {
            Ty::nullable(whole)
        } else {
            whole
        }
    }
}
