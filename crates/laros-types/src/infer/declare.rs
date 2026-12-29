//! The types and lifetimes of the names that a block declares.

use laros_hir::{InnerBody, LocalId, Stmt, StmtId, TypeRefId, ValueKind};

use crate::ty::Ty;

use super::InferCtx;
use super::assign::Code;
use super::narrow::NarrowLifetime;

impl InferCtx<'_> {
    /// Gives the names that these statements declare their types, before any of the statements is checked: a
    /// function calls one that stands further down, and a `head` reads any value of its page (Language
    /// specification → Declarations → Scope, rule 2).
    pub(super) fn declare_names(&mut self, stmts: &[StmtId]) {
        for &stmt in stmts {
            let body = self.body;
            if let Stmt::Value {
                kind, ty, local, ..
            } = body.stmts[stmt]
            {
                self.declare_value(kind, ty, local);
            } else if let Stmt::Ref { ty, local } | Stmt::Mount { ty, local, .. } = body.stmts[stmt]
            {
                let ty = self.lower_type_ref(ty);
                self.local_ty.insert(local, ty);
                self.local_lifetime.insert(local, NarrowLifetime::Reactive);
            } else if let Stmt::Function(function) = body.stmts[stmt] {
                self.declare_function(&body.inner[function]);
            }
        }
    }

    fn declare_value(&mut self, kind: ValueKind, ty: TypeRefId, local: LocalId) {
        let ty = self.lower_type_ref(ty);
        self.local_ty.insert(local, ty);
        if matches!(
            kind,
            ValueKind::Mut | ValueKind::UrlMut | ValueKind::LocalMut
        ) {
            self.local_mut.insert(local, self.scope.running.clone());
        }
        // A function in a component has a `mut` of its own like any other.
        let is_state = self.scope.in_component && matches!(self.scope.running.code, Code::Item);
        let lifetime = match kind {
            ValueKind::Const => NarrowLifetime::Immutable,
            ValueKind::Mut if !is_state => NarrowLifetime::FunctionMut,
            ValueKind::Mut
            | ValueKind::Derived
            | ValueKind::Source
            | ValueKind::UrlMut
            | ValueKind::LocalMut => NarrowLifetime::Reactive,
        };
        self.local_lifetime.insert(local, lifetime);
    }

    fn declare_function(&mut self, function: &InnerBody) {
        let mut params = Vec::with_capacity(function.params.len());
        for &(param, ty) in &function.params {
            let ty = self.lower_type_ref(ty);
            self.local_ty.insert(param, ty.clone());
            self.local_lifetime.insert(param, NarrowLifetime::Immutable);
            params.push(ty);
        }
        let ret = function
            .return_type
            .map_or(Ty::Void, |ty| self.lower_type_ref(ty));
        if let Some(local) = function.local {
            self.local_ty.insert(local, Ty::func(params, ret));
            self.local_lifetime.insert(local, NarrowLifetime::Immutable);
        }
    }

    /// The type that [`declare_names`](Self::declare_names) gave `local`.
    pub(super) fn declared_ty(&self, local: LocalId) -> Ty {
        self.local_ty.get(local).cloned().unwrap_or(Ty::Unknown)
    }
}
