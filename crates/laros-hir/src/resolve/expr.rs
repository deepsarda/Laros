//! Expression, markup element, pattern, and type-reference name resolution.

use crate::body::{
    AttrPart, AttrValue, ElementId, Expr, ExprId, MarkupChild, MatchArmBody, Pat, PatId, StrPart,
    TypeRef, TypeRefId,
};

use super::{Resolution, ResolveAnchor, ResolveCtx};

impl ResolveCtx<'_> {
    pub(super) fn resolve_expr(&mut self, expr_id: ExprId) {
        laros_base::maybe_grow(|| self.resolve_expr_inner(expr_id));
    }

    fn resolve_expr_inner(&mut self, expr_id: ExprId) {
        match &self.body.exprs[expr_id] {
            Expr::Path(path) => {
                if let Some(first) = path.segments.first() {
                    let res = self.lookup_value_name(first, ResolveAnchor::Expr(expr_id));
                    if let Resolution::Local(loc) = res
                        && let Some(rec_fn) = self.current_recording_reads
                    {
                        if self.body_value_decl_order.contains_key(&loc) {
                            self.fn_value_reads.entry(rec_fn).or_default().push(loc);
                        } else if self.body_function_locals.contains(&loc) {
                            self.fn_calls.entry(rec_fn).or_default().push(loc);
                        }
                    }
                    self.out.expr_resolutions.insert(expr_id, res);
                }
            }
            Expr::Call {
                callee,
                type_args,
                args,
            } => {
                self.resolve_expr(*callee);
                for &ta in type_args {
                    self.resolve_type_ref(ta);
                }
                for arg in args {
                    self.resolve_expr(arg.value);
                }
            }
            Expr::Field { base, .. } => {
                self.resolve_expr(*base);
            }
            Expr::Index { base, index } => {
                self.resolve_expr(*base);
                self.resolve_expr(*index);
            }
            Expr::Unary { operand, .. } | Expr::Try(operand) => {
                self.resolve_expr(*operand);
            }
            Expr::Binary { lhs, rhs, .. } => {
                self.resolve_expr(*lhs);
                self.resolve_expr(*rhs);
            }
            Expr::Is { value, target } => {
                self.resolve_expr(*value);
                self.resolve_type_ref(*target);
            }
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                self.resolve_expr(*cond);
                self.resolve_expr(*then_expr);
                self.resolve_expr(*else_expr);
            }
            Expr::Match { value, arms, .. } => {
                self.resolve_expr(*value);
                for arm in arms {
                    self.push_scope();
                    self.resolve_pat(arm.pat);
                    match arm.body {
                        MatchArmBody::Expr(e) => self.resolve_expr(e),
                        MatchArmBody::Block(b) => self.resolve_block(b, false),
                    }
                    self.pop_scope();
                }
            }
            Expr::Lambda(ib_id) => {
                // Note: a lambda is NOT a named body function, so it does NOT inherit `in_body_function`!
                // (`docs/design.md:28745`: "The lambda in on:click isn't a function of the body, so it doesn't see toggle below it.")
                let prev = self.in_body_function;
                self.in_body_function = false;
                self.resolve_inner_body(*ib_id);
                self.in_body_function = prev;
            }
            Expr::Block(blk) => {
                self.resolve_block(*blk, false);
            }
            Expr::List(items) => {
                for &e in items {
                    self.resolve_expr(e);
                }
            }
            Expr::Map(entries) => {
                for &(k, v) in entries {
                    self.resolve_expr(k);
                    self.resolve_expr(v);
                }
            }
            Expr::Record { ty, fields } => {
                self.resolve_type_ref(*ty);
                for &(_, v) in fields {
                    self.resolve_expr(v);
                }
            }
            Expr::Braces(fields) => {
                for &(_, v) in fields {
                    self.resolve_expr(v);
                }
            }
            Expr::Str { parts, tag } => {
                if let Some(t) = tag {
                    self.resolve_expr(*t);
                }
                for p in parts {
                    if let StrPart::Interp(e) = p {
                        self.resolve_expr(*e);
                    }
                }
            }
            Expr::Element(el) => {
                self.resolve_element(*el);
            }
            Expr::Timer {
                arg, param, block, ..
            } => {
                if let Some(a) = arg {
                    self.resolve_expr(*a);
                }
                if let Some((param_local, param_ty)) = param {
                    self.resolve_type_ref(*param_ty);
                    self.push_scope();
                    self.declare_local(*param_local);
                    self.resolve_block(*block, false);
                    self.pop_scope();
                } else {
                    self.resolve_block(*block, false);
                }
            }
            Expr::Raise(val) => {
                if let Some(v) = val {
                    self.resolve_expr(*v);
                }
            }
            Expr::Missing
            | Expr::Lit(_)
            | Expr::EmptyBraces
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::SelfValue => {}
        }
    }

    pub(super) fn resolve_element(&mut self, el_id: ElementId) {
        laros_base::maybe_grow(|| {
            let el = &self.body.elements[el_id];
            // Component tags (`<TodoItem />`, `<Image />`) resolve in file scope / std components;
            // lowercase HTML/SVG tags are validated later against HTML/SVG tag lists.
            if el.is_component && !el.tag.is_missing() {
                let res = self.lookup_component_name(&el.tag, el_id);
                self.out.element_resolutions.insert(el_id, res);
            }
            for attr in &el.attrs {
                match &attr.value {
                    AttrValue::Value(e) => self.resolve_expr(*e),
                    AttrValue::TextWithHoles(parts) => {
                        for p in parts {
                            if let AttrPart::Hole(e) = p {
                                self.resolve_expr(*e);
                            }
                        }
                    }
                    AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
                }
            }
            for child in &el.children {
                match child {
                    MarkupChild::Element(child_el) => self.resolve_element(*child_el),
                    MarkupChild::Insertion(e) => self.resolve_expr(*e),
                    MarkupChild::Stmt(s) => self.resolve_stmt(*s, false),
                    MarkupChild::Text(_) => {}
                }
            }
        });
    }

    pub(super) fn resolve_pat(&mut self, pat_id: PatId) {
        laros_base::maybe_grow(|| self.resolve_pat_inner(pat_id));
    }

    fn resolve_pat_inner(&mut self, pat_id: PatId) {
        match &self.body.pats[pat_id] {
            Pat::Bind(local) => {
                self.declare_local(*local);
                self.out
                    .pat_resolutions
                    .insert(pat_id, Resolution::Local(*local));
            }
            Pat::Typed { ty, local } => {
                self.resolve_type_ref(*ty);
                self.declare_local(*local);
                self.out
                    .pat_resolutions
                    .insert(pat_id, Resolution::Local(*local));
            }
            Pat::Case { path, args } => {
                if let Some(first) = path.segments.first() {
                    let res = self.lookup_case_or_type(first);
                    self.out.pat_resolutions.insert(pat_id, res);
                }
                for &a in args {
                    self.resolve_pat(a);
                }
            }
            Pat::Or(pats) => {
                for &p in pats {
                    self.resolve_pat(p);
                }
            }
            Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null => {}
        }
    }

    pub(super) fn resolve_type_ref(&mut self, ty_id: TypeRefId) {
        match &self.body.types[ty_id] {
            TypeRef::Named { path, args } => {
                if let Some(first) = path.segments.first() {
                    let res = self.lookup_type_name(first, ty_id);
                    self.out.type_resolutions.insert(ty_id, res);
                }
                for &a in args {
                    self.resolve_type_ref(a);
                }
            }
            TypeRef::Nullable(inner) => self.resolve_type_ref(*inner),
            TypeRef::Function { params, ret } => {
                for &p in params {
                    self.resolve_type_ref(p);
                }
                self.resolve_type_ref(*ret);
            }
            TypeRef::Missing => {}
        }
    }
}
