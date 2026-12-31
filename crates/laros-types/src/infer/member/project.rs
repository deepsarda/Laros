//! What the names of a project's declarations and modules are as values.

use laros_base::{ItemKey, Name};
use laros_hir::{ExprId, ProjectMember};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::library::declared_as;
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;

impl InferCtx<'_> {
    /// The type of `db.trips`, `content.Recipe` or `env.KEY` at `expr_id`.
    pub(in crate::infer) fn type_project_member(
        &mut self,
        expr_id: ExprId,
        member: &ProjectMember,
    ) -> Ty {
        match member {
            ProjectMember::DbFunction(key) | ProjectMember::Shared(key) => {
                self.type_of_item(expr_id, key)
            }
            ProjectMember::Collection(key) => {
                declared_as("Collection", [Ty::adt(TypeDefId::Item(key.clone()), [])])
            }
            ProjectMember::EnvVar { config, name } => self.type_of_variable(config, name),
            ProjectMember::DbFile(_) | ProjectMember::Unknown => Ty::Unknown,
        }
    }

    /// The type of the variable `name` in the `env` block of `config`.
    pub(in crate::infer) fn type_of_variable(&self, config: &ItemKey, name: &Name) -> Ty {
        if let ItemSignatureKind::Config { env } = &self.db.signature(config).kind {
            env.get(name).cloned().unwrap_or(Ty::Unknown)
        } else {
            Ty::Unknown
        }
    }

    /// The type of the name of a declaration of the project, where `expr_id` uses it as a value.
    pub(in crate::infer) fn type_of_item(&mut self, expr_id: ExprId, key: &ItemKey) -> Ty {
        match &self.db.signature(key).kind {
            ItemSignatureKind::Function(_) => self.type_of_function(expr_id, key, None),
            ItemSignatureKind::Constant { ty } | ItemSignatureKind::Metric { ty } => ty.clone(),
            ItemSignatureKind::Cookie { ty } => declared_as("Cookie", [ty.clone()]),
            // A type's name stands before its cases, and a store's before its members.
            ItemSignatureKind::Record { .. }
            | ItemSignatureKind::Component(_)
            | ItemSignatureKind::Page(_)
            | ItemSignatureKind::Layout(_)
            | ItemSignatureKind::Union { .. }
            | ItemSignatureKind::Newtype
            | ItemSignatureKind::Interface { .. }
            | ItemSignatureKind::Collection
            | ItemSignatureKind::Tag { .. }
            | ItemSignatureKind::Impl { .. }
            | ItemSignatureKind::Session { .. }
            | ItemSignatureKind::Store
            | ItemSignatureKind::Config { .. }
            | ItemSignatureKind::Tokens
            | ItemSignatureKind::Theme
            | ItemSignatureKind::Test
            | ItemSignatureKind::Setup
            | ItemSignatureKind::Missing => {
                self.type_of_provided(expr_id, &TypeDefId::Item(key.clone()))
            }
        }
    }
}
