//! Bidirectional type inference, `fits` checking, narrowing, and control-flow checking for one
//! declaration body (Compiler → 11. Type checking).

mod assign;
mod call;
mod case_pat;
mod constraints;
mod db;
mod declare;
mod expr;
mod field;
mod finalize;
mod given;
mod keys;
mod markup;
mod member;
mod mock;
mod narrow;
mod packages;
mod pat;
mod provided;
mod result;
mod shown;
mod signature;
mod stale;
mod stmt;
mod text;
mod unify;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use laros_base::{ArenaMap, ItemKey, ItemKind, Name};
use laros_diagnostics::{BodyPart, BodyRef, Diagnostic};
use laros_hir::{
    Body, BodyKind, BodyKinds, BodyResolution, Container, CurrencyId, ElementId, ExprId,
    InnerBodyId, LocalId, PatId, StdId, TypeRefId,
};

use crate::cases::CasePath;
use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind, UnionMemberKind, lower_body_type_ref};
use crate::fits::{as_stream_ty, std_adt_named};
use crate::ty::{Ty, TypeDefId, print_ty_with};

use call::Together;

pub use db::InferDb;
pub use narrow::{Narrowed, Narrowing, Place, PlaceRoot};
pub use result::{
    BodyTypes, CatchBlockInfo, Conversion, InferenceResult, Instantiation, MemberRef, PlainTrySite,
};

use assign::{Code, RunningCode, StepUse};
use call::InnerFunction;
use constraints::{Around, GenericUse};
use db::TrackingInferDb;
use field::record_of_fields;
use markup::AddressOf;
use narrow::{ChangedPlace, NarrowEnv, NarrowLifetime};
use unify::Unifier;

/// One of a declaration's two bodies, as the front end read it.
#[derive(Debug, Clone, Copy)]
pub struct ReadBody<'a> {
    pub body: &'a Body,
    pub resolution: &'a BodyResolution,
    pub kinds: &'a BodyKinds,
}

