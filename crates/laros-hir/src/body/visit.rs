//! Reusable, stack-safe, exhaustive visitor over position-free HIR [`Body`] trees.
//!
//! Exported as `laros_hir::visit`. The default traversal reaches **every** node a body holds:
//! each statement, expression, markup element, pattern, type reference and inner body (nested
//! function or lambda, with every type and all the code its signature writes), in written
//! order, except that a function type's parameters always come before its return type, since it
//! can be written either way (`B changed(A a)`, `(A) => B`). A visitor that overrides a hook and
//! still wants the default recursion calls the matching `walk_*` function.

use super::model::{
    AttrPart, AttrValue, BlockId, Body, CallArg, ClauseTypes, ElementId, ElseBranch, Expr, ExprId,
    InnerBodyId, LocalId, MarkupChild, MatchArmBody, MemberAttrArgs, Pat, PatId, Stmt, StmtId,
    StrPart, TypeRef, TypeRefId,
};

/// Visitor over a position-free [`Body`] HIR tree with exhaustive default traversal.
///
/// Implementors override only the hooks they need and delegate to the `walk_*` functions for
/// the default recursion. [`walk_body`] starts a traversal at a signature body's types (its
/// [`SignatureTypes`](super::model::SignatureTypes)), then its code (its
/// [`SignatureEntries`](super::model::SignatureEntries)), then the body's root block.
pub trait BodyVisitor: Sized {
    fn visit_block(&mut self, body: &Body, block_id: BlockId) {
        walk_block(self, body, block_id);
    }

    fn visit_stmt(&mut self, body: &Body, stmt_id: StmtId) {
        walk_stmt(self, body, stmt_id);
    }

    fn visit_expr(&mut self, body: &Body, expr_id: ExprId) {
        walk_expr(self, body, expr_id);
    }

    fn visit_element(&mut self, body: &Body, el_id: ElementId) {
        walk_element(self, body, el_id);
    }

    fn visit_pat(&mut self, body: &Body, pat_id: PatId) {
        walk_pat(self, body, pat_id);
    }

    fn visit_type_ref(&mut self, body: &Body, ty_id: TypeRefId) {
        walk_type_ref(self, body, ty_id);
    }

    /// A nested `function` (reached from [`Stmt::Function`]) or a lambda (reached from
    /// [`Expr::Lambda`]).
    fn visit_inner_body(&mut self, body: &Body, ib_id: InnerBodyId) {
        walk_inner_body(self, body, ib_id);
    }
}

/// Visits a whole body: a signature body's types in written order, then its code, then the
/// body's root block. A block body's parameters have no types of their own to visit: theirs
/// are the signature body's.
pub fn walk_body<V: BodyVisitor>(visitor: &mut V, body: &Body) {
    for ty in body.signature_types.roots() {
        visitor.visit_type_ref(body, ty);
    }
    walk_signature_entries(visitor, body);
    visitor.visit_block(body, body.root);
}

/// Visits a signature body's code in written order: the declaration's attribute arguments,
/// then each parameter's or field's attribute arguments and its default, then the attribute
/// arguments of a union's members and of a config's `env` entries. A body that isn't a
/// signature body has none.
pub fn walk_signature_entries<V: BodyVisitor>(visitor: &mut V, body: &Body) {
    let entries = &body.signature_entries;
    visit_args(visitor, body, entries.attr_args.iter().map(|e| &e.args));
    for &param in &body.params {
        let (attr_args, defaults) = (&entries.param_attr_args, &entries.param_defaults);
        visit_member_code(visitor, body, param, attr_args, defaults);
    }
    for &field in &body.fields {
        let (attr_args, defaults) = (&entries.field_attr_args, &entries.field_defaults);
        visit_member_code(visitor, body, field, attr_args, defaults);
    }
    let union = entries.union_attr_args.iter().map(|e| &e.args);
    visit_args(visitor, body, union);
    visit_args(visitor, body, entries.env_attr_args.iter().map(|e| &e.args));
}

