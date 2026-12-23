//! Expression, markup element and type-reference name resolution.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{Arg, Code};

use crate::body::{
    AttrPart, AttrPrefix, AttrValue, Body, CallArg, ElementId, Expr, ExprId, InnerBodyId,
    InnerBodyOrigin, LocalId, MarkupChild, MatchArmBody, StrPart, TypeRef, TypeRefId,
};

use super::ctx::{Enclosing, ResolveCtx};
use super::init_order::{DeclKind, PathUse, Use};
use super::lookup::{Namespace, Next};
use super::member::MemberAt;
use super::misspelled_keyword::{Alone, Leaves};
use super::{BodyResolution, Resolution, ResolveAnchor};
use crate::literal::Literal;
use crate::std_lib::{CurrencyId, StdId};

/// The task lambda a call hands to `action(...)` or `formFor(...)` as its first argument: it
/// runs later, on submit, as a waited call.
pub(crate) fn task_lambda(
    body: &Body,
    resolution: &BodyResolution,
    callee: ExprId,
    args: &[CallArg],
) -> Option<InnerBodyId> {
    let Some(Resolution::Std(id)) = resolution.expr_resolutions.get(callee) else {
        return None;
    };
    if !id.takes_task_lambda() {
        return None;
    }
    if let Expr::Lambda(ib_id) = body.exprs[args.first()?.value] {
        Some(ib_id)
    } else {
        None
    }
}

