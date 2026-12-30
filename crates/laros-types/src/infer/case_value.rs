//! The cases of a union where code makes values of them, with the union's name or without: `Shape.Circle(2)`,
//! `Circle(2)`, `Blank` (Language specification → Types → Unions). What a pattern means by one is in `case_pat`.

use laros_base::Name;
use laros_diagnostics::messages::{T010, T015};
use laros_diagnostics::{Arg, BodyNode, Message};
use laros_hir::{CallArg, CurrencyId, ExprId, Path, StdId};

use crate::cases::{Union, is_empty_record};
use crate::fits::FitSite;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::case_pat::{Written, word_of_another_language};
use super::pat::Matched;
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
        let (ty, fields) = match case.member {
            None => (union.clone(), case.fields),
            Some(member @ Ty::Adt(_)) => (member, Vec::new()),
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

    /// The type of `case` where `expr_id` only names it. One with fields is the function that makes it.
    pub(super) fn type_named_case(&mut self, expr_id: ExprId, case: NamedCase) -> Ty {
        self.cases.insert(expr_id, (case.union, case.index));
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
        case: NamedCase,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        self.cases.insert(expr_id, (case.union, case.index));
        if case.fields.is_empty() && args.is_empty() {
            self.emit_expr(expr_id, T015::FieldlessCaseCall { case: case.name });
        } else {
            let name = case.name.as_str();
            self.check_case(expr_id, name, &case.ty, case.fields, args, expected);
        }
        case.ty
    }

    /// Makes `value`, an `Err(…)` whose `error` is read already, a value of the `result`.
    pub(super) fn fit_read_error(
        &mut self,
        value: ExprId,
        (error, ty): (ExprId, &Ty),
        result: &Ty,
    ) {
        if let Some(case) = self.case_named(result, &Name::new("Err"))
            && let [(_, expected)] = &case.fields[..]
        {
            self.check_fit_and_record(error, ty, expected, FitSite::Normal);
            self.cases.insert(value, (case.union, case.index));
        }
    }

    /// `Blank`, which waits for the type that's expected to say whose case it is.
    pub(super) fn type_bare_case(
        &mut self,
        expr_id: ExprId,
        path: &Path,
        expected: Option<&Ty>,
    ) -> Ty {
        let case = self.bare_case(expr_id, expr_id, path, expected);
        case.map_or(Ty::Unknown, |case| self.type_named_case(expr_id, case))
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
        let Some(case) = self.bare_case(expr_id, callee, path, expected) else {
            self.read_args(args);
            return Ty::Unknown;
        };
        // Its union is the expected type itself, with all its type parameters.
        self.call_named_case(expr_id, case, args, None)
    }

    /// The record without fields that the library's name `id` is a value of: `NotFound`.
    pub(super) fn library_record(&self, id: StdId) -> Option<Ty> {
        let record = Ty::std_adt(id, []);
        is_empty_record(self.db, &record).then_some(record)
    }

    /// The type of `record`, which `expr_id` names, unless the `expected` union has a case of that name:
    /// `union LoadError = NotFound | Offline`.
    pub(super) fn type_library_record(
        &mut self,
        expr_id: ExprId,
        id: StdId,
        record: Ty,
        expected: Option<&Ty>,
    ) -> Ty {
        let case = self.case_named_like(id, expected);
        case.map_or(record, |case| self.type_named_case(expr_id, case))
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

    /// The case of the `expected` union that has the name of the library's `id`.
    fn case_named_like(&self, id: StdId, expected: Option<&Ty>) -> Option<NamedCase> {
        let wanted = Matched::of(&self.unifier.resolve_deep(expected?)).ty;
        self.case_named(&wanted, &Name::new(id.name()))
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
        let Some(expected) = expected.map(|expected| self.unifier.resolve_deep(expected)) else {
            self.emit_unreadable_case(named, name.clone());
            return None;
        };
        // A value needs no label to go where one is expected, and none of its cases is `null`.
        let wanted = Matched::of(&expected).ty;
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
        if let Some(message) = self.mistaken_case(name.as_str(), &wanted) {
            self.emit_expr(named, message);
        } else {
            let message = self.missing_ok_of_case(name.as_str(), &expected);
            let otherwise = T010::Mismatch {
                found: Arg::Ty(name.as_str().into()),
                expected: Arg::Ty(self.print_ty(&expected)),
            };
            self.emit_expr(whole, message.unwrap_or_else(|| otherwise.into()));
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

    /// What `name`, which is no case of the type `wanted`, was probably meant to be.
    fn mistaken_case(&self, name: &str, wanted: &Ty) -> Option<Message> {
        let of_a_member = || {
            let union = Union::of(self.db, wanted)?;
            self.case_of_a_member(name, &union, Written::AsAValue)
        };
        word_of_another_language(name)
            .or_else(of_a_member)
            .or_else(|| self.misspelled_case(name, wanted))
    }
}
