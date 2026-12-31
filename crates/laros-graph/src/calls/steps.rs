//! The steps from a declaration's code to the declarations that it needs, read from the names and the types of the code.

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{BodyNode, BodyPart};
use laros_hir::visit::{BodyVisitor, walk_body, walk_element, walk_expr, walk_inner_body};
use laros_hir::{
    BinaryOp, Body, ElementId, Expr, ExprId, InnerBodyId, ProjectMember, Resolution, StdId,
    TypeRefId,
};
use laros_types::{DeclDb, ImplOf, MemberRef, Ty, TypeDefId, impl_of};

use crate::body_graph::TypedBody;

/// One place in a declaration's code that needs another declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub to: ItemKey,
    pub part: BodyPart,
    /// The code that needs it: a call as a whole, and otherwise the name or the value.
    pub at: BodyNode,
    pub how: How,
}

/// What code does with a declaration that it names, at the time when the value that it stands in is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// It needs its value.
    Read,
    /// It runs it, or gives it to a call, which may.
    Called,
    /// It only holds a function that names it, or that it is, for others to call.
    Kept,
}

/// Each place in `bodies` that calls, shows or hands on a declaration by its name, reads a constant at the top of a file,
/// has the methods of an `impl` picked for a call or a `<`, or builds a record with a default that's worked out. They're
/// in the order in which they're written.
///
/// A method that's called through a `where` has no step, since only the caller knows whose it is.
#[must_use]
pub fn steps(db: &dyn DeclDb, bodies: &[(BodyPart, TypedBody<'_>)]) -> Vec<Step> {
    let mut found = Vec::new();
    for &(part, of) in bodies {
        let mut walk = Walk {
            db,
            of,
            part,
            how: How::Read,
            call: None,
            found,
        };
        walk_body(&mut walk, of.body);
        found = walk.found;
    }
    found
}

struct Walk<'a> {
    db: &'a dyn DeclDb,
    of: TypedBody<'a>,
    part: BodyPart,
    how: How,
    /// What the last call calls, and that call.
    call: Option<(ExprId, ExprId)>,
    found: Vec<Step>,
}

impl BodyVisitor for Walk<'_> {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        let at = match self.call {
            Some((callee, call)) if callee == expr => call,
            _ => expr,
        };
        let at = BodyNode::Expr(at.into_raw());
        self.name(expr, at);
        self.member(expr, at);
        let instantiation = self.of.types.instantiations.get(&expr);
        for picked in instantiation.into_iter().flat_map(|it| &it.impls) {
            self.methods_of(picked.as_ref(), at, How::Kept);
        }
        let value = &body.exprs[expr];
        if let Expr::Record { fields, .. } = value {
            self.record(expr, fields, at);
        }
        if let Expr::Binary {
            op: BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge,
            lhs,
            ..
        } = value
            && let Some(ty) = self.of.types.expr_ty.get(*lhs)
        {
            let order = impl_of(self.db, ty, &TypeDefId::Std(StdId::COMPARABLE));
            self.methods_of(order.as_ref(), at, How::Called);
        }
        if let Expr::Call { callee, .. } = value {
            self.call = Some((*callee, expr));
        }
        // Whatever stands in a call may be run by it. So may what a `match` or a block gives a name to, which the code in
        // it can call.
        let is_run = matches!(
            value,
            Expr::Call { .. } | Expr::Match { .. } | Expr::Block(_)
        );
        let around = if is_run { How::Called } else { How::Read };
        self.inside(around, |this| walk_expr(this, body, expr));
    }

    fn visit_element(&mut self, body: &Body, element: ElementId) {
        self.inside(How::Called, |this| {
            if let Some(Resolution::Item(shown)) = this.of.names.element_resolutions.get(element) {
                this.step(
                    shown,
                    BodyNode::ElementName(element.into_raw()),
                    How::Called,
                );
            }
            walk_element(this, body, element);
        });
    }

    fn visit_inner_body(&mut self, body: &Body, function: InnerBodyId) {
        self.inside(How::Kept, |this| walk_inner_body(this, body, function));
    }

    /// A type runs nothing.
    fn visit_type_ref(&mut self, _: &Body, _: TypeRefId) {}
}

impl Walk<'_> {
    /// Walks code that stands in `around`. The outermost that isn't only read decides: a lambda in a call is the call's,
    /// and a call in a lambda that's kept doesn't run.
    fn inside(&mut self, around: How, walk: impl FnOnce(&mut Self)) {
        let outer = self.how;
        self.how = self.or(around);
        walk(self);
        self.how = outer;
    }

    fn or(&self, how: How) -> How {
        if self.how == How::Read { how } else { self.how }
    }

    fn step(&mut self, to: &ItemKey, at: BodyNode, how: How) {
        self.found.push(Step {
            to: to.clone(),
            part: self.part,
            at,
            how: self.or(how),
        });
    }

    fn name(&mut self, expr: ExprId, at: BodyNode) {
        let names = self.of.names;
        let item = match names.member_resolutions.get(expr) {
            Some(ProjectMember::DbFunction(item) | ProjectMember::Shared(item)) => item,
            Some(
                ProjectMember::DbFile(_)
                | ProjectMember::Collection(_)
                | ProjectMember::EnvVar { .. }
                | ProjectMember::Unknown,
            ) => return,
            None => match names.expr_resolutions.get(expr) {
                Some(Resolution::Item(item)) => item,
                _ => return,
            },
        };
        // Reading a value of a store runs nothing: the store is made where it's shown.
        if item.kind == ItemKind::Constant {
            self.step(item, at, How::Read);
        } else if item.kind == ItemKind::Function {
            self.step(item, at, How::Kept);
        }
    }

    fn member(&mut self, expr: ExprId, at: BodyNode) {
        let called = match self.of.types.members.get(&expr) {
            Some(MemberRef::ImplMethod { method_key, .. }) => Some(method_key),
            Some(MemberRef::StoreFunction { owner, .. }) => owner.key(),
            _ => None,
        };
        if let Some(called) = called {
            self.step(called, at, How::Kept);
        }
    }

    fn methods_of(&mut self, picked: Option<&ImplOf>, at: BodyNode, how: How) {
        let Some(ImplOf::Written(key)) = picked else {
            return;
        };
        if let Some(block) = self.db.item(key) {
            for method in &block.inner {
                self.step(&method.key, at, how);
            }
        }
    }

    /// The record that `expr` builds with `fields`, if another field of it has a default that's worked out.
    fn record(&mut self, expr: ExprId, fields: &[(Name, ExprId)], at: BodyNode) {
        let Some(Ty::Adt(built)) = self.of.types.expr_ty.get(expr) else {
            return;
        };
        let TypeDefId::Item(record) = &built.def else {
            return;
        };
        let body = self.db.signature_body(record);
        let mut defaults = body.signature_entries.field_defaults.iter();
        let is_worked_out = defaults.any(|&(field, default)| {
            let name = &body.locals[field].name;
            let is_fixed = matches!(body.exprs[default], Expr::Lit(_) | Expr::Null);
            !is_fixed && fields.iter().all(|(given, _)| given != name)
        });
        if is_worked_out {
            self.step(record, at, How::Read);
        }
    }
}
