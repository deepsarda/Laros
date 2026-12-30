//! `action(…)` and `formFor(…)`: the task that they run, and the types of what they give (Language
//! specification → Expressions → Calls, rule 7; API reference → 10.1 and 11.1).

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;
use laros_hir::{
    CallArg, Expr, ExprId, LibraryFile, LibraryOwner, LocalOrigin, Resolution, StdId, TypeRefId,
};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::fits::{FormOf, as_result_ty, as_stream_ty, std_adt_named};
use crate::library::declared_as;
use crate::ty::Ty;

use super::super::InferCtx;
use super::function::Receiver;

/// What a run of a task takes, what it gives, its own errors and the progress it reports.
struct Task {
    takes: Ty,
    gives: Ty,
    error: Ty,
    reports: Ty,
}

impl Task {
    /// What the type of an action or a form says about its task.
    fn of(ty: &Ty) -> Option<Self> {
        let Ty::Adt(adt) = ty else { return None };
        let [takes, gives, error, rest @ ..] = &adt.args[..] else {
            return None;
        };
        let is_run = adt.def.is_std_named("Action") || adt.def.is_std_named("Form");
        is_run.then(|| Self {
            takes: takes.clone(),
            gives: gives.clone(),
            error: error.clone(),
            reports: rest.first().cloned().unwrap_or(Ty::Void),
        })
    }

    /// This task as a `Task` of the library.
    fn into_ty(self) -> Ty {
        let chunks = as_stream_ty(&self.gives).map(|(chunk, _)| chunk.clone());
        let done = chunks.map_or_else(|| self.gives.clone(), |it| std_adt_named("List", [it]));
        let of = [self.takes, self.gives, self.error, self.reports, done];
        declared_as("Task", of)
    }

    /// The type of a lambda that's this task. `None` where it says neither a value nor an error: the lambda
    /// says then what it gives, since a `Result` of it must not be lost.
    fn as_lambda(&self) -> Option<Ty> {
        let returns = if let Some((chunk, _)) = as_stream_ty(&self.gives) {
            std_adt_named("Stream", [chunk.clone(), self.error.clone()])
        } else if self.error != Ty::Never {
            std_adt_named("Result", [self.gives.clone(), self.error.clone()])
        } else if self.gives == Ty::Void {
            return None;
        } else {
            self.gives.clone()
        };
        Some(Ty::func([self.takes.clone()], returns))
    }
}