/// Visits the arguments of attributes, each attribute's in turn.
fn visit_args<'b, V: BodyVisitor>(
    visitor: &mut V,
    body: &Body,
    attributes: impl Iterator<Item = &'b Option<Vec<CallArg>>>,
) {
    for arg in attributes.flatten().flatten() {
        visitor.visit_expr(body, arg.value);
    }
}

/// Visits the code standing in one parameter or field, `member`: its attributes' arguments,
/// then its default.
fn visit_member_code<V: BodyVisitor>(
    visitor: &mut V,
    body: &Body,
    member: LocalId,
    attr_args: &[MemberAttrArgs],
    defaults: &[(LocalId, ExprId)],
) {
    let own = attr_args.iter().filter(|entry| entry.member == member);
    visit_args(visitor, body, own.map(|entry| &entry.args));
    visit_default(visitor, body, member, defaults);
}

/// Visits the default of the parameter or field `member`, if it has one.
fn visit_default<V: BodyVisitor>(
    visitor: &mut V,
    body: &Body,
    member: LocalId,
    defaults: &[(LocalId, ExprId)],
) {
    for &(_, default) in defaults.iter().filter(|&&(local, _)| local == member) {
        visitor.visit_expr(body, default);
    }
}

/// Visits every statement in `block_id` in written order (stack-guarded via `maybe_grow`).
pub fn walk_block<V: BodyVisitor>(visitor: &mut V, body: &Body, block_id: BlockId) {
    laros_base::maybe_grow(|| {
        for &stmt_id in &body.blocks[block_id].stmts {
            visitor.visit_stmt(body, stmt_id);
        }
    });
}

/// Visits all child type references, expressions, blocks, elements, inner bodies and nested
/// statements of `stmt_id` in written order (stack-guarded via `maybe_grow`).
pub fn walk_stmt<V: BodyVisitor>(visitor: &mut V, body: &Body, stmt_id: StmtId) {
    laros_base::maybe_grow(|| match &body.stmts[stmt_id] {
        Stmt::Value {
            attr_args,
            ty,
            init,
            ..
        } => {
            visit_args(visitor, body, attr_args.iter().map(|entry| &entry.args));
            visitor.visit_type_ref(body, *ty);
            if let Some(e) = init {
                visitor.visit_expr(body, *e);
            }
        }
        Stmt::Ref { ty, .. } => visitor.visit_type_ref(body, *ty),
        Stmt::Mount {
            ty, init, cleanup, ..
        } => {
            visitor.visit_type_ref(body, *ty);
            visitor.visit_expr(body, *init);
            if let Some(cl) = cleanup {
                visitor.visit_block(body, *cl);
            }
        }
        Stmt::Effect { block, cleanup } => {
            visitor.visit_block(body, *block);
            if let Some(cl) = cleanup {
                visitor.visit_block(body, *cl);
            }
        }
        Stmt::Function(ib_id) => visitor.visit_inner_body(body, *ib_id),
        Stmt::Assign { target, value, .. } => {
            visitor.visit_expr(body, *target);
            visitor.visit_expr(body, *value);
        }
        Stmt::Expr(e) | Stmt::Return(Some(e)) | Stmt::Assert(e) | Stmt::Provide(e) => {
            visitor.visit_expr(body, *e);
        }
        Stmt::If {
            cond,
            then_block,
            else_branch,
        } => {
            visitor.visit_expr(body, *cond);
            visitor.visit_block(body, *then_block);
            match else_branch {
                Some(ElseBranch::Block(b)) => visitor.visit_block(body, *b),
                Some(ElseBranch::ElseIf(s)) => visitor.visit_stmt(body, *s),
                None => {}
            }
        }
        Stmt::For {
            ty,
            items,
            key,
            body: blk,
            ..
        } => {
            visitor.visit_type_ref(body, *ty);
            visitor.visit_expr(body, *items);
            if let Some(k) = key {
                visitor.visit_expr(body, *k);
            }
            visitor.visit_block(body, *blk);
        }
        Stmt::While { cond, body: blk } => {
            visitor.visit_expr(body, *cond);
            visitor.visit_block(body, *blk);
        }
        Stmt::AfterResponse(blk) => visitor.visit_block(body, *blk),
        Stmt::Markup(el_id) => visitor.visit_element(body, *el_id),
        Stmt::Head(entries) => {
            for entry in entries {
                visitor.visit_expr(body, entry.value());
            }
        }
        Stmt::Mock { target, value } => {
            visitor.visit_expr(body, *target);
            visitor.visit_expr(body, *value);
        }
        Stmt::Setting { value, nested, .. } => {
            if let Some(value) = value {
                visitor.visit_expr(body, *value);
            }
            for &stmt in nested {
                visitor.visit_stmt(body, stmt);
            }
        }
        Stmt::EnvDefault { value, .. } => visitor.visit_expr(body, *value),
        Stmt::Catch { block, .. } => visitor.visit_block(body, *block),
        Stmt::Return(None)
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Style(_)
        | Stmt::Refused(_)
        | Stmt::Missing => {}
    });
}