impl ResolveCtx<'_> {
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
                self.resolve_run(*callee, Next::Arguments, self.enclosing);
                for &ta in type_args {
                    self.resolve_type_ref(ta);
                }
                self.resolve_call_args(*callee, args);
            }
            Expr::Field { .. } => {
                self.resolve_field(expr_id, None);
            }
            Expr::Index { base, index } => {
                self.resolve_expr(*base);
                self.resolve_expr(*index);
            }
            Expr::Unary { operand, .. } | Expr::Try(operand) | Expr::ChainEnd(operand) => {
                self.resolve_expr(*operand);
            }
            Expr::Binary { op, lhs, rhs } => self.resolve_operands(expr_id, *op, *lhs, *rhs),
            Expr::Is { value, target } => {
                self.resolve_expr(*value);
                self.resolve_is_target(*value, *target);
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
                    self.in_scope(|ctx| {
                        ctx.resolve_pat(arm.pat);
                        ctx.leaving(ctx.leaves_in_arm(arm.pat), |ctx| match arm.body {
                            MatchArmBody::Expr(e) => ctx.resolve_alone(e, Alone::Arm),
                            MatchArmBody::Block(b) => ctx.resolve_nested_block(b),
                        });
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
                    self.resolve_expr(e);
                }
            }
            Expr::Map(entries) => self.resolve_map(entries),
            Expr::Record { ty, fields } => {
                self.resolve_type_ref(*ty);
                self.resolve_record_fields(expr_id, Some(*ty), fields);
            }
            Expr::Braces(fields) => self.resolve_record_fields(expr_id, None, fields),
            Expr::Str { parts, tag } => {
                if let Some(tag) = tag {
                    self.resolve_path(*tag, Next::Text(parts), PathUse::Refer);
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
                        ctx.leaving(Leaves::function(), |ctx| ctx.resolve_nested_block(*block));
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
                    self.report(Code::F039, ResolveAnchor::Expr(expr_id), Vec::new());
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
            self.resolve_expr(value);
        }
    }

    /// Resolves the bare key `key`, which may be a field's name instead: what's wrong with it as
    /// a value waits for type checking ([`BodyResolution::key_errors`]).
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
                let place = Arg::At(self.anchor(at(first)));
                self.report(Code::F048, at(n), vec![Arg::Name(name.clone()), place]);
            } else if !name.is_missing() {
                first.insert(name, n);
            }
            if ty.is_some_and(|ty| self.takes_field_name(ty, name)) {
                self.resolve_field_name(*value);
            } else {
                self.resolve_expr(*value);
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
        let found = self.lookup_value(first, next, ResolveAnchor::Expr(expr_id));
        if !found.used_before_declaration
            && let Resolution::Local(local) = found.resolution
        {
            self.record_use(local, expr_id, path_use);
        }
        self.out.expr_resolutions.insert(expr_id, found.resolution);
    }

    /// A task lambda handed to `action(...)` or `formFor(...)` runs later, on submit; every
    /// other argument is evaluated by the call, and a lambda or function handed straight to it
    /// may run then.
    fn resolve_call_args(&mut self, callee: ExprId, args: &[CallArg]) {
        let task = task_lambda(self.body, &self.out, callee, args);
        for (index, arg) in args.iter().enumerate() {
            let enclosing = if index == 0 && task.is_some() {
                self.enclosing.runs_later()
            } else {
                self.enclosing
            };
            self.resolve_run(arg.value, Next::Other, enclosing);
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
    fn resolve_lambda(&mut self, ib_id: InnerBodyId, enclosing: Enclosing) {
        let enclosing = match self.body.inner[ib_id].origin {
            InnerBodyOrigin::EventHandlerLambda => enclosing.runs_later(),
            InnerBodyOrigin::Lambda | InnerBodyOrigin::NestedFunction { .. } => enclosing,
        };
        self.with_enclosing(enclosing, |ctx| ctx.resolve_inner_body(ib_id));
    }

    /// Records a use of one of the body's root declarations, or of a function nested in
    /// recorded code, for the initializer-order check, when the code being resolved runs with
    /// an initializer or a function. A value is read where it's named; a function runs only
    /// where it's called or handed straight to a call.
    fn record_use(&mut self, local: LocalId, at: ExprId, path_use: PathUse) {
        let Some(site) = self.enclosing.record else {
            return;
        };
        let Some(kind) = self.decl_kind(local) else {
            return;
        };
        if kind == DeclKind::Function && path_use != PathUse::Run {
            return;
        }
        let may_be_a_field = path_use == PathUse::KeyOrField;
        let used = Use {
            local,
            at,
            may_be_a_field,
        };
        self.uses.record(site, used);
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
                    ResolveAnchor::Element(el_id),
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
                    MarkupChild::Stmt(s) => self.resolve_stmt(*s),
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
    /// one. `tested` is the left side.
    fn resolve_is_target(&mut self, tested: ExprId, ty_id: TypeRefId) {
        let Some(name) = bare_name(self.body, ty_id) else {
            self.resolve_type_ref(ty_id);
            return;
        };
        let target = Namespace::IsTarget { tested };
        let res = self.resolve_global(name, target, ResolveAnchor::TypeRef(ty_id));
        self.out.type_resolutions.insert(ty_id, res);
    }

    pub(super) fn resolve_type_ref(&mut self, ty_id: TypeRefId) {
        if self.in_valueless_type || !self.body.valueless_types.contains(&ty_id) {
            self.resolve_type_parts(ty_id);
            return;
        }
        self.in_valueless_type = true;
        self.resolve_type_parts(ty_id);
        self.in_valueless_type = false;
    }

    fn resolve_type_parts(&mut self, ty_id: TypeRefId) {
        laros_base::maybe_grow(|| match &self.body.types[ty_id] {
            TypeRef::Named { path, args } => {
                let mut head = None;
                if let Some(first) = path.segments.first() {
                    let res =
                        self.resolve_global(first, Namespace::Type, ResolveAnchor::TypeRef(ty_id));
                    self.check_path_members(&res, &path.segments, |segment| MemberAt {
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
            TypeRef::Nullable(inner) => {
                self.has_question = Some(*inner);
                self.resolve_type_ref(*inner);
            }
            TypeRef::Function { params, ret } => {
                for &p in params {
                    self.resolve_type_ref(p);
                }
                self.resolve_type_ref(*ret);
            }
            TypeRef::Missing => {}
        });
    }
}

/// The name `ty_id` is, when it's one name and nothing more: no dot, no type arguments, no `?`.
fn bare_name(body: &Body, ty_id: TypeRefId) -> Option<&Name> {
    match &body.types[ty_id] {
        TypeRef::Named { path, args } => match path.segments.as_slice() {
            [name] if args.is_empty() => Some(name),
            _ => None,
        },
        TypeRef::Nullable(_) | TypeRef::Function { .. } | TypeRef::Missing => None,
    }
}
