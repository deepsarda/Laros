//! Which values belong to the caller, so that they go where an `Owned<T>` is asked for (API reference → 5.3 Limits and
//! permissions on an endpoint → `Owned<T>`). Everywhere else they're values like any other, so their types don't change.

use laros_base::Name;
use laros_diagnostics::messages::A004;
use laros_diagnostics::{Arg, Message};
use laros_hir::{CallArg, Expr, ExprId, LocalId, MatchArm, Pat, Stmt, ValueKind};

use crate::decl::{
    DeclDb, FnSig, ItemSignatureKind, OwnerSlot, ParamSig, TypeDeclKind, clause_with, is_marked,
    is_reached_by_a_request, may_use, own_value,
};
use crate::fits::{FitSite, fits};
use crate::match_check::pats_in;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::narrow::{NarrowEnv, Place, PlaceRoot};
use super::result::MemberRef;

/// Whether `ty` is an `Owned<T>`, or may be `null` beside one.
pub(super) fn is_owned(ty: &Ty) -> bool {
    matches!(ty.behind_null(), Ty::Owned(_))
}

/// The name that `pat` itself gives to what it matches.
const fn binds(pat: &Pat) -> Option<LocalId> {
    if let Pat::Bind(local) | Pat::Typed { local, .. } = pat {
        Some(*local)
    } else {
        None
    }
}

/// The type of a function as a value, where its `slots` ask for an `Owned` of whoever calls it.
pub(super) fn with_owners(ty: Ty, sig: &FnSig, slots: &[OwnerSlot]) -> Ty {
    let Ty::Fn(function) = &ty else { return ty };
    if slots.is_empty() {
        return ty;
    }
    let asked = (0..).zip(&sig.params).filter(|(_, it)| !it.has_default);
    let params = asked.zip(&function.params).map(|((at, _), ty)| {
        if slots.iter().any(|slot| slot.param == at) {
            Ty::owned(ty.clone())
        } else {
            ty.clone()
        }
    });
    Ty::func(params.collect::<Vec<_>>(), function.ret.clone())
}