/// Runs bidirectional type inference for the two bodies of one declaration and returns a position-free,
/// deterministic [`InferenceResult`] containing zero [`Ty::Var`]s. A signature without code has no body to read.
///
/// Compile-time firewall: receives a [`ReadBody`] ONLY for `item` itself.
/// Every cross-item read goes through [`TrackingInferDb`], which records `compiled_against`.
#[must_use]
pub fn infer_body(
    raw_db: &dyn InferDb,
    item: &ItemKey,
    block: ReadBody<'_>,
    signature: Option<ReadBody<'_>>,
) -> InferenceResult {
    let db = TrackingInferDb::new(raw_db);
    let body = block.body;

    let sig = db.signature(item);
    let (expected_ret, sig_params, is_component) = match &sig.kind {
        ItemSignatureKind::Function(fn_sig) => (
            Some(fn_sig.return_ty.clone()),
            fn_sig.params.as_slice(),
            false,
        ),
        ItemSignatureKind::Component(c)
        | ItemSignatureKind::Page(c)
        | ItemSignatureKind::Layout(c) => (None, c.params.as_slice(), true),
        ItemSignatureKind::Tag { params } => (None, params.as_slice(), false),
        ItemSignatureKind::Constant { ty } => (Some(ty.clone()), &[][..], false),
        ItemSignatureKind::Record { .. }
        | ItemSignatureKind::Union { .. }
        | ItemSignatureKind::Newtype
        | ItemSignatureKind::Interface
        | ItemSignatureKind::Collection
        | ItemSignatureKind::Impl { .. }
        | ItemSignatureKind::Cookie { .. }
        | ItemSignatureKind::Metric { .. }
        | ItemSignatureKind::Session { .. }
        | ItemSignatureKind::Store
        | ItemSignatureKind::Config
        | ItemSignatureKind::Tokens
        | ItemSignatureKind::Theme
        | ItemSignatureKind::Test
        | ItemSignatureKind::Setup
        | ItemSignatureKind::Missing => (None, &[][..], false),
    };

    // The body of a function that sends chunks is checked as if it returned a `Result<void, E>`
    // (Types → Streams, rule 5).
    let sends = expected_ret
        .as_ref()
        .filter(|_| item.kind == ItemKind::Function)
        .and_then(as_stream_ty);
    let failing = sends.map(|(_, error)| std_adt_named("Result", [Ty::Void, error.clone()]));

    // Resolve `self` inside `impl` methods from the enclosing `impl` declaration's signature.
    let self_ty = match &item.container {
        Some(Container::Impl(impl_name)) => db
            .file_items(&item.file)
            .and_then(|tree| {
                tree.items
                    .iter()
                    .find(|it| {
                        it.kind() == ItemKind::Impl
                            && matches!(&it.key.name, laros_base::ItemName::Impl(k) if k == impl_name)
                    })
                    .map(|it| it.key.clone())
            })
            .and_then(|impl_key| {
                if let ItemSignatureKind::Impl { target, .. } = &db.signature(&impl_key).kind {
                    if target.is_unknown() {
                        None
                    } else {
                        Some(target.clone())
                    }
                } else {
                    None
                }
            }),
        Some(Container::Interface(_)) | None => None,
    };

    let in_component = is_component || matches!(item.kind, ItemKind::Store);
    let param_types = |body: &Body| {
        let types = sig_params.iter().map(|param| param.ty.clone());
        let types = types.chain(std::iter::repeat(Ty::Unknown));
        body.params.iter().copied().zip(types).collect()
    };

    let signature = signature.map(|signature| {
        let params = param_types(signature.body);
        let part = BodyPart::Signature;
        let mut ctx = InferCtx::new(&db, item, part, signature, self_ty.clone(), params);
        ctx.check_signature();
        let (types, _, diagnostics) = ctx.into_result();
        (types, diagnostics)
    });
    let (signature, mut diagnostics) = signature.unwrap_or_default();

    let mut ctx = InferCtx::new(
        &db,
        item,
        BodyPart::Block,
        block,
        self_ty,
        param_types(body),
    );
    ctx.scope.sends = sends.map(|(chunk, _)| chunk.clone());
    if let ItemSignatureKind::Function(function) = &sig.kind {
        ctx.scope.reports = function.reports.first().cloned();
    }
    ctx.scope.expected_ret = failing.or(expected_ret);
    ctx.scope.in_component = in_component;
    ctx.scope.in_markup_or_init = in_component;
    if is_component {
        for &prop in &body.params {
            ctx.local_lifetime.insert(prop, NarrowLifetime::Reactive);
        }
    }

    // Only infer executable/value bodies (type declarations and bodyless interface methods have
    // no runtime body).
    match item.kind {
        ItemKind::Function if matches!(item.container, Some(Container::Interface(_))) => {}
        ItemKind::Function | ItemKind::Constant => {
            let ret_expected = ctx.scope.expected_ret.clone();
            let ret_expected = ret_expected.filter(|_| ctx.scope.sends.is_none());
            let block_ty = ctx.check_block(body.root, ret_expected.as_ref());
            if let Some(ret) = ret_expected
                && !ctx.check_end(body.root, &block_ty, &ret)
                && item.kind == ItemKind::Function
            {
                ctx.emit_item_missing_return(&ret);
            }
        }
        ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Test => {
            let _ = ctx.check_block(body.root, None);
        }
        ItemKind::Setup => {
            ctx.check_setup_block(body.root);
        }
        ItemKind::Config
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Session
        | ItemKind::Cookie
        | ItemKind::Metric
        | ItemKind::Tokens
        | ItemKind::Theme => {}
    }

    ctx.check_written_keys();

    let (block, catch_blocks, of_block) = ctx.into_result();
    diagnostics.extend(of_block);
    InferenceResult {
        block,
        signature,
        catch_blocks,
        compiled_against: db.into_compiled_against(),
        diagnostics,
    }
}

