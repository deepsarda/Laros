//! Expression, markup element and type-reference name resolution.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{
    Arg,
    messages::{F039, F048},
};

use crate::body::{
    AttrPart, AttrPrefix, AttrValue, Body, CallArg, ElementId, Expr, ExprId, InnerBodyId,
    InnerBodyOrigin, MarkupChild, MatchArmBody, Stmt, StrPart, TypeRef, TypeRefId,
};
use crate::literal::Literal;
use crate::std_lib::{CurrencyId, StdId};

use super::ctx::{Enclosing, ResolveCtx};
use super::init_order::PathUse;
use super::kept::{kept_as, kept_params};
use super::lookup::{Namespace, Next, Place};
use super::member::MemberAt;
use super::{Resolution, ResolveAnchor};

impl ResolveCtx<'_> {
    /// Resolves a value that stands where a text can, all by itself: `hello` in `return hello` may be one
    /// without its quotes.
    pub(super) fn resolve_whole(&mut self, expr: ExprId) {
        self.whole_value = Some(expr);
        self.resolve_expr(expr);
    }

    pub(super) fn resolve_expr(&mut self, expr_id: ExprId) {
        laros_base::maybe_grow(|| self.resolve_expr_inner(expr_id));
    }

    fn resolve_expr_inner(&mut self, expr_id: ExprId) {
        match &self.body.exprs[expr_id] {
            Expr::Path(_) => self.resolve_path(expr_id, Next::Other, PathUse::Refer),
            Expr::Call {
                callee,
                type_args,
                args,
            } => {
                self.called_with_one = match args.as_slice() {
                    [CallArg { name: None, value }] => Some((*callee, *value)),
                    _ => None,
                };
                self.resolve_run(*callee, Next::Arguments, self.enclosing);
                for &ta in type_args {
                    self.resolve_type_ref(ta);
                }
                self.resolve_call_args(*callee, args);
            }
            Expr::Field { .. } => {
                self.resolve_field(expr_id);
            }
            Expr::Index { base, index } => {
                // What an assignment sets has a place of its own, `Viewer[0].name = "Ana"` too.
                if self.caseless.is_none_or(|(at, _)| at != *base) {
                    self.caseless = Some((*base, Place::List));
                }
                self.resolve_expr(*base);
                self.resolve_expr(*index);
            }
            Expr::Unary { operand, .. } | Expr::Try(operand) | Expr::ChainEnd(operand) => {
                self.resolve_expr(*operand);
            }
            Expr::Binary { op, lhs, rhs } => self.resolve_operands(expr_id, *op, *lhs, *rhs),
            Expr::Is { value, target } => {
                self.resolve_expr(*value);
                self.resolve_is_target(*target);
            }
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                self.resolve_expr(*cond);
                self.resolve_whole(*then_expr);
                self.resolve_whole(*else_expr);
            }
            Expr::Match { value, arms, .. } => {
                self.resolve_expr(*value);
                for arm in arms {
                    self.in_scope(|ctx| {
                        ctx.resolve_pat(arm.pat);
                        match arm.body {
                            MatchArmBody::Expr(e) => ctx.resolve_alone(e),
                            MatchArmBody::Block(b) => ctx.resolve_nested_block(b),
                        }
                    });
                }
            }
            Expr::Lambda(ib_id) => {
                // A lambda that isn't handed straight to a call is kept, and runs when it's
                // called, later than the code around it (Lambdas, rule 4).
                self.resolve_lambda(*ib_id, self.enclosing.runs_later());
            }
            Expr::Block(blk) => self.resolve_nested_block(*blk),
            Expr::List(items) => {
                for &e in items {
                    self.resolve_whole(e);
                }
            }
            Expr::Map(entries) => self.resolve_map(entries),
            Expr::Record { ty, fields } => {
                self.resolve_type_ref(*ty);
                self.resolve_record_fields(expr_id, Some(*ty), fields);
            }
            Expr::Braces(fields) => self.resolve_record_fields(expr_id, None, fields),
            Expr::Str {
                parts,
                tag,
                has_escapes,
            } => {
                if let Some(tag) = tag {
                    let next = Next::Text {
                        parts,
                        has_escapes: *has_escapes,
                        whole: expr_id,
                    };
                    self.resolve_path(*tag, next, PathUse::Refer);
                }
                for p in parts {
                    if let StrPart::Interp(e) = p {
                        self.resolve_expr(*e);
                    }
                }
            }
            Expr::Element(el) => self.resolve_element(*el),
            Expr::Timer {
                arg, param, block, ..
            } => {
                if let Some(a) = arg {
                    self.resolve_expr(*a);
                }
                // A timer's block runs later, when the timer fires.
                self.with_enclosing(self.enclosing.runs_later(), |ctx| {
                    ctx.in_scope(|ctx| {
                        if let Some((param_local, param_ty)) = param {
                            ctx.resolve_type_ref(*param_ty);
                            ctx.declare_local(*param_local);
                        }
                        ctx.resolve_nested_block(*block);
                    });
                });
            }
            Expr::Refused { names, value } => {
                // `let a = f() && a.ok` reads all as one value, so `a` is known in it too.
                self.scopes.refuse(names);
                self.resolve_expr(*value);
            }
            Expr::Raise(val) => {
                if let Some(v) = val {
                    self.resolve_expr(*v);
                }
            }
            Expr::SelfValue => {
                if !self.in_impl() {
                    self.report(F039::Outside {}, ResolveAnchor::Expr(expr_id));
                }
            }
            Expr::Missing
            | Expr::Lit(_)
            | Expr::EmptyBraces
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null => {}
        }
    }

    /// A map, or an npm package's object with a field written as a string, like
    /// `{ mode: 1, "function": tool }`: a reserved word, or a name like `Content-Type`. Only the
    /// type expected tells which, so beside a string key a bare one may be a field, which nothing
    /// need declare (Language specification → Expressions → Literals). A string with a hole in it
    /// is no field's name.
    fn resolve_map(&mut self, entries: &[(ExprId, ExprId)]) {
        let may_be_an_object = entries
            .iter()
            .any(|&(key, _)| matches!(self.body.exprs[key], Expr::Lit(Literal::String(_))));
        for &(key, value) in entries {
            if may_be_an_object && matches!(self.body.exprs[key], Expr::Path(_)) {
                self.resolve_key_or_field(key);
            } else {
                self.resolve_expr(key);
            }
            self.resolve_whole(value);
        }
    }

    /// Resolves the bare key `key`, which may be a field's name instead: what's wrong with it as
    /// a value waits for type checking ([`super::BodyResolution::key_errors`]).
    fn resolve_key_or_field(&mut self, key: ExprId) {
        let reported = self.out.diagnostics.len();
        self.resolve_path(key, Next::Other, PathUse::KeyOrField);
        let errors = self.out.diagnostics.drain(reported..);
        self.out.key_errors.extend(errors.map(|error| (key, error)));
    }

    /// The fields the record literal `record` sets, each once (Declarations → Scope, rule 3).
    /// What a field's name means is for type checking: it's found through the record's type,
    /// `ty`, which an npm package's object doesn't write.
    fn resolve_record_fields(
        &mut self,
        record: ExprId,
        ty: Option<TypeRefId>,
        fields: &[(Name, ExprId)],
    ) {
        let mut first: BTreeMap<&Name, u32> = BTreeMap::new();
        for (n, (name, value)) in (0..).zip(fields) {
            let at = |name| ResolveAnchor::ExprName { expr: record, name };
            if let Some(&first) = first.get(name) {
                let line = Arg::Line(self.anchor(at(first)));
                self.report(
                    F048 {
                        name: name.clone(),
                        line,
                    },
                    at(n),
                );
            } else if !name.is_missing() {
                first.insert(name, n);
            }
            if ty.is_some_and(|ty| self.takes_field_name(ty, name)) {
                self.resolve_field_name(*value);
            } else {
                self.resolve_whole(*value);
            }
        }
    }

    /// Resolves the path expression `expr_id`: its head is a value name, and `next` what's
    /// written after it.
    pub(super) fn resolve_path(&mut self, expr_id: ExprId, next: Next<'_>, path_use: PathUse) {
        let Expr::Path(path) = &self.body.exprs[expr_id] else {
            return;
        };
        let Some(first) = path.segments.first() else {
            return;
        };
        if self.db_file_name_part == Some(expr_id) {
            self.out
                .expr_resolutions
                .insert(expr_id, Resolution::Unknown);
            return;
        }
        let caseless = self.caseless.filter(|&(at, _)| at == expr_id);
        let place = caseless.map_or(Place::Any, |(_, place)| place);
        let found = self.lookup_value(first, next, place, ResolveAnchor::Expr(expr_id));
        if !found.used_before_declaration
            && let Resolution::Local(local) = found.resolution
        {
            self.record_use(local, expr_id, path_use);
        }
        self.out.expr_resolutions.insert(expr_id, found.resolution);
    }

    /// The arguments of a call of `callee`, each evaluated by the call. A lambda or a function
    /// handed straight to it may run then, unless a built-in only keeps it, like the task of an
    /// `action(…)`: it's a value there, as it is in a list, and runs later.
    fn resolve_call_args(&mut self, callee: ExprId, args: &[CallArg]) {
        let kept = kept_params(self.body, &self.out, callee);
        for (place, arg) in args.iter().enumerate() {
            self.whole_value = Some(arg.value);
            if kept_as(kept, place, arg).is_some() {
                self.resolve_expr(arg.value);
            } else {
                self.resolve_run(arg.value, Next::Other, self.enclosing);
            }
        }
    }

    /// Resolves an expression a call is handed, its callee or an argument, with `next` after it:
    /// a lambda written there, or a function named there, runs as `enclosing` says, since the
    /// call may run it straight away.
    fn resolve_run(&mut self, expr_id: ExprId, next: Next<'_>, enclosing: Enclosing) {
        if let Expr::Lambda(ib_id) = &self.body.exprs[expr_id] {
            self.resolve_lambda(*ib_id, enclosing);
        } else if let Expr::Path(_) = &self.body.exprs[expr_id] {
            self.with_enclosing(enclosing, |ctx| {
                ctx.resolve_path(expr_id, next, PathUse::Run);
            });
        } else {
            self.with_enclosing(enclosing, |ctx| ctx.resolve_expr(expr_id));
        }
    }

    /// A lambda is resolved where it's written: inside a function of the body it sees that
    /// body's functions like the code around it (Scope, rule 2). An event handler runs on its
    /// event, later than the code around it, whatever it's handed to.
    pub(super) fn resolve_lambda(&mut self, ib_id: InnerBodyId, enclosing: Enclosing) {
        let enclosing = match self.body.inner[ib_id].origin {
            InnerBodyOrigin::EventHandlerLambda => enclosing.runs_later(),
            InnerBodyOrigin::Lambda | InnerBodyOrigin::NestedFunction { .. } => enclosing,
        };
        self.with_enclosing(enclosing, |ctx| ctx.resolve_inner_body(ib_id));
    }

    pub(super) fn resolve_element(&mut self, el_id: ElementId) {
        laros_base::maybe_grow(|| {
            let el = &self.body.elements[el_id];
            // Component tags (`<TodoItem />`, `<Image />`) resolve in file scope / std components;
            // lowercase HTML/SVG tags are validated later against HTML/SVG tag lists.
            if el.is_component && !el.tag.is_missing() {
                let res = self.resolve_global(
                    &el.tag,
                    Namespace::Component,
                    ResolveAnchor::ElementName(el_id),
                );
                self.out.element_resolutions.insert(el_id, res);
            }
            for attr in &el.attrs {
                // An `on:` attribute's value is a handler: it runs on its event.
                let enclosing = match attr.prefix {
                    AttrPrefix::On => self.enclosing.runs_later(),
                    AttrPrefix::Plain | AttrPrefix::Class | AttrPrefix::Style => self.enclosing,
                };
                self.with_enclosing(enclosing, |ctx| match &attr.value {
                    AttrValue::Value(e) if attr.prefix == AttrPrefix::Plain => {
                        ctx.resolve_whole(*e);
                    }
                    AttrValue::Value(e) => ctx.resolve_expr(*e),
                    AttrValue::TextWithHoles(parts) => {
                        for p in parts {
                            if let AttrPart::Hole(e) = p {
                                ctx.resolve_expr(*e);
                            }
                        }
                    }
                    AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
                });
            }
            for child in &el.children {
                match child {
                    MarkupChild::Element(child_el) => self.resolve_element(*child_el),
                    MarkupChild::Insertion(e) => self.resolve_expr(*e),
                    MarkupChild::Stmt(s) => {
                        if let Stmt::Refused(names) = &self.body.stmts[*s] {
                            self.scopes.refuse(names);
                        }
                        self.resolve_stmt(*s);
                    }
                    MarkupChild::Text(_) => {}
                }
            }
        });
    }

    /// The currency `ty_id` names, when it's one bare name, like `Inr`. Only where a currency
    /// is expected is it read as one, and then before any name of the file's: `Money`'s type
    /// argument (Types → Money and Currency, rule 2).
    fn bare_currency(&self, ty_id: TypeRefId) -> Option<CurrencyId> {
        CurrencyId::of(bare_name(self.body, ty_id)?.as_str())
    }

    /// The right side of `is`, a type or a union case written without its fields (Expressions →
    /// is, rule 1). A case has no type arguments, no `?` and no dot, so only a bare name can be
    /// one.
    fn resolve_is_target(&mut self, ty_id: TypeRefId) {
        let Some(name) = bare_name(self.body, ty_id) else {
            self.resolve_type_ref(ty_id);
            return;
        };
        let res = self.resolve_global(name, Namespace::IsTarget, ResolveAnchor::TypeRef(ty_id));
        self.out.type_resolutions.insert(ty_id, res);
    }

    pub(super) fn resolve_type_ref(&mut self, ty_id: TypeRefId) {
        laros_base::maybe_grow(|| match &self.body.types[ty_id] {
            TypeRef::Named { path, args } => {
                let mut head = None;
                if let Some(first) = path.segments.first() {
                    let res =
                        self.resolve_global(first, Namespace::Type, ResolveAnchor::TypeRef(ty_id));
                    let res = self.check_path_members(res, &path.segments, |segment| MemberAt {
                        name: ResolveAnchor::TypeSegment { ty: ty_id, segment },
                        dotted: ResolveAnchor::TypePath {
                            ty: ty_id,
                            last: segment,
                        },
                    });
                    head = Some(res.clone());
                    self.out.type_resolutions.insert(ty_id, res);
                }
                let expects_currency =
                    path.segments.len() == 1 && head == Some(Resolution::Std(StdId::MONEY));
                for &a in args {
                    match self.bare_currency(a).filter(|_| expects_currency) {
                        Some(currency) => {
                            let res = Resolution::Currency(currency);
                            self.out.type_resolutions.insert(a, res);
                        }
                        None => self.resolve_type_ref(a),
                    }
                }
            }
            TypeRef::Nullable(inner) => self.resolve_type_ref(*inner),
            TypeRef::Function { params, ret } => {
                for &p in params {
                    self.resolve_type_ref(p);
                }
                self.resolve_type_ref(*ret);
            }
            TypeRef::Valueless(inner) => self.resolve_type_quietly(*inner),
            TypeRef::Missing => {}
        });
    }

    /// Resolves the type `ty_id`, with no error for a name in it that's found nowhere.
    fn resolve_type_quietly(&mut self, ty_id: TypeRefId) {
        let around = std::mem::replace(&mut self.in_quiet_type, true);
        self.resolve_type_ref(ty_id);
        self.in_quiet_type = around;
    }
}

/// The name `ty_id` is, when it's one name and nothing more: no dot, no type arguments, no `?`.
fn bare_name(body: &Body, ty_id: TypeRefId) -> Option<&Name> {
    match &body.types[ty_id] {
        TypeRef::Named { path, args } => match path.segments.as_slice() {
            [name] if args.is_empty() => Some(name),
            _ => None,
        },
        TypeRef::Nullable(_)
        | TypeRef::Function { .. }
        | TypeRef::Valueless(_)
        | TypeRef::Missing => None,
    }
}
