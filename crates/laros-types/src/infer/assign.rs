//! What may be changed, and by whom: an assignment's target, and what an updating call like
//! `todos.append(todo)` changes (Language specification → Statements → Assignment).

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T014, T015, T016, T027};
use laros_hir::{AssignOp, BinaryOp, Body, Expr, ExprId, LibraryFile, LocalId, Resolution, StmtId};

use crate::fits::{FitSite, as_field_ty, fits};
use crate::library::is_written_with_braces;
use crate::packages::is_of_a_package;
use crate::ty::Ty;

use super::InferCtx;
use super::narrow::{ChangedPlace, NarrowEnv};
use super::result::MemberRef;

/// What an assignment does to a variable, a field or an item on the way to what it assigns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::infer) enum StepUse {
    /// `counts[key] = v` sets the item, so a map needs no such entry yet.
    Set,
    /// `counts[i] += v` changes the item that's there, or panics. A map says what to start with.
    Combined(BinaryOp, ExprId),
    /// `todos[i].done = v` changes a part of the item that's there, or panics.
    Changed,
}

/// Code with variables of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::infer) enum Code {
    /// What the declaration itself holds.
    Item,
    Function(Name),
    Lambda,
    Effect,
    /// A timer's block, an `after response` block or a `cleanup`.
    Block,
}

/// The code at one place, and how many others are around it.
#[derive(Debug, Clone)]
pub(in crate::infer) struct RunningCode {
    pub(in crate::infer) code: Code,
    pub(in crate::infer) depth: usize,
}

/// Why this code can't change a value.
pub(super) enum Refused {
    /// The variable that it belongs to isn't `mut`. Without a name, it belongs to none.
    NotMut(Option<Name>),
    /// It's a variable at the top of a file, where nothing can be `mut`.
    AtTheTop(Name),
    Prop(Name),
    /// It belongs to a `mut` of the code around this one.
    OwnedOutside(Name, Code),
    Store(Name),
    /// `user?.tags`, whose `user` may be `null`.
    BehindNull(ExprId),
    /// `who.name`, where `who` may be in any case of its union.
    InEveryCase(ExprId),
}

/// A call of a method that changes the value in front of it.
pub(in crate::infer) struct UpdatingCall<'a> {
    pub(in crate::infer) call: ExprId,
    pub(in crate::infer) name: &'a Name,
    /// The method that returns a new value instead.
    pub(in crate::infer) twin: Name,
}

/// `target` and what it's a part of, from the inside out: `todos[i].done`, `todos[i]`, `todos`.
pub(super) fn steps(body: &Body, target: ExprId) -> impl Iterator<Item = ExprId> {
    std::iter::successors(Some(target), |&step| {
        if let Expr::Field { base, .. } | Expr::Index { base, .. } = &body.exprs[step] {
            Some(*base)
        } else {
            None
        }
    })
}

