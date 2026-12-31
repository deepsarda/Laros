//! The cases of a union where code makes values of them, with the union's name or without: `Shape.Circle(2)`,
//! `Circle(2)`, `Blank` (Language specification → Types → Unions). What a pattern means by one is in `case_pat`.

use std::iter;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::{T010, T015};
use laros_diagnostics::{Arg, BodyNode};
use laros_hir::{CallArg, CurrencyId, ExprId, Path, StdId};

use crate::cases::{Union, is_empty_record};
use crate::fits::{peel_pii, std_adt_named};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::case_pat::{Written, word_of_another_language};
use super::result::MemberRef;

/// A case that code names to make a value of it.
pub(super) struct NamedCase {
    name: Name,
    union: TypeDefId,
    /// Which of the union's members it is.
    index: usize,
    /// What the value is: the union, or the member for one that's a type, like `Currency.Usd`.
    ty: Ty,
    fields: Vec<(Name, Ty)>,
}

impl NamedCase {
    /// What stands behind the `.` where it's written with its union.
    pub(super) fn as_member(&self) -> MemberRef {
        MemberRef::UnionCase {
            union_def: self.union.clone(),
            member_index: self.index,
        }
    }
}

impl InferCtx<'_> {
    /// The case `name` of the type `union`.
    pub(super) fn case_named(&self, union: &Ty, name: &Name) -> Option<NamedCase> {
        let of = Union::of(self.db, union)?;
        let (index, case) = of.case_named(name.as_str())?;
        let (ty, fields) = match case.member.as_ref().map(|member| peel_pii(member).0) {
            None => (union.clone(), case.fields),
            Some(member @ Ty::Adt(_)) => (member.clone(), Vec::new()),
            // `string` names no value.
            Some(_) => return None,
        };
        Some(NamedCase {
            name: name.clone(),
            union: of.def().clone(),
            index,
            ty,
            fields,
        })
    }

    /// The type that `case` is, if that has fields of its own to write, so that the name alone is no value:
    /// `Account.User` with a `type User`.
    fn type_to_build(&self, case: &NamedCase) -> Option<TypeDefId> {
        let member = if let Ty::Adt(adt) = &case.ty {
            &adt.def
        } else {
            return None;
        };
        let is_type = *member != case.union
            && !is_empty_record(self.db, &case.ty)
            && !self.has_lost_part(&case.ty);
        is_type.then(|| member.clone())
    }

    /// The type of `case` where `expr_id` only names it. One with fields is the function that makes it.
    pub(super) fn type_named_case(&mut self, expr_id: ExprId, case: NamedCase) -> Ty {
        if let Some(def) = self.type_to_build(&case) {
            return self.type_of_a_types_name(expr_id, &def, case.name.as_str());
        }
        self.types.cases.insert(expr_id, (case.union, case.index));
        if case.fields.is_empty() {
            return case.ty;
        }
        let params: Vec<Ty> = case.fields.into_iter().map(|(_, ty)| ty).collect();
        Ty::func(params, case.ty)
    }

    /// Checks the call `expr_id` that makes a value of `case`, and gives its type. `expected` says the type
    /// parameters that the union's name leaves open.
    pub(super) fn call_named_case(
        &mut self,
        expr_id: ExprId,
        mut case: NamedCase,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let def = self.type_to_build(&case);
        self.types.cases.insert(expr_id, (case.union, case.index));
        if self.broke_off(&case.ty) {
            case.fields.push((Name::missing(), Ty::Unknown));
        }
        let kind = def.and_then(|def| Some(def.key()?.kind));
        if matches!(kind, Some(ItemKind::Record | ItemKind::Interface)) {
            self.emit_expr(expr_id, T015::RecordCall {});
            self.read_args(args);
        } else if case.fields.is_empty() && args.is_empty() {
            self.emit_expr(expr_id, T015::FieldlessCaseCall { case: case.name });
        } else {
            let name = case.name.as_str();
            self.check_case(expr_id, name, &case.ty, case.fields, args, expected);
        }
        case.ty
    }

    /// `Blank`, which waits for the type that's expected to say whose case it is.
    pub(super) fn type_bare_case(
        &mut self,
        expr_id: ExprId,
        path: &Path,
        expected: Option<&Ty>,
    ) -> Ty {
        let case = self.bare_case(expr_id, expr_id, path, expected);
        let ty = case.map_or(Ty::Unknown, |case| self.type_named_case(expr_id, case));
        self.type_of_written(ty, expected, iter::empty())
    }

    /// The same for one that's called: `Circle(2)`.
    pub(super) fn call_bare_case(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        path: &Path,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        // Where nothing says a union, `Ok` and `Err` are `Result`'s (Types → The expected type).
        let is_said =
            expected.is_some_and(|ty| !matches!(self.unifier.resolve_deep(ty), Ty::Var(_)));
        let result = (!is_said && self.is_bare_result(callee)).then(|| {
            let open = [(); 2].map(|()| Ty::Var(self.unifier.fresh()));
            std_adt_named("Result", open)
        });
        let expected = result.as_ref().or(expected);
        let Some(case) = self.bare_case(expr_id, callee, path, expected) else {
            self.read_args(args);
            return Ty::Unknown;
        };
        // Its union is the expected type itself, with all its type parameters.
        let ty = self.call_named_case(expr_id, case, args, None);
        self.type_of_written(ty, expected, args.iter().map(|arg| arg.value))
    }

    /// The record without fields that the library's name `id` is a value of: `NotFound`.
    pub(super) fn library_record(&self, id: StdId) -> Option<Ty> {
        let record = Ty::std_adt(id, []);
        is_empty_record(self.db, &record).then_some(record)
    }

    /// Gives the call `expr_id` of the library's record `id` its error: `NotFound()`, which has no fields. A union that
    /// has a case of this name with fields has its error where it's declared.
    pub(super) fn call_library_record(
        &mut self,
        expr_id: ExprId,
        id: StdId,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let case = self.case_named_like(id, expected);
        if case.is_none_or(|case| case.fields.is_empty()) {
            let case = id.name();
            self.emit_expr(expr_id, T015::FieldlessCaseCall { case });
        }
        self.read_args(args);
        Ty::Unknown
    }

    /// The case of the `expected` union that the library's name `id` means there: a standard error, or one of the
    /// union's own, like the `Draft` of `union PostState = Draft | Published` (Types → Unions, rules 3 and 4).
    pub(super) fn case_named_like(&self, id: StdId, expected: Option<&Ty>) -> Option<NamedCase> {
        let wanted = self.expected_of_written(expected)?;
        let case = self.case_named(&wanted, &Name::new(id.name()))?;
        let is_own = case.ty == wanted;
        (is_own || self.library_record(id).is_some()).then_some(case)
    }

    /// The case that `path`, which stands at `named`, means as a part of the value `whole`. `None` if it's none of the
    /// `expected` type, which has its error here, unless an error elsewhere left that type open.
    fn bare_case(
        &mut self,
        whole: ExprId,
        named: ExprId,
        path: &Path,
        expected: Option<&Ty>,
    ) -> Option<NamedCase> {
        let name = path.segments.last()?;
        let expected = expected.map(|expected| self.unifier.resolve_deep(expected));
        // A place that takes any value of a package says no union either.
        let says_a_type = |ty: &Ty| !matches!(ty, Ty::Var(_)) && *ty.behind_null() != Ty::JsValue;
        let Some(expected) = expected.filter(says_a_type) else {
            self.emit_unreadable_case(named, name.clone());
            return None;
        };
        // A value needs no label to go where one is expected, and none of its cases is `null`.
        let wanted = self.expected_of_written(Some(&expected))?;
        // An amount in one currency expects that one: `amount.currency == Inr`.
        let of_currency = || {
            let case = self.case_named(&Ty::std_adt(StdId::CURRENCY, []), name);
            case.filter(|case| case.ty == wanted)
        };
        let case = self.case_named(&wanted, name).or_else(of_currency);
        if case.is_some()
            || expected.contains_unknown()
            || expected.contains_var()
            || self.has_lost_part(&wanted)
        {
            return case;
        }
        let missing_ok = self.missing_ok_of_case(name.as_str(), &expected);
        let mistaken = word_of_another_language(name.as_str())
            .or_else(|| self.mistaken_case(name.as_str(), &wanted, Written::AsAValue(None)));
        if let Some(message) = mistaken.filter(|_| missing_ok.is_none()) {
            self.emit_expr(named, message);
        } else {
            let otherwise = T010::Mismatch {
                found: Arg::Ty(name.as_str().into()),
                expected: Arg::Ty(self.print_ty(&expected)),
            };
            self.emit_expr(whole, missing_ok.unwrap_or_else(|| otherwise.into()));
        }
        None
    }

    /// Says that nothing says whose `case` stands at `named`.
    pub(super) fn emit_unreadable_case(&mut self, named: ExprId, case: Name) {
        if let Some(message) = word_of_another_language(case.as_str()) {
            self.emit_expr(named, message);
            return;
        }
        if self.uses_an_unknown_type() {
            return;
        }
        if CurrencyId::of(case.as_str()).is_some() {
            let right = Name::new(&format!("Currency.{case}"));
            let message = T010::CurrencyNotExpected { name: case }.into();
            self.emit_name(BodyNode::Expr(named.into_raw()), message, Some(&right));
        } else {
            self.emit_expr(named, T010::UnreadableBareCase { case });
        }
    }
}
