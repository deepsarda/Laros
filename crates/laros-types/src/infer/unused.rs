//! A call on a line of its own whose value nothing takes (Language specification → Statements → Blocks and their values).
//! Whether it does anything besides, only the facts of what it calls say. So its error is kept for the graph.

use laros_base::Name;
use laros_diagnostics::messages::T017;
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, LibraryFile};

use crate::fits::is_result_ty;
use crate::ty::Ty;

use super::InferCtx;
use super::result::MemberRef;

impl InferCtx<'_> {
    /// Keeps the error of `call`, which gives `ty`, for the case that it does nothing else. One that copies a record or
    /// makes a case never does.
    pub(super) fn keep_idle_call(&mut self, call: ExprId, ty: &Ty) {
        if !self.is_call_for_a_value(call, ty) {
            return;
        }
        let message = self.message_of_idle_call(call, ty);
        let Expr::Call { callee, .. } = self.body.exprs[call] else {
            return;
        };
        let is_a_copy = matches!(
            self.types.members.get(&callee),
            Some(
                MemberRef::RecordWith { .. }
                    | MemberRef::WithOfEveryCase { .. }
                    | MemberRef::UnionCase { .. }
            )
        );
        if is_a_copy || self.types.cases.contains_key(&callee) {
            self.emit_expr(call, message);
        } else {
            self.types.idle_calls.insert(call, message);
        }
    }

    /// Whether `expr` is a call that gives a value which can get lost. A `Result` has an error of its own.
    pub(super) fn is_call_for_a_value(&self, expr: ExprId, ty: &Ty) -> bool {
        let ty = self.unifier.resolve_deep(ty);
        matches!(self.body.exprs[expr], Expr::Call { .. })
            && !matches!(ty, Ty::Void | Ty::Never)
            && !ty.contains_unknown()
            && !is_result_ty(&ty)
    }

    fn message_of_idle_call(&self, call: ExprId, ty: &Ty) -> Message {
        let ty = self.unifier.resolve_deep(ty);
        let (code, found) = (self.quote(call), Arg::Ty(self.print_ty(&ty)));
        let only = T017::OnlyAValue {
            call: code.clone(),
            found: found.clone(),
        };
        let Expr::Call { callee, args, .. } = &self.body.exprs[call] else {
            return only.into();
        };
        let Expr::Field { base, .. } = self.body.exprs[*callee] else {
            return only.into();
        };
        if self.may_change(base).is_err() {
            return only.into();
        }
        let name = self.quote(base);
        let member = self.types.members.get(callee);
        if let Some(update) = member.and_then(updating_twin) {
            let given = if args.is_empty() { "" } else { "…" };
            let update = format!("{update}({given})");
            return T017::NewValueToUpdate {
                call: code,
                found,
                name,
                update,
            }
            .into();
        }
        let is_with = matches!(
            member,
            Some(MemberRef::RecordWith { .. } | MemberRef::WithOfEveryCase { .. })
        );
        if is_with
            && let [arg] = args.as_slice()
            && let Some(field) = arg.name.clone()
        {
            return T017::NewValueOfAField {
                call: code,
                found,
                name,
                field,
                value: self.quote(arg.value),
            }
            .into();
        }
        let of_base = self.types.expr_ty.get(base);
        if of_base.is_some_and(|of_base| self.unifier.resolve_deep(of_base) == ty) {
            T017::NewValueToAssign {
                call: code,
                found,
                name,
            }
            .into()
        } else {
            only.into()
        }
    }
}

/// The function that changes the value it's called on, where `member` gives a new one: `append` for `appended`.
fn updating_twin(member: &MemberRef) -> Option<Name> {
    let MemberRef::StdMember { key, .. } = member else {
        return None;
    };
    let mut functions = LibraryFile::at(&key.file)?.functions().iter();
    functions.find(|it| it.key == *key)?.marks.updates.clone()
}