/// Visits all child expressions, type references, patterns, blocks, elements and inner bodies
/// of `expr_id` in written order (stack-guarded via `maybe_grow`).
pub fn walk_expr<V: BodyVisitor>(visitor: &mut V, body: &Body, expr_id: ExprId) {
    laros_base::maybe_grow(|| match &body.exprs[expr_id] {
        Expr::Lambda(ib_id) => visitor.visit_inner_body(body, *ib_id),
        Expr::Call {
            callee,
            type_args,
            args,
        } => {
            visitor.visit_expr(body, *callee);
            for &ta in type_args {
                visitor.visit_type_ref(body, ta);
            }
            for arg in args {
                visitor.visit_expr(body, arg.value);
            }
        }
        Expr::Field { base, .. } => visitor.visit_expr(body, *base),
        Expr::Index { base, index } => {
            visitor.visit_expr(body, *base);
            visitor.visit_expr(body, *index);
        }
        Expr::Unary { operand, .. } | Expr::Try(operand) | Expr::ChainEnd(operand) => {
            visitor.visit_expr(body, *operand);
        }
        Expr::Binary { lhs, rhs, .. } => {
            visitor.visit_expr(body, *lhs);
            visitor.visit_expr(body, *rhs);
        }
        Expr::Is { value, target } => {
            visitor.visit_expr(body, *value);
            visitor.visit_type_ref(body, *target);
        }
        Expr::If {
            cond,
            then_expr,
            else_expr,
        } => {
            visitor.visit_expr(body, *cond);
            visitor.visit_expr(body, *then_expr);
            visitor.visit_expr(body, *else_expr);
        }
        Expr::Match { value, arms, .. } => {
            visitor.visit_expr(body, *value);
            for arm in arms {
                visitor.visit_pat(body, arm.pat);
                match arm.body {
                    MatchArmBody::Expr(e) => visitor.visit_expr(body, e),
                    MatchArmBody::Block(b) => visitor.visit_block(body, b),
                }
            }
        }
        Expr::Block(b) => visitor.visit_block(body, *b),
        Expr::List(items) => {
            for &e in items {
                visitor.visit_expr(body, e);
            }
        }
        Expr::Map(entries) => {
            for &(k, v) in entries {
                visitor.visit_expr(body, k);
                visitor.visit_expr(body, v);
            }
        }
        Expr::Record { ty, fields } => {
            visitor.visit_type_ref(body, *ty);
            for &(_, v) in fields {
                visitor.visit_expr(body, v);
            }
        }
        Expr::Braces(fields) => {
            for &(_, v) in fields {
                visitor.visit_expr(body, v);
            }
        }
        Expr::Str { parts, tag, .. } => {
            if let Some(t) = tag {
                visitor.visit_expr(body, *t);
            }
            for p in parts {
                match p {
                    StrPart::Interp(e) => visitor.visit_expr(body, *e),
                    StrPart::Text(_) => {}
                }
            }
        }
        Expr::Element(el_id) => visitor.visit_element(body, *el_id),
        Expr::Timer {
            arg, param, block, ..
        } => {
            if let Some(a) = arg {
                visitor.visit_expr(body, *a);
            }
            if let Some((_, param_ty)) = param {
                visitor.visit_type_ref(body, *param_ty);
            }
            visitor.visit_block(body, *block);
        }
        Expr::Raise(Some(value)) | Expr::Refused { value, .. } => {
            visitor.visit_expr(body, *value);
        }
        Expr::Raise(None)
        | Expr::Missing
        | Expr::Path(_)
        | Expr::Lit(_)
        | Expr::EmptyBraces
        | Expr::NotFound
        | Expr::Nothing
        | Expr::Null
        | Expr::SelfValue => {}
    });
}