/// Control-flow and reactive context saved/restored atomically across closures, nested functions,
/// timers, and `mount`/`effect` blocks.
#[derive(Debug, Clone)]
pub(in crate::infer) struct ScopeState {
    pub(in crate::infer) running: RunningCode,
    pub(in crate::infer) kind: BodyKind,
    /// Whether a call in it may fail for reasons of the platform.
    pub(in crate::infer) may_fail: bool,
    pub(in crate::infer) expected_ret: Option<Ty>,
    /// The type of the chunks, where it's a function's that sends some. It may end, and `return` stand alone,
    /// without a value.
    pub(in crate::infer) sends: Option<Ty>,
    /// The type of the progress that its function reports, by its `reports` clause.
    pub(in crate::infer) reports: Option<Ty>,
    pub(in crate::infer) in_loop: usize,
    /// Whether a `raise` on its own has a failure to pass on: that of the `Failed` arm around it.
    pub(in crate::infer) in_failed_arm: bool,
    pub(in crate::infer) in_derived_init: bool,
    pub(in crate::infer) in_component: bool,
    pub(in crate::infer) in_markup_or_init: bool,
    pub(in crate::infer) in_lambda: bool,
    /// Whether nobody could do anything about a throw of a package there, so that it's a bug.
    pub(in crate::infer) throws_are_bugs: bool,
    /// What a `mount` keeps, where that's what is read.
    pub(in crate::infer) mount_value: Option<ExprId>,
    pub(in crate::infer) lambda_result_err: Option<Ty>,
    pub(in crate::infer) lambda_return_tys: Vec<Ty>,
    /// The attribute whose address the code gives, `src` in `src=@{photo ?? "/none.png"}`.
    pub(in crate::infer) address: Option<AddressOf>,
    /// What starts this code together with other code, if anything does.
    pub(in crate::infer) together: Option<Together>,
    /// What a `?` leaves, where that's the code around this lambda and not the lambda.
    pub(in crate::infer) left_by_try: Option<LeftByTry>,
}

/// The function or the lambda that a `?` leaves.
#[derive(Debug, Clone)]
pub(in crate::infer) struct LeftByTry {
    pub(in crate::infer) is_lambda: bool,
    pub(in crate::infer) returns: Option<Ty>,
}

pub(in crate::infer) struct InferCtx<'a> {
    db: &'a TrackingInferDb<'a>,
    item: &'a ItemKey,
    body_ref: BodyRef,
    body: &'a Body,
    res: &'a BodyResolution,
    body_kinds: &'a BodyKinds,
    around: Rc<Around>,
    /// The functions inside the body, each by its name.
    inner_functions: BTreeMap<LocalId, Rc<InnerFunction>>,
    local_ty: ArenaMap<LocalId, Ty>,
    /// Every `mut` of the body, with the code that declares it.
    local_mut: BTreeMap<LocalId, RunningCode>,
    /// The steps that are `null` only where an earlier `?.` of their chain is.
    nulls_of_chain: BTreeSet<ExprId>,
    /// The target of every assignment, and what it's a part of.
    target_steps: BTreeMap<ExprId, StepUse>,
    local_lifetime: BTreeMap<LocalId, NarrowLifetime>,
    local_task_uses: BTreeMap<LocalId, usize>,
    expr_ty: ArenaMap<ExprId, Ty>,
    /// What [`Self::is_read_alone`] answered for an expression.
    read_alone: RefCell<ArenaMap<ExprId, bool>>,
    /// How often an expression's type was unknown.
    unknown_exprs: usize,
    pat_ty: ArenaMap<PatId, Ty>,
    cases: BTreeMap<ExprId, (TypeDefId, usize)>,
    pat_cases: BTreeMap<PatId, CasePath>,
    members: BTreeMap<ExprId, MemberRef>,
    conversions: BTreeMap<ExprId, Conversion>,
    error_conversions: BTreeMap<ExprId, Conversion>,
    read_out_of: BTreeMap<ExprId, Vec<(TypeDefId, usize)>>,
    crossings: BTreeMap<ExprId, Ty>,
    narrowings: BTreeMap<ExprId, Narrowing>,
    generic_uses: BTreeMap<ExprId, GenericUse>,
    tag_type_args: BTreeMap<ElementId, Vec<Ty>>,
    catch_blocks: Vec<CatchBlockInfo>,
    plain_try_sites: Vec<PlainTrySite>,
    unifier: Unifier,
    narrow: NarrowEnv,
    /// What was assigned since the innermost branch began, but not what a closure in it assigns.
    assigned: BTreeSet<ChangedPlace>,
    /// The calls that may fail for reasons of the platform, and the lambdas that have one.
    failing_calls: BTreeSet<ExprId>,
    field_reads: BTreeSet<ExprId>,
    /// The calls into packages that code decides about, and the steps behind them.
    may_throw: BTreeSet<ExprId>,
    /// What a call into a package is given, which belongs to its chain.
    joined: BTreeSet<ExprId>,
    /// The lambdas that handle an event.
    handlers: BTreeSet<InnerBodyId>,
    scope: ScopeState,
    /// What an `<option>` here chooses: the type that the `field` of the `<select>` around it holds.
    choice: Option<Ty>,
    /// The expression on a line of its own that was read last. Nothing takes its value.
    unused: Option<ExprId>,
    self_ty: Option<Ty>,
    diagnostics: Vec<Diagnostic>,
}