impl InferCtx<'_> {
    /// Types a call of `action` or `formFor`, which `helper` is. The library's file `Task.lr` declares them as
    /// functions on a `Task`, which is read here from the function that they're given.
    pub(super) fn call_with_task(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        helper: StdId,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let name = Name::new(helper.name());
        let Some((first, options)) = args.split_first() else {
            self.emit_expr(expr_id, T015::InvalidTaskArg { name });
            return Ty::Unknown;
        };
        let wanted = expected.map(|expected| self.unifier.resolve_deep(expected));
        let wanted = wanted.as_ref().and_then(Task::of);
        let task = if first.is_lost() {
            None
        } else {
            self.check_task(expr_id, helper, first.value, wanted.as_ref())
        };
        let Some(task) = task else {
            self.read_args(options);
            return Ty::Unknown;
        };
        if helper == StdId::FORM_FOR {
            self.check_form_fields(first.value, &task.takes, FormOf::Page);
        }
        let on = Receiver {
            expr: first.value,
            ty: task.into_ty(),
            is_labeled: false,
        };
        let forms = LibraryFile::forms(LibraryOwner::Declaration("Task"), &name, true);
        let made = self.call_library(
            expr_id,
            callee,
            &name,
            forms,
            Some(on),
            type_args,
            options,
            expected,
        );
        made.unwrap_or(Ty::Unknown)
    }

    /// Checks the first argument `task` of the `call` of `helper`. `None` where it can't be a task, which has its
    /// error then.
    fn check_task(
        &mut self,
        call: ExprId,
        helper: StdId,
        task: ExprId,
        wanted: Option<&Task>,
    ) -> Option<Task> {
        let is_lambda = matches!(self.body.exprs[task], Expr::Lambda(_));
        if !is_lambda && !self.names_a_task(call, helper, task) {
            return None;
        }
        let ty = self.type_expr(task, wanted.and_then(Task::as_lambda).as_ref());
        let Ty::Fn(function) = self.unifier.resolve_deep(&ty) else {
            return None;
        };
        let takes = match &function.params[..] {
            [] => Ty::Void,
            [one] => one.clone(),
            several => {
                let name = helper.name().to_owned();
                let count = Arg::Count(several.len() as u32);
                let named = if let Expr::Path(path) = &self.body.exprs[task] {
                    path.segments.last().map(|name| format!("`{name}`"))
                } else {
                    None
                };
                let said = named.unwrap_or_else(|| "this lambda".to_owned());
                self.emit_expr(
                    task,
                    T015::TaskTakesOne {
                        name,
                        task: said,
                        count,
                    },
                );
                return None;
            }
        };
        let returns = &function.ret;
        let (gives, error) = if let Some((value, error)) = as_result_ty(returns) {
            (value.clone(), error.clone())
        } else if let Some((chunk, error)) = as_stream_ty(returns) {
            let chunks = std_adt_named("Stream", [chunk.clone(), Ty::Never]);
            (chunks, error.clone())
        } else if returns.is_unknown() {
            (Ty::Unknown, Ty::Unknown)
        } else if is_lambda && wanted.is_some_and(|wanted| wanted.gives == Ty::Void) {
            // Its value is dropped, as by any other lambda that's given to a function type with `void`.
            (Ty::Void, Ty::Never)
        } else {
            (returns.clone(), Ty::Never)
        };
        Some(Task {
            takes,
            gives,
            error,
            reports: self.progress_of(task),
        })
    }

    /// Whether `task` names a function that `helper` can run: one of the body around it, which is the task of
    /// one action only, or one of a file.
    fn names_a_task(&mut self, call: ExprId, helper: StdId, task: ExprId) -> bool {
        let is_function = match self.res.expr_resolutions.get(task).cloned() {
            Some(Resolution::Local(local)) => {
                let info = &self.body.locals[local];
                let is_function = matches!(info.origin, LocalOrigin::Function);
                if is_function {
                    let name = info.name.clone();
                    let uses = self.local_task_uses.entry(local).or_insert(0);
                    *uses += 1;
                    if *uses > 1 {
                        self.emit_expr(call, T015::LocalTaskExclusivity { name });
                    }
                }
                is_function
            }
            Some(Resolution::Item(key)) => key.kind == ItemKind::Function,
            // It has its error.
            Some(Resolution::Unknown) => return false,
            Some(
                Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::External(_)
                | Resolution::Std(_)
                | Resolution::Currency(_)
                | Resolution::CaseWaiting
                | Resolution::FieldWaiting,
            )
            | None => false,
        };
        if !is_function {
            let name = helper.name().to_owned();
            self.emit_expr(task, T015::InvalidTaskArg { name });
        }
        is_function
    }

    /// The progress that the function which `task` names reports, by its `reports` clause.
    fn progress_of(&self, task: ExprId) -> Ty {
        let Some(Resolution::Item(key)) = self.res.expr_resolutions.get(task) else {
            return Ty::Void;
        };
        let signature = self.db.signature(key);
        let ItemSignatureKind::Function(sig) = &signature.kind else {
            return Ty::Void;
        };
        let type_args = self.generic_uses.get(&task);
        let type_args = type_args.map_or(&[][..], |it| &it.type_args[..]);
        let reports = sig.reports.first();
        reports.map_or(Ty::Void, |ty| ty.subst_params(type_args))
    }
}
