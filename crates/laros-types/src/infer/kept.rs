//! What a component, a page, a layout or a store keeps for as long as it's there. A `Password` can't be in it, since
//! one lives only where it's dropped soon (Language specification → Declarations → mut, rule 4).

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::BodyNode;
use laros_diagnostics::messages::T043;
use laros_hir::{ElementId, Stmt, StmtId, ValueKind};

use crate::decl::{DeclDb, TypeDeclKind, shown_as};
use crate::fits::{is_std_named, password_in};
use crate::ty::Ty;

use super::InferCtx;

/// Whether a component keeps a value of this kind. It works out the others again from what they read.
const fn is_kept(kind: ValueKind) -> bool {
    !matches!(kind, ValueKind::Derived | ValueKind::Source)
}

impl InferCtx<'_> {
    /// Says so where `stmt`, which stands directly in the body, keeps a `Password`.
    pub(super) fn check_keeps_no_password(&mut self, stmt: StmtId) {
        let Stmt::Value {
            kind, ty, local, ..
        } = self.body.stmts[stmt]
        else {
            return;
        };
        let what = match (kind, shown_as(self.item.kind)) {
            // Neither an address nor the browser's storage takes one, wherever it's declared.
            (ValueKind::UrlMut | ValueKind::LocalMut, _) => return,
            _ if self.item.kind == ItemKind::Store => "a field of a store".to_owned(),
            (ValueKind::Mut, _) => "state".to_owned(),
            (ValueKind::Const, Some(place)) => {
                format!("a constant that stays as long as the {place}")
            }
            _ => return,
        };
        let Some(path) = password_in(self.db, &self.declared_ty(local)) else {
            return;
        };
        let name = &self.body.locals[local].name;
        let field = path.last().unwrap_or(name).clone();
        let name = name.clone();
        let error = T043::Kept { name, what, field };
        self.emit_at_node(BodyNode::Type(ty.into_raw()), error);
    }

    /// The same for the component `key` at one of its tags, where its attributes say what its type parameters stand
    /// for: what it keeps of them may only be a `Password` there.
    pub(super) fn check_tag_keeps_no_password(&mut self, tag: ElementId, key: &ItemKey) {
        let Some(args) = self.types.tag_type_args.get(&tag) else {
            return;
        };
        let args = args.iter().map(|arg| self.unifier.resolve_deep(arg));
        let args: Vec<Ty> = args.collect();
        let holds_one = |ty: &Ty| password_in(self.db, ty).is_some();
        let signature = self.db.signature(key);
        let mut params = signature.type_params().iter().zip(&args);
        let Some((param, arg)) = params.find(|(_, arg)| holds_one(arg)) else {
            return;
        };
        let Some(declared) = self.db.type_decl(key) else {
            return;
        };
        let TypeDeclKind::Store { values, .. } = &declared.kind else {
            return;
        };
        let mut kept = values.iter().filter(|value| is_kept(value.kind));
        let is_one_here = |ty: &Ty| !holds_one(ty) && holds_one(&ty.subst_params(&args));
        let Some(value) = kept.find(|value| is_one_here(&value.ty)) else {
            return;
        };
        let what = if is_std_named(arg.behind_null(), "Password") {
            "a `Password`".to_owned()
        } else {
            format!("a `{}` with a `Password`", self.print_ty(arg))
        };
        let error = T043::KeptByATag {
            component: self.body.elements[tag].tag.clone(),
            name: value.name.clone(),
            param: param.name.clone(),
            what,
        };
        self.emit_element(tag, error);
    }
}