pub(in crate::infer) type UnionMemberMatch = (usize, Ty, Vec<(Name, Ty)>);

impl<'a> InferCtx<'a> {
    /// The start of the walk through `read`, the body `part` of `item`, whose parameters have the types `params`.
    fn new(
        db: &'a TrackingInferDb<'a>,
        item: &'a ItemKey,
        part: BodyPart,
        read: ReadBody<'a>,
        self_ty: Option<Ty>,
        params: Vec<(LocalId, Ty)>,
    ) -> Self {
        let constraints = if let ItemSignatureKind::Function(sig) = &db.signature(item).kind {
            sig.constraints.clone()
        } else {
            Vec::new()
        };
        let mut ctx = Self {
            db,
            item,
            body_ref: BodyRef {
                item: item.clone(),
                part,
            },
            body: read.body,
            res: read.resolution,
            body_kinds: read.kinds,
            around: Rc::new(Around {
                type_params: read.body.type_params.clone(),
                constraints,
                functions: Vec::new(),
            }),
            inner_functions: BTreeMap::new(),
            local_ty: ArenaMap::new(),
            local_mut: BTreeMap::new(),
            nulls_of_chain: BTreeSet::new(),
            target_steps: BTreeMap::new(),
            local_lifetime: BTreeMap::new(),
            local_task_uses: BTreeMap::new(),
            expr_ty: ArenaMap::new(),
            read_alone: RefCell::new(ArenaMap::new()),
            unknown_exprs: 0,
            pat_ty: ArenaMap::new(),
            cases: BTreeMap::new(),
            pat_cases: BTreeMap::new(),
            members: BTreeMap::new(),
            conversions: BTreeMap::new(),
            error_conversions: BTreeMap::new(),
            read_out_of: BTreeMap::new(),
            crossings: BTreeMap::new(),
            narrowings: BTreeMap::new(),
            generic_uses: BTreeMap::new(),
            tag_type_args: BTreeMap::new(),
            catch_blocks: Vec::new(),
            plain_try_sites: Vec::new(),
            unifier: Unifier::new(),
            narrow: NarrowEnv::default(),
            assigned: BTreeSet::new(),
            failing_calls: BTreeSet::new(),
            field_reads: BTreeSet::new(),
            may_throw: BTreeSet::new(),
            joined: BTreeSet::new(),
            handlers: read.body.event_handler_bodies(),
            scope: ScopeState {
                running: RunningCode {
                    code: Code::Item,
                    depth: 0,
                },
                kind: read.kinds.root,
                may_fail: false,
                expected_ret: None,
                sends: None,
                reports: None,
                in_loop: 0,
                in_failed_arm: false,
                in_derived_init: false,
                in_component: false,
                in_markup_or_init: false,
                in_lambda: false,
                throws_are_bugs: false,
                mount_value: None,
                lambda_result_err: None,
                lambda_return_tys: Vec::new(),
                address: None,
                together: None,
                left_by_try: None,
            },
            choice: None,
            unused: None,
            self_ty,
            diagnostics: Vec::new(),
        };
        for (local, ty) in params {
            ctx.local_ty.insert(local, ty);
            ctx.local_lifetime.insert(local, NarrowLifetime::Immutable);
        }
        ctx
    }
}