impl InferCtx<'_> {
    pub(super) fn check_assign(
        &mut self,
        stmt: StmtId,
        target: ExprId,
        op: AssignOp,
        value: ExprId,
    ) {
        let read = |this: &mut Self, target| this.type_expr(target, None);
        let operator = op.operator();
        let change = operator.map_or(StepUse::Set, |it| StepUse::Combined(it, value));
        let mut target_ty = self.type_target(target, change, read);
        if self.report_field_that_is_only_read(target) {
            target_ty = Ty::Unknown;
        } else if let Some(name) = self.member_that_is_no_field(target) {
            self.emit_expr(target, T016::NotAField { name });
            target_ty = Ty::Unknown;
        } else if let Err(refused) = self.may_change(target) {
            self.emit_refused(target, refused, None);
        }
        if let Some(operator) = operator {
            self.check_operator_of_assign(stmt, target, &target_ty, operator, value);
        } else {
            let _ = self.check_expr(value, &target_ty, FitSite::Normal);
        }
        // Last, since the value is read before the target changes.
        self.end_narrowing_of(ChangedPlace::of_target(self.body, self.res, target));
    }

    /// Says what Laros has for an assignment to a field of the page, like `box.innerHTML = …`, where `dom` leaves that
    /// out. Returns whether it does.
    fn report_field_that_is_only_read(&mut self, target: ExprId) -> bool {
        let Expr::Field { base, name, .. } = &self.body.exprs[target] else {
            return false;
        };
        let Some(of) = self.types.expr_ty.get(*base) else {
            return false;
        };
        let of = self.unifier.resolve_deep(of);
        self.report_member_word(
            target,
            *base,
            of.behind_null(),
            &Name::new(&format!("{name} =")),
        )
    }

    /// The type of the variable `target` that a `field` names. Its control assigns it, so it takes what an assignment
    /// here could change. `None` after an error.
    pub(in crate::infer) fn type_bound(&mut self, target: ExprId) -> Option<Ty> {
        let written = &self.body.exprs[target];
        if !matches!(
            written,
            Expr::Path(_) | Expr::Field { .. } | Expr::Index { .. }
        ) {
            let ty = self.type_expr(target, None);
            if !ty.is_unknown() {
                self.emit_expr(target, T027::NoVariable {});
            }
            return None;
        }
        let ty = self.type_target(target, StepUse::Set, Self::type_unread);
        let ty = self.unifier.resolve_deep(&ty);
        // A field of a form is assigned by its form, whoever has it.
        if ty.contains_unknown() || as_field_ty(ty.behind_null()).is_some() {
            return Some(ty);
        }
        if let Some(name) = self.member_that_is_no_field(target) {
            self.emit_expr(target, T016::NotAField { name });
            return None;
        }
        if let Err(refused) = self.may_change(target) {
            self.emit_refused(target, refused, None);
            return None;
        }
        Some(ty)
    }

    /// Checks `target op= value` as `target = target op value`. What `target` is before that may be known from a
    /// test: a `number?` that isn't `null` adds up like a `number`.
    fn check_operator_of_assign(
        &mut self,
        stmt: StmtId,
        target: ExprId,
        target_ty: &Ty,
        operator: BinaryOp,
        value: ExprId,
    ) {
        let tested = NarrowEnv::expr_place(self.body, self.res, target)
            .and_then(|place| self.narrow.get(&place));
        let before = tested.map_or_else(|| target_ty.clone(), |tested| tested.ty.clone());
        let value_ty = self.type_expr(value, None);
        match self.type_arithmetic(operator, (target, &before), (value, &value_ty)) {
            Ok(result) if fits(self.db, &result, target_ty, FitSite::Normal).is_ok() => {}
            Ok(result) => {
                let [found, expected] = [&result, target_ty].map(|ty| Arg::Ty(self.print_ty(ty)));
                self.emit_stmt(stmt, T010::Mismatch { found, expected });
            }
            Err(message) => self.emit_stmt(stmt, message),
        }
    }

    /// The type of what's in front of a call of `method`. An updating method changes the item in
    /// `todos[i].tags.append(tag)`, or panics, so `todos[i]` can't be `null` there.
    pub(in crate::infer) fn type_receiver(&mut self, receiver: ExprId, method: &Name) -> Ty {
        let body = self.body;
        let has_item =
            steps(body, receiver).any(|step| matches!(body.exprs[step], Expr::Index { .. }));
        if has_item && LibraryFile::has_updating(method) {
            let changed = steps(body, receiver).map(|step| (step, StepUse::Changed));
            self.target_steps.extend(changed);
        }
        self.type_expr(receiver, None)
    }

    /// Checks what's in front of the call of `callee`. For an updating one that's an assignment, written another
    /// way.
    pub(in crate::infer) fn check_receiver(
        &mut self,
        callee: ExprId,
        receiver: ExprId,
        updating: Option<&UpdatingCall<'_>>,
    ) {
        if updating.is_some() {
            if let Err(refused) = self.may_change(receiver) {
                self.emit_refused(receiver, refused, updating);
            }
        } else if self.target_steps.contains_key(&receiver) {
            // A method of the project's own, with the name of an updating one: it only reads the item.
            self.emit_null_in_target(callee);
        }
    }

    /// The type that a value for `target` must have, as `read` types it: the declared one, whatever a test around
    /// it said. `change` is what's done to `target` itself.
    fn type_target(
        &mut self,
        target: ExprId,
        change: StepUse,
        read: impl FnOnce(&mut Self, ExprId) -> Ty,
    ) -> Ty {
        for step in steps(self.body, target) {
            let is_all = step == target;
            let step_use = if is_all { change } else { StepUse::Changed };
            self.target_steps.insert(step, step_use);
        }
        let tested = NarrowEnv::expr_place(self.body, self.res, target)
            .and_then(|place| self.narrow.take(&place));
        let ty = read(self, target);
        if let Some((place, narrowed)) = tested {
            self.narrow.apply(place, narrowed);
        }
        ty
    }

    /// Whether `target` is a part of a package's or the page's own object, which is changed in place. A value
    /// whose type is unknown may be one.
    fn is_part_of_handle(&self, target: ExprId) -> bool {
        steps(self.body, target)
            .skip(1)
            .filter_map(|step| self.types.expr_ty.get(step))
            .map(|ty| self.unifier.resolve_deep(ty))
            .any(|ty| {
                matches!(ty, Ty::JsValue | Ty::Unknown)
                    || matches!(&ty, Ty::Adt(adt) if is_of_a_package(&adt.def))
            })
    }

    /// The name of the member that `target` ends in, if nothing can be stored there: `length` of
    /// `names.length`.
    fn member_that_is_no_field(&self, target: ExprId) -> Option<Name> {
        let Expr::Field { name, .. } = &self.body.exprs[target] else {
            return None;
        };
        let is_field = match self.types.members.get(&target)? {
            // A fact of the library, like the `length` of a list, is a field that code can't write.
            MemberRef::Field { owner, .. } => {
                is_written_with_braces(owner) || self.is_part_of_handle(target)
            }
            MemberRef::CaseField { .. }
            | MemberRef::FieldOfEveryCase { .. }
            | MemberRef::FormField { .. }
            | MemberRef::UnnamedField
            | MemberRef::Unknown => true,
            MemberRef::ImplMethod { .. }
            | MemberRef::StoreFunction { .. }
            | MemberRef::ConstraintMethod { .. }
            | MemberRef::StdMember { .. }
            | MemberRef::RecordWith { .. }
            | MemberRef::NewtypeValue { .. }
            | MemberRef::UnionCase { .. }
            | MemberRef::ProjectMember => self.is_part_of_handle(target),
        };
        (!is_field).then(|| name.clone())
    }

    /// Whether this code may change `target`: a `mut` that it owns, a part of one, or a part of a handle.
    fn may_change(&self, target: ExprId) -> Result<(), Refused> {
        let behind_null = steps(self.body, target)
            .find(|&step| matches!(self.body.exprs[step], Expr::Field { optional: true, .. }));
        if let Some(step) = behind_null {
            return Err(Refused::BehindNull(step));
        }
        let is_in_every_case = |step: &ExprId| {
            let member = self.types.members.get(step);
            matches!(member, Some(MemberRef::FieldOfEveryCase { .. }))
        };
        if is_in_every_case(&target) {
            return Err(Refused::InEveryCase(target));
        }
        if self.is_part_of_handle(target) {
            return Ok(());
        }
        if let Some(step) = steps(self.body, target).find(is_in_every_case) {
            return Err(Refused::InEveryCase(step));
        }
        let root = steps(self.body, target).last();
        let local = match root.and_then(|root| self.res.expr_resolutions.get(root)) {
            Some(Resolution::Local(local)) => *local,
            Some(Resolution::Item(key)) => {
                return Err(match key.name.ident() {
                    Some(name) if key.kind == ItemKind::Store => Refused::Store(name.clone()),
                    Some(name) if key.kind == ItemKind::Constant => Refused::AtTheTop(name.clone()),
                    name => Refused::NotMut(name.cloned()),
                });
            }
            _ => return Err(Refused::NotMut(None)),
        };
        let name = self.body.locals[local].name.clone();
        let Some(owner) = self.local_mut.get(&local) else {
            // The body that made a form or a draft sets its fields, though the variable isn't `mut`. A name that's
            // no member has its own error, and may have meant one.
            let may_be_a_field = steps(self.body, target).any(|step| {
                self.types.field_reads.contains(&step)
                    || self.types.members.get(&step) == Some(&MemberRef::Unknown)
            });
            return if self.is_prop(local) {
                Err(Refused::Prop(name))
            } else if may_be_a_field {
                Ok(())
            } else {
                Err(Refused::NotMut(Some(name)))
            };
        };
        let is_state = matches!(owner.code, Code::Item) && self.scope.in_component;
        if is_state || owner.depth == self.scope.running.depth {
            Ok(())
        } else {
            Err(Refused::OwnedOutside(name, owner.code.clone()))
        }
    }

    pub(super) fn is_prop(&self, local: LocalId) -> bool {
        self.item.kind == ItemKind::Component && self.body.params.contains(&local)
    }

    pub(super) fn emit_refused(
        &mut self,
        target: ExprId,
        refused: Refused,
        updating: Option<&UpdatingCall<'_>>,
    ) {
        match refused {
            Refused::NotMut(variable) => match (updating, variable) {
                (Some(UpdatingCall { call, name, twin }), _) => {
                    let (name, twin) = ((*name).clone(), twin.clone());
                    self.emit_expr(*call, T015::NeedsMutReceiver { name, twin });
                }
                (None, Some(name)) => self.emit_expr(target, T016::NotMutable { name }),
                // A name that nothing declares has its own error.
                (None, None) => {}
            },
            Refused::AtTheTop(name) => self.emit_expr(target, T016::AtTheTopOfAFile { name }),
            Refused::Prop(name) => {
                let component = self.name_of_item();
                self.emit_expr(target, T016::Prop { name, component });
            }
            Refused::OwnedOutside(name, owner) => {
                let owner = match owner {
                    Code::Item => self.name_of_item(),
                    Code::Function(name) => name.into(),
                    Code::Lambda => "the lambda around it".into(),
                    Code::Effect => "the effect around it".into(),
                    Code::Block => "the block around it".into(),
                };
                let here = match self.scope.running.code {
                    Code::Lambda => "this lambda",
                    Code::Function(_) => "this function",
                    Code::Item | Code::Effect | Code::Block => "this block",
                };
                self.emit_expr(target, T016::OwnedOutside { name, owner, here });
            }
            Refused::Store(name) => self.emit_expr(target, T016::Store { name }),
            Refused::BehindNull(step) => self.emit_null_in_target(step),
            Refused::InEveryCase(step) => self.emit_change_in_every_case(step),
        }
    }

    /// Reports that what's in front of the field `step` of a target may be `null`, or why a test doesn't count.
    pub(in crate::infer) fn emit_null_in_target(&mut self, step: ExprId) {
        let Expr::Field { base, name, .. } = &self.body.exprs[step] else {
            return;
        };
        let (base, name) = (*base, name.clone());
        if self.check_narrowing_ended_diagnostic(step, base) {
            return;
        }
        let ty = self.types.expr_ty.get(base).cloned().unwrap_or(Ty::Unknown);
        let ty = self.unifier.resolve_deep(&ty);
        let inner = if let Ty::Nullable(inner) = &ty {
            inner
        } else {
            &ty
        };
        let inner = Arg::Ty(self.print_ty(inner));
        self.emit_expr(step, T014::NullableTarget { inner, name });
    }

    /// What the declaration is called, or "the block around it" for one without a name, like a test.
    pub(super) fn name_of_item(&self) -> Arg {
        let name = self.item.name.ident().cloned();
        name.map_or_else(|| "the block around it".into(), Arg::Name)
    }
}