/// Visits all attribute expressions and markup children of `el_id` in written order
/// (stack-guarded via `maybe_grow`).
pub fn walk_element<V: BodyVisitor>(visitor: &mut V, body: &Body, el_id: ElementId) {
    laros_base::maybe_grow(|| {
        let el = &body.elements[el_id];
        for attr in &el.attrs {
            match &attr.value {
                AttrValue::Value(e) => visitor.visit_expr(body, *e),
                AttrValue::TextWithHoles(parts) => {
                    for p in parts {
                        match p {
                            AttrPart::Hole(e) => visitor.visit_expr(body, *e),
                            AttrPart::Text(_) => {}
                        }
                    }
                }
                AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
            }
        }
        for child in &el.children {
            match child {
                MarkupChild::Element(c) => visitor.visit_element(body, *c),
                MarkupChild::Insertion(e) => visitor.visit_expr(body, *e),
                MarkupChild::Stmt(s) => visitor.visit_stmt(body, *s),
                MarkupChild::Text(_) => {}
            }
        }
    });
}

/// Visits the type references and sub-patterns of `pat_id` in written order
/// (stack-guarded via `maybe_grow`).
pub fn walk_pat<V: BodyVisitor>(visitor: &mut V, body: &Body, pat_id: PatId) {
    laros_base::maybe_grow(|| match &body.pats[pat_id] {
        Pat::Typed { ty, .. } => visitor.visit_type_ref(body, *ty),
        Pat::Case { args: pats, .. } | Pat::Or(pats) => {
            for &p in pats {
                visitor.visit_pat(body, p);
            }
        }
        Pat::Missing | Pat::Wildcard | Pat::Bind(_) | Pat::Lit(_) | Pat::Null => {}
    });
}

/// Visits the type arguments, the inner type of a nullable or a valueless one, or the parameters'
/// types and then the return type of `ty_id` (stack-guarded via `maybe_grow`).
pub fn walk_type_ref<V: BodyVisitor>(visitor: &mut V, body: &Body, ty_id: TypeRefId) {
    laros_base::maybe_grow(|| match &body.types[ty_id] {
        TypeRef::Named { args, .. } => {
            for &a in args {
                visitor.visit_type_ref(body, a);
            }
        }
        TypeRef::Nullable(inner) | TypeRef::Valueless(inner) => {
            visitor.visit_type_ref(body, *inner);
        }
        TypeRef::Function { params, ret } => {
            for &p in params {
                visitor.visit_type_ref(body, p);
            }
            visitor.visit_type_ref(body, *ret);
        }
        TypeRef::Missing => {}
    });
}

/// Visits an inner body in written order: its attributes' arguments, its return type, each
/// parameter's type and default, its clauses' types, and its block.
pub fn walk_inner_body<V: BodyVisitor>(visitor: &mut V, body: &Body, ib_id: InnerBodyId) {
    laros_base::maybe_grow(|| {
        let ib = &body.inner[ib_id];
        visit_args(visitor, body, ib.attr_args.iter().map(|entry| &entry.args));
        if let Some(ret) = ib.return_type {
            visitor.visit_type_ref(body, ret);
        }
        for &(param, ty) in &ib.params {
            visitor.visit_type_ref(body, ty);
            visit_default(visitor, body, param, &ib.param_defaults);
        }
        for &ty in ib.clauses.iter().flat_map(ClauseTypes::written) {
            visitor.visit_type_ref(body, ty);
        }
        visitor.visit_block(body, ib.block);
    });
}