impl InferCtx<'_> {
    /// Atomically swaps in a closure/nested scope (`ScopeState` + `NarrowEnv::for_closure`), runs
    /// `f`, and returns `(output, inner_scope)` after restoring both outer states cleanly.
    fn with_closure_scope<R>(
        &mut self,
        code: Code,
        expected_ret: Option<Ty>,
        in_markup_or_init: bool,
        f: impl FnOnce(&mut Self) -> R,
    ) -> (R, ScopeState) {
        let next_narrow = self.narrow.for_closure(|place| self.lifetime_of(place));
        let in_lambda = matches!(code, Code::Lambda);
        let throws_are_bugs = matches!(code, Code::Effect | Code::Block);
        let next_scope = ScopeState {
            running: RunningCode {
                code,
                depth: self.scope.running.depth + 1,
            },
            kind: self.scope.kind,
            may_fail: false,
            expected_ret,
            sends: None,
            reports: None,
            in_loop: 0,
            in_failed_arm: false,
            in_derived_init: false,
            in_component: self.scope.in_component,
            in_markup_or_init,
            in_lambda,
            throws_are_bugs: self.scope.throws_are_bugs
                || (throws_are_bugs && self.scope.kind == BodyKind::Lifetime),
            mount_value: None,
            lambda_result_err: None,
            lambda_return_tys: Vec::new(),
            address: None,
            together: None,
            left_by_try: None,
        };
        let saved_narrow = std::mem::replace(&mut self.narrow, next_narrow);
        let saved_scope = std::mem::replace(&mut self.scope, next_scope);
        let saved_assigned = std::mem::take(&mut self.assigned);
        let out = f(self);
        self.assigned = saved_assigned;
        let inner_scope = std::mem::replace(&mut self.scope, saved_scope);
        self.narrow = saved_narrow;
        (out, inner_scope)
    }

    /// What a `?` here leaves: the function or the lambda it stands in, except in the lambda that `Async.all` or
    /// `Async.settled` takes over a list (Errors → The ? operator, rule 6).
    pub(in crate::infer) fn left_by_try(&self) -> LeftByTry {
        self.scope.left_by_try.clone().unwrap_or_else(|| LeftByTry {
            is_lambda: self.scope.in_lambda,
            returns: self.scope.expected_ret.clone(),
        })
    }

    /// Says that what's read from here on, up to the end of the closure, is in the body `inner`.
    fn enter(&mut self, inner: InnerBodyId) {
        self.scope.kind = self.body_kinds.inner[&inner];
        self.scope.throws_are_bugs = self.scope.kind == BodyKind::Lifetime
            && (self.scope.throws_are_bugs || self.is_run_for_what_it_does(inner));
    }

    /// Ends what's narrowed on the places that a branch `assigned`, unless nothing after it runs.
    pub(in crate::infer) fn leave_branch(
        &mut self,
        assigned: BTreeSet<ChangedPlace>,
        diverges: bool,
    ) {
        if diverges {
            return;
        }
        for changed in &assigned {
            self.narrow.forget(changed);
        }
        self.assigned.extend(assigned);
    }

    pub(in crate::infer) fn lower_type_ref(&mut self, ty_id: TypeRefId) -> Ty {
        lower_body_type_ref(
            self.db,
            self.body_ref.clone(),
            self.body,
            self.res,
            &self.around.type_params,
            ty_id,
            &mut self.diagnostics,
        )
    }

    pub(in crate::infer) fn print_ty(&self, ty: &Ty) -> Box<str> {
        let finalized = self.unifier.finalize_ty(ty);
        print_ty_with(&finalized, |id| {
            self.around.type_params.get(id.0 as usize).map_or_else(
                || format!("T{}", id.0 + 1).into_boxed_str(),
                |n| n.as_str().into(),
            )
        })
    }

    pub(in crate::infer) fn record_expr_ty(&mut self, expr_id: ExprId, ty: Ty) -> Ty {
        self.unknown_exprs += usize::from(ty.contains_unknown());
        self.expr_ty.insert(expr_id, ty.clone());
        ty
    }

    /// Grows with each error, and with each expression whose type an error left unknown: the error may
    /// be one of the names, which isn't in here.
    pub(in crate::infer) fn mistakes_so_far(&self) -> usize {
        self.diagnostics.len() + self.unknown_exprs
    }

    /// Whether an error took a word out of the declaration of `ty` or out of an `impl` of it, so that a name it
    /// doesn't have may be the lost one.
    pub(in crate::infer) fn has_lost_part(&self, ty: &Ty) -> bool {
        if let Ty::Nullable(inner) = ty {
            return self.has_lost_part(inner);
        }
        let Ty::Adt(adt) = ty else {
            return false;
        };
        if let Some(record) = record_of_fields(&adt.def, &adt.args) {
            return self.has_lost_part(record);
        }
        let TypeDefId::Item(key) = &adt.def else {
            return false;
        };
        self.db
            .type_decl(key)
            .is_some_and(|decl| decl.has_lost_part)
            || self
                .db
                .impls_of(&adt.def)
                .blocks
                .iter()
                .any(|block| block.has_lost_part)
    }

    /// The union that the name `base` means, one of the project or of the library: `Shape` in `Shape.Circle`,
    /// `Result` in `Result.Ok(1)`.
    fn union_named(&self, base: ExprId) -> Option<TypeDefId> {
        let def = TypeDefId::named_by(self.res.expr_resolutions.get(base)?)?;
        // No file declares the cases of `Currency`, only its facts.
        let is_union = def.is_std(StdId::CURRENCY) || def.key()?.kind == ItemKind::Union;
        is_union.then_some(def)
    }

    fn lookup_union_member(
        &self,
        union_def: &TypeDefId,
        args: &[Ty],
        name: &str,
    ) -> Option<UnionMemberMatch> {
        if union_def.is_std(StdId::CURRENCY) {
            let currency = CurrencyId::of(name)?;
            let ty = Ty::adt(TypeDefId::Currency(currency), []);
            return Some((currency.index(), ty, Vec::new()));
        }
        let decl = self.db.type_decl(union_def.key()?)?;
        let TypeDeclKind::Union { members, .. } = &decl.kind else {
            return None;
        };
        for (idx, member) in members.iter().enumerate() {
            match &member.kind {
                UnionMemberKind::NewCase {
                    name: cname,
                    fields,
                } if cname.as_str() == name => {
                    let f_tys = fields
                        .iter()
                        .map(|f| (f.name.clone(), f.ty.subst_params(args)))
                        .collect();
                    return Some((idx, Ty::adt(union_def.clone(), args.to_vec()), f_tys));
                }
                UnionMemberKind::TypeCase { ty } => {
                    if let Ty::Adt(adt) = ty
                        && adt.def.name() == name
                    {
                        let instantiated = ty.subst_params(args);
                        return Some((idx, instantiated, Vec::new()));
                    }
                }
                UnionMemberKind::NewCase { .. } => {}
            }
        }
        None
    }

    pub(in crate::infer) fn last_stmt_expr(&self, block_id: laros_hir::BlockId) -> Option<ExprId> {
        match self.body.blocks[block_id]
            .stmts
            .last()
            .map(|&id| &self.body.stmts[id])
        {
            Some(laros_hir::Stmt::Expr(e)) => Some(*e),
            Some(
                laros_hir::Stmt::Value { .. }
                | laros_hir::Stmt::Ref { .. }
                | laros_hir::Stmt::Mount { .. }
                | laros_hir::Stmt::Effect { .. }
                | laros_hir::Stmt::Function(_)
                | laros_hir::Stmt::Assign { .. }
                | laros_hir::Stmt::If { .. }
                | laros_hir::Stmt::For { .. }
                | laros_hir::Stmt::While { .. }
                | laros_hir::Stmt::Return(_)
                | laros_hir::Stmt::Break
                | laros_hir::Stmt::Continue
                | laros_hir::Stmt::AfterResponse(_)
                | laros_hir::Stmt::Markup(_)
                | laros_hir::Stmt::Head(_)
                | laros_hir::Stmt::Style(_)
                | laros_hir::Stmt::Assert(_)
                | laros_hir::Stmt::Mock { .. }
                | laros_hir::Stmt::Provide(_)
                | laros_hir::Stmt::Setting { .. }
                | laros_hir::Stmt::EnvDefault { .. }
                | laros_hir::Stmt::Catch { .. }
                | laros_hir::Stmt::Refused(_)
                | laros_hir::Stmt::Missing,
            )
            | None => None,
        }
    }
}
