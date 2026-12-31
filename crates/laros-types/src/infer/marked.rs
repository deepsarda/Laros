//! Which functions outside `db/` say whether they read or write: each that calls a service itself, and no other (The
//! Guide → Call outside services).

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::T035;
use laros_diagnostics::{ItemPart, Message};
use laros_hir::{Expr, ExprId, FileKind, ProjectMember, Resolution, Runs, classify_file_kind};

use crate::decl::{DeclDb, marks_of};
use crate::packages::is_of_a_package;
use crate::ty::Ty;

use super::InferCtx;
use super::member::written_path;
use super::result::MemberRef;

impl InferCtx<'_> {
    /// Checks that a function which calls a service itself has `@reads` or `@writes`, and that one which calls none
    /// has neither, since it reads and writes what the functions that it calls do. What the code of anything else may
    /// call is for the graph.
    pub(super) fn check_marks(&mut self) {
        if self.item.kind != ItemKind::Function || self.item.container.is_some() {
            return;
        }
        let (Some(function), Some(item)) = (self.item.name.ident(), self.db.item(self.item)) else {
            return;
        };
        let mut calls: Vec<(ExprId, ExprId)> = Vec::new();
        for (call, expr) in self.body.exprs.iter() {
            if let Expr::Call { callee, .. } = expr {
                calls.push((call, *callee));
            }
        }
        let services = calls.iter().filter(|(_, it)| self.is_of_a_service(*it));
        let services: Vec<(ExprId, ExprId)> = services.copied().collect();
        match marks_of(&item)[..] {
            [] => {
                for (call, callee) in services {
                    let function = function.clone();
                    let name = written_path(self.body, callee).unwrap_or_default();
                    let error = T035::CallsAService {
                        function,
                        call: name,
                    };
                    self.emit_expr(call, error);
                }
            }
            [(at, mark)] if services.is_empty() && self.knows_each_call() => {
                let (function, mark) = (function.clone(), mark.clone());
                let error: Message = if let Some((called, does)) = self.marked_among(&calls, &mark)
                {
                    T035::RepeatsAMark {
                        function,
                        mark,
                        called,
                        does,
                    }
                    .into()
                } else {
                    T035::NeedsNoMark { function, mark }.into()
                };
                self.emit_item(ItemPart::Attr(at), error);
            }
            [_, ..] => {}
        }
    }

    /// Whether `callee` is a function of the library that calls another service.
    fn is_of_a_service(&self, callee: ExprId) -> bool {
        if let Some(MemberRef::StdMember { key, .. }) = self.types.members.get(&callee) {
            Runs::of(key).is_some_and(Runs::calls_a_service)
        } else {
            false
        }
    }

    /// Whether it's sure that no call here reaches a service unseen, as one into a package may. In `db/`, every
    /// function has its mark, and a file whose own name or folder is wrong may belong there.
    fn knows_each_call(&self) -> bool {
        let is_of_package = |ty: &Ty| {
            matches!(ty, Ty::Adt(adt) if is_of_a_package(&adt.def))
                || matches!(ty, Ty::Fn(function) if function.is_foreign())
        };
        let mut types = self.types.expr_ty.iter();
        let file = classify_file_kind(&self.item.file);
        self.mistakes_so_far() == 0
            && file.kind != FileKind::Database
            && file.diagnostics.is_empty()
            && !types.any(|(_, ty)| ty.any_node(&is_of_package))
    }

    /// The function with a mark that one of `calls` calls, as it's written there, and its mark: the first with this
    /// `mark`, or else the first of all.
    fn marked_among(&self, calls: &[(ExprId, ExprId)], mark: &Name) -> Option<(String, Name)> {
        let marked = calls.iter().filter_map(|&(_, callee)| {
            let named = self.res.expr_resolutions.get(callee);
            let member = self.res.member_resolutions.get(callee);
            let key = if let Some(Resolution::Item(key)) = named {
                key
            } else if let Some(ProjectMember::DbFunction(key) | ProjectMember::Shared(key)) = member
            {
                key
            } else {
                return None;
            };
            let item = self.db.item(key).filter(|_| key != self.item)?;
            let (_, does) = *marks_of(&item).first()?;
            Some((written_path(self.body, callee)?, does.clone()))
        });
        let marked: Vec<(String, Name)> = marked.collect();
        let same = marked.iter().find(|(_, does)| does == mark);
        same.or(marked.first()).cloned()
    }
}