impl InferCtx<'_> {
    /// Notes what the function around this body, whose signature is `function`, takes that's the caller's own: the
    /// session's data that the `@identity` function is given, what `@actsFor` covers, and what its own marks make its
    /// callers answer for.
    pub(super) fn note_what_the_caller_owns(&mut self, function: &FnSig) {
        let Some(item) = self.db.item(self.item) else {
            return;
        };
        let params: Vec<(LocalId, Ty)> = (self.body.params.iter().copied())
            .zip(function.params.iter().map(|param| param.ty.clone()))
            .collect();
        let slots = &self.db.signature(self.item).owner_slots;
        let filled = slots.iter().filter_map(|slot| {
            Some(Place {
                root: PlaceRoot::Local(params.get(slot.param)?.0),
                fields: slot.fields.clone(),
            })
        });
        // A browser answers for nothing.
        if !is_reached_by_a_request(&item, function.runs) {
            self.callers_own.extend(filled);
        }
        if is_marked(&item, "identity") {
            let data = params.iter().map(|(param, _)| Place::local(*param));
            self.callers_own.extend(data);
        }
        if !is_marked(&item, "actsFor") {
            return;
        }
        let of = self.types_it_acts_for();
        let covers = |ty: &Ty| {
            let Ty::Adt(ty) = ty.behind_null() else {
                return false;
            };
            let is_one = |ty: &Ty| matches!(ty, Ty::Adt(one) if of.contains(&one.def));
            let holds_many = ty.def.is_std_named("List") || ty.def.is_std_named("Set");
            of.contains(&ty.def) || holds_many && ty.args.iter().any(is_one)
        };
        for (param, ty) in params {
            if covers(&ty) {
                self.callers_own.insert(Place::local(param));
            } else if let Ty::Adt(input) = &ty
                && let Some(record) = input.def.key().and_then(|key| self.db.type_decl(key))
                && let TypeDeclKind::Record { fields, .. } = &record.kind
            {
                let covered = fields.iter().filter(|field| covers(&field.ty));
                self.callers_own.extend(covered.map(|field| Place {
                    root: PlaceRoot::Local(param),
                    fields: vec![field.name.clone()],
                }));
            }
        }
    }

    /// `UserId` of `@actsFor(UserId)`.
    fn types_it_acts_for(&self) -> Vec<TypeDefId> {
        let written = self.db.signature_body(self.item);
        let names = self.db.signature_resolution(self.item);
        let marks = written.signature_entries.attr_args.iter();
        let marks = marks.filter(|mark| mark.attr.as_str() == "actsFor");
        let named = marks.flat_map(|mark| mark.args.iter().flatten());
        let means = named.filter_map(|arg| names.expr_resolutions.get(arg.value));
        means.filter_map(TypeDefId::named_by).collect()
    }

    /// Notes that `local`, which never changes, is the caller's own if `value` is: the constant that it's set to, or the
    /// list that a `for` takes it out of.
    pub(super) fn note_owner_of(&mut self, local: LocalId, value: ExprId) {
        if self.is_the_callers_own(value) {
            self.callers_own.insert(Place::local(local));
        }
    }

    /// The same for the names in the `arms` of a `match` on `value`: `v` in `Viewer v => …`.
    pub(super) fn note_owner_of_arms(&mut self, arms: &[MatchArm], value: ExprId) {
        if !self.is_the_callers_own(value) {
            return;
        }
        for pat in arms.iter().flat_map(|arm| pats_in(self.body, arm.pat)) {
            if let Some(local) = binds(&self.body.pats[pat]) {
                self.callers_own.insert(Place::local(local));
            }
        }
    }

    /// The same for the items that a function of the library, which takes these `params`, hands from the list `on` to a
    /// lambda: `user` in `users.map((user) => …)`.
    pub(super) fn note_owner_of_items(
        &mut self,
        on: ExprId,
        params: &[ParamSig],
        args: &[CallArg],
    ) {
        let Some((list, params)) = params.split_first() else {
            return;
        };
        let Ty::Adt(list) = &list.ty else { return };
        if !self.is_the_callers_own(on) {
            return;
        }
        for (param, arg) in params.iter().zip(args) {
            if let (Ty::Fn(function), Expr::Lambda(lambda)) =
                (&param.ty, &self.body.exprs[arg.value])
            {
                let locals = function.params.iter().zip(&self.body.inner[*lambda].params);
                let items = locals.filter(|(ty, _)| list.args.contains(ty));
                (self.callers_own).extend(items.map(|(_, (local, _))| Place::local(*local)));
            }
        }
    }

    /// What `value`, a `given`, has to fit where an `expected` is asked for: a plain `T` in place of an `Owned<T>`, if
    /// it's a `T` and the caller's own.
    pub(super) fn asked_of(&self, value: ExprId, given: &Ty, expected: Ty) -> Ty {
        let plain = expected.without_owner();
        if is_owned(&expected)
            && fits(self.db, given, &plain, FitSite::Normal).is_ok()
            && self.is_the_callers_own(value)
        {
            plain
        } else {
            expected
        }
    }

    /// Whether `value`, whose type is known already, belongs to the caller: each value that it may turn out to be does.
    pub(super) fn is_the_callers_own(&self, value: ExprId) -> bool {
        self.not_the_callers(value, &[]).is_none()
    }

    /// The first value that `value` may turn out to be whose `fields`, `[owner]` of a `Todo`, aren't the caller's own.
    /// With it, those of the `fields` that are still to be read from that value.
    fn not_the_callers<'f>(
        &self,
        value: ExprId,
        fields: &'f [Name],
    ) -> Option<(ExprId, &'f [Name])> {
        let values = self.body.values_of(value);
        let mut not_own = values.into_iter().filter_map(|value| {
            if self.has_an_owner(value, fields) {
                return None;
            }
            let Some((first, inner)) = fields.split_first() else {
                return Some((value, fields));
            };
            match self.where_field_is_set(value, first) {
                Some((set, true)) => self.not_the_callers(set, inner),
                Some((from, false)) => {
                    let found = self.not_the_callers(from, fields)?;
                    let is_constant = NarrowEnv::expr_place(self.body, self.res, value).is_some();
                    Some(if is_constant { (value, fields) } else { found })
                }
                None => Some((value, fields)),
            }
        });
        not_own.next()
    }

    /// What the field `name` of a new record is set to, and `true`. Or else the value that it comes from: the constant's
    /// own, and what a `.with(…)` changes other fields of.
    fn where_field_is_set(&self, value: ExprId, name: &Name) -> Option<(ExprId, bool)> {
        if let Expr::Record { fields, .. } = &self.body.exprs[value] {
            let set = fields.iter().find(|(field, _)| field == name)?;
            return Some((set.1, true));
        }
        if let Expr::Call { callee, args, .. } = &self.body.exprs[value] {
            let Some(MemberRef::RecordWith { .. }) = self.types.members.get(callee) else {
                return None;
            };
            let Expr::Field { base, .. } = self.body.exprs[*callee] else {
                return None;
            };
            let set = args.iter().find(|arg| arg.name.as_ref() == Some(name));
            return Some(set.map_or((base, false), |arg| (arg.value, true)));
        }
        let place = NarrowEnv::expr_place(self.body, self.res, value)?;
        let (PlaceRoot::Local(local), []) = (place.root, &*place.fields) else {
            return None;
        };
        Some((self.what_it_is_set_to(local)?, false))
    }

    /// The value of the constant `local`.
    fn what_it_is_set_to(&self, constant: LocalId) -> Option<ExprId> {
        self.body.stmts.iter().find_map(|(_, stmt)| {
            if let Stmt::Value {
                kind: ValueKind::Const,
                local,
                init,
                ..
            } = stmt
                && *local == constant
            {
                *init
            } else {
                None
            }
        })
    }

    /// Whether the `fields` of a value that isn't one of several are the caller's own. A field of what's the caller's own
    /// is too.
    fn has_an_owner(&self, value: ExprId, fields: &[Name]) -> bool {
        let is_noted = |place: &Place| {
            let tested = self.narrow.get(place);
            self.callers_own.contains(place)
                || tested.is_some_and(|it| is_owned(&it.ty))
                || self.says_who_is_signed_in(&place.root)
        };
        if let Some(mut place) = NarrowEnv::expr_place(self.body, self.res, value) {
            for field in fields {
                place.fields.push(field.clone());
                if is_noted(&place) {
                    return true;
                }
            }
        }
        let mut step = value;
        loop {
            let ty = self.types.expr_ty.get(step);
            let is_none = ty == Some(&Ty::Never) || self.body.exprs[step] == Expr::Null;
            if is_none || ty.is_some_and(is_owned) {
                return true;
            }
            let place = NarrowEnv::expr_place(self.body, self.res, step);
            if place.as_ref().is_some_and(is_noted) {
                return true;
            }
            let (Expr::Field { base, .. } | Expr::Index { base, .. } | Expr::ChainEnd(base)) =
                &self.body.exprs[step]
            else {
                return false;
            };
            step = *base;
        }
    }

    /// Whether `side` is the caller's own where it equals the `other` side of an `==`.
    pub(super) fn is_found_to_be_own(&self, side: ExprId, other: ExprId) -> bool {
        NarrowEnv::expr_place(self.body, self.res, side).is_some() && self.is_the_callers_own(other)
    }

    /// Whether `root` is a provided value that depends on who's signed in, like `Viewer`. Another value of that type is a
    /// record like any other: the browser may have sent it, or it's a row of the database.
    fn says_who_is_signed_in(&self, root: &PlaceRoot) -> bool {
        let PlaceRoot::Item(key) = root else {
            return false;
        };
        let value = Ty::adt(TypeDefId::Item(key.clone()), []);
        key.kind.is_type() && self.db.signed_in().for_a_guest(&value).is_some()
    }

    /// Which parameter of the function around this body `value` is, or is a part of. `v` in `Viewer v => …` is a part
    /// of what's matched, and a constant of what it's set to.
    fn param_behind(&self, value: ExprId) -> Option<usize> {
        let place = NarrowEnv::expr_place(self.body, self.res, value)?;
        let PlaceRoot::Local(local) = place.root else {
            return None;
        };
        if let Some(at) = self.body.params.iter().position(|param| *param == local) {
            return Some(at);
        }
        let mut exprs = self.body.exprs.iter();
        let matched = exprs.find_map(|(_, expr)| {
            let Expr::Match { value, arms, .. } = expr else {
                return None;
            };
            let mut pats = arms.iter().flat_map(|arm| pats_in(self.body, arm.pat));
            pats.any(|pat| binds(&self.body.pats[pat]) == Some(local))
                .then_some(*value)
        });
        self.param_behind(matched.or_else(|| self.what_it_is_set_to(local))?)
    }

    /// Checks that what fills the `slots` of a called `function` is the caller's own: `user` in `db.todos.forUser(user)`.
    pub(super) fn check_owners(
        &mut self,
        callee: ExprId,
        function: &FnSig,
        slots: &[OwnerSlot],
        args: &[CallArg],
    ) {
        for slot in slots {
            let Some(param) = function.params.get(slot.param) else {
                continue;
            };
            let mut places = args.iter().enumerate();
            let given = places.find(|(at, arg)| {
                (arg.name.as_ref()).map_or(*at == slot.param, |name| param.is_called(name))
            });
            if let Some((_, arg)) = given
                && let Some((value, fields)) = self.not_the_callers(arg.value, &slot.fields)
            {
                let ty = self.type_of_fields(&param.ty, &slot.fields);
                let error = self.somebody_elses(value, fields, &ty, self.quote(callee));
                self.emit_expr(value, error);
            }
        }
    }

    /// The type of the `fields` behind a `ty`.
    fn type_of_fields(&self, ty: &Ty, fields: &[Name]) -> Ty {
        fields.iter().fold(ty.clone(), |ty, name| {
            let mut fields = self.fields_of_object(&ty).into_iter().flatten();
            let field = fields.find(|field| field.name == *name);
            field.map_or(Ty::Unknown, |field| field.ty)
        })
    }

    /// The error for `value` of the type `given`, where only the owner is missing in what's `expected`.
    pub(super) fn mistake_of_owner(
        &self,
        value: ExprId,
        given: &Ty,
        expected: &Ty,
    ) -> Option<Message> {
        let plain = expected.without_owner();
        if !is_owned(expected) || !fits(self.db, given, &plain, FitSite::Normal).is_ok() {
            return None;
        }
        let mut calls = self.body.exprs.iter();
        let asks = calls.find_map(|(_, call)| {
            let Expr::Call { callee, args, .. } = call else {
                return None;
            };
            let mut values = args.iter().flat_map(|arg| self.body.values_of(arg.value));
            values.any(|it| it == value).then_some(*callee)
        });
        let asks = asks.map_or_else(|| self.own_name(), |callee| self.quote(callee));
        Some(self.somebody_elses(value, &[], &plain, asks))
    }

    /// The name of the declaration around this body.
    fn own_name(&self) -> Arg {
        let name = self.item.name.ident().cloned();
        name.unwrap_or_else(Name::missing).into()
    }

    /// `row.owner` for the `fields` `[owner]` of the value `row`. Those of a longer value, like a call's, aren't named.
    fn quote_field(&self, value: ExprId, fields: &[Name]) -> Arg {
        let place = NarrowEnv::expr_place(self.body, self.res, value);
        let Some((PlaceRoot::Local(local), within)) = place.map(|it| (it.root, it.fields)) else {
            return self.quote(value);
        };
        if fields.is_empty() {
            return self.quote(value);
        }
        let mut path = self.body.locals[local].name.to_string();
        for field in within.iter().chain(fields) {
            path.push('.');
            path.push_str(field.as_str());
        }
        path.into()
    }

    /// The error for the `fields` of `value`, a `ty` that nothing says is the caller's, where `asks` needs that.
    fn somebody_elses(&self, value: ExprId, fields: &[Name], ty: &Ty, asks: Arg) -> Message {
        let ty = ty.behind_null();
        let signature = self.db.signature(self.item);
        let own = own_value(self.db, &signature, ty);
        let requires = clause_with(
            &self.db.signature_body(self.item),
            "requires",
            &own.provided,
        );
        let (own, is_there) = (own.field, own.is_there);
        let item = self.db.item(self.item);
        let declared = if let ItemSignatureKind::Function(function) = &signature.kind {
            Some(function)
        } else {
            None
        };
        let runs = declared.map(|it| it.runs);
        let is_sent = item
            .as_ref()
            .zip(runs)
            .is_some_and(|(item, runs)| is_reached_by_a_request(item, runs));
        let may_require = item.as_ref().is_some_and(|item| may_use(item));
        let param = self.param_behind(value);
        // A helper that takes a whole `Viewer` goes on doing so.
        let takes = param.and_then(|at| Some(declared?.params.get(at)?.ty.behind_null()));
        let takes = takes.filter(|ty| self.db.signed_in().for_a_guest(ty).is_some());
        let takes = Arg::Ty(self.print_ty(takes.unwrap_or(ty)));
        let (ty, function) = (Arg::Ty(self.print_ty(ty)), self.own_name());
        let (is_param, value) = (param.is_some(), self.quote_field(value, fields));
        match (is_param, is_there) {
            (true, true) if is_sent => A004::Sent {
                value,
                asks,
                own,
                function,
                ty,
            }
            .into(),
            (true, false) if is_sent => A004::SentToAnyone {
                value,
                asks,
                requires,
                own,
                function,
                ty,
            }
            .into(),
            (true, _) if runs.is_some() && !may_require => A004::Plain {
                value,
                asks,
                function,
                ty,
                takes,
            }
            .into(),
            (_, true) => A004::Unproven {
                value,
                asks,
                own,
                ty,
            }
            .into(),
            (_, false) if may_require => A004::Nobody {
                value,
                asks,
                requires,
                own,
                ty,
            }
            .into(),
            (_, false) => A004::Alone { value, asks, ty }.into(),
        }
    }
}
