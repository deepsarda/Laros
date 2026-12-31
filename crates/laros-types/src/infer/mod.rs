//! Bidirectional type inference, `fits` checking, narrowing, and control-flow checking for one
//! declaration body (Compiler → 11. Type checking).

mod assign;
mod body;
mod call;
mod case_pat;
mod case_value;
mod cases_left;
mod constraints;
mod db;
mod declare;
mod expr;
mod field;
mod field_name;
mod finalize;
mod fit;
mod given;
mod inserted;
mod kept;
mod keys;
mod marked;
mod markup;
mod member;
mod mock;
mod named_functions;
mod narrow;
mod near_names;
mod owned;
mod packages;
mod pat;
mod provided;
mod real_type;
mod result;
mod scope;
mod shown;
mod signature;
mod stale;
mod stmt;
mod text;
mod unify;
mod unused;
mod written;

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use laros_base::{ArenaMap, ItemKey, ItemKind, Name};
use laros_diagnostics::{BodyPart, BodyRef, Diagnostic, Message};
use laros_hir::{
    Body, BodyKinds, BodyResolution, Expr, ExprId, InnerBodyId, LocalId, Resolution, StdId,
    TypeRefId,
};

use crate::cases::has_unknown_member;
use crate::decl::{DeclDb, ItemSignatureKind, Provided, lower_body_type_ref};
use crate::fits::as_function;
use crate::packages::type_named;
use crate::ty::{Ty, TypeDefId, print_known};

pub use body::{ReadBody, infer_body};
pub use cases_left::{CasesLeft, Narrowed};
pub(crate) use cases_left::{NULL, VALUE};
pub use db::InferDb;
pub use markup::{component_of, takes_an_address, takes_one_address};
pub use narrow::{Narrowing, Place, PlaceRoot};
pub use result::{
    BodyTypes, CatchBlockInfo, Conversion, FieldStands, InferenceResult, Instantiation, MemberRef,
    PlainTrySite,
};

use assign::{Code, RunningCode, StepUse};
use call::InnerFunction;
pub use call::places_of;
use constraints::{Around, GenericUse};
use db::TrackingInferDb;
use expr::TypeFrom;
use field::record_of_fields;
use named_functions::NamedFunctions;
use narrow::{ChangedPlace, NarrowEnv, NarrowLifetime};
use scope::ScopeState;
use unify::Unifier;

/// How many names may stand in front of a package's union, as three do in `Stripe.Checkout.Session.Status`. Every name
/// of a chain is asked for the union in front of it, so without an end a long chain would take a long time.
const MOST_NAMES_IN_FRONT: usize = 16;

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
    /// Every `mut` of the body, with the code that declares it.
    local_mut: BTreeMap<LocalId, RunningCode>,
    /// The steps that are `null` only where an earlier `?.` of their chain is.
    nulls_of_chain: BTreeSet<ExprId>,
    /// The names and field paths that may be `null`, where a test says that they aren't.
    tested_for_null: BTreeSet<ExprId>,
    /// Those that may be `null` again although a test says that they aren't, with the error that says why.
    null_is_back: BTreeMap<ExprId, Message>,
    /// What each tested place was in front of the tests of it.
    tested_as: BTreeMap<Place, Ty>,
    /// The target of every assignment, and what it's a part of.
    target_steps: BTreeMap<ExprId, StepUse>,
    local_lifetime: BTreeMap<LocalId, NarrowLifetime>,
    named_functions: NamedFunctions,
    /// What's found out so far. Until [`Self::into_result`], a type in it may hold a [`Ty::Var`], and
    /// `instantiations` is empty: those wait in `generic_uses`.
    types: BodyTypes,
    /// What [`Self::name_behind`] answers for each expression, once it's asked.
    names_behind: OnceCell<BTreeMap<ExprId, &'a Name>>,
    /// What says the type of an expression, where that was asked already.
    type_from: RefCell<ArenaMap<ExprId, TypeFrom>>,
    /// How often an expression's type was unknown.
    unknown_exprs: usize,
    generic_uses: BTreeMap<ExprId, GenericUse>,
    catch_blocks: Vec<CatchBlockInfo>,
    unifier: Unifier,
    narrow: NarrowEnv,
    /// What's the caller's own and never changes: constants, parameters and fields of those.
    callers_own: BTreeSet<Place>,
    /// What was assigned since the innermost branch began, but not what a closure in it assigns.
    assigned: BTreeSet<ChangedPlace>,
    /// The calls into packages that code decides about, and the steps behind them.
    may_throw: BTreeSet<ExprId>,
    /// What a call into a package is given, which belongs to its chain.
    joined: BTreeSet<ExprId>,
    /// What a function gives back to a package that calls it.
    given_back: BTreeSet<ExprId>,
    /// The values that a lambda gives where its place says no type for them.
    unasked: BTreeMap<ExprId, Vec<ExprId>>,
    /// The values of the fields in the objects that are built for a package.
    in_objects: BTreeSet<ExprId>,
    /// What a call to another service is given: the `body` of `http.post`.
    sent: BTreeSet<ExprId>,
    /// All that's written in the arguments of calls like those two, and of one that nothing is known of.
    passed_on: BTreeSet<ExprId>,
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
            local_mut: BTreeMap::new(),
            nulls_of_chain: BTreeSet::new(),
            tested_for_null: BTreeSet::new(),
            null_is_back: BTreeMap::new(),
            tested_as: BTreeMap::new(),
            target_steps: BTreeMap::new(),
            local_lifetime: BTreeMap::new(),
            named_functions: NamedFunctions::default(),
            types: BodyTypes::default(),
            names_behind: OnceCell::new(),
            type_from: RefCell::new(ArenaMap::new()),
            unknown_exprs: 0,
            generic_uses: BTreeMap::new(),
            catch_blocks: Vec::new(),
            unifier: Unifier::new(),
            narrow: NarrowEnv::default(),
            callers_own: BTreeSet::new(),
            assigned: BTreeSet::new(),
            may_throw: BTreeSet::new(),
            joined: BTreeSet::new(),
            given_back: BTreeSet::new(),
            unasked: BTreeMap::new(),
            in_objects: BTreeSet::new(),
            sent: BTreeSet::new(),
            passed_on: BTreeSet::new(),
            handlers: read.body.event_handler_bodies(),
            scope: ScopeState::new(
                RunningCode {
                    code: Code::Item,
                    depth: 0,
                },
                read.kinds.root,
            ),
            choice: None,
            unused: None,
            self_ty,
            diagnostics: Vec::new(),
        };
        for (local, ty) in params {
            ctx.types.local_ty.insert(local, ty);
            ctx.local_lifetime.insert(local, NarrowLifetime::Immutable);
        }
        ctx
    }
}

impl InferCtx<'_> {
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
        let function = as_function(self.db, ty);
        let finalized = self.unifier.finalize_ty(function.as_ref().unwrap_or(ty));
        print_known(&finalized, |id| {
            self.around.type_params.get(id.0 as usize).map_or_else(
                || format!("T{}", id.0 + 1).into_boxed_str(),
                |n| n.as_str().into(),
            )
        })
    }

    pub(in crate::infer) fn record_expr_ty(&mut self, expr_id: ExprId, ty: Ty) -> Ty {
        self.unknown_exprs += usize::from(ty.contains_unknown());
        self.types.expr_ty.insert(expr_id, ty.clone());
        ty
    }

    /// Grows with each error, and with each expression whose type an error left unknown: the error may
    /// be one of the names, which isn't in here.
    pub(in crate::infer) fn mistakes_so_far(&self) -> usize {
        self.diagnostics.len() + self.unknown_exprs
    }

    /// Whether an error took a word out of the declaration of `ty`, so that a case of it may hold more than is written.
    fn broke_off(&self, ty: &Ty) -> bool {
        let Ty::Adt(adt) = ty else { return false };
        let decl = adt.def.key().and_then(|key| self.db.type_decl(key));
        decl.is_some_and(|decl| decl.has_lost_part)
    }

    /// Whether an error took a word out of the declaration of `ty` or out of an `impl` of it, or left a member of the
    /// union that it is without a type, so that a name it doesn't have may be the lost one.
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
        if !matches!(adt.def, TypeDefId::Item(_)) {
            return false;
        }
        self.broke_off(ty)
            || has_unknown_member(self.db, ty)
            || self
                .db
                .impls_of(&adt.def)
                .blocks
                .iter()
                .any(|block| block.has_lost_part)
    }

    /// The union that `base` names: `Shape` in `Shape.Circle`, `Result` in `Result.Ok(1)`, or a package's with names in
    /// front, like `Stripe.Charge.Status`.
    fn union_named(&self, base: ExprId) -> Option<TypeDefId> {
        let (mut first, mut behind) = (base, Vec::new());
        while behind.len() < MOST_NAMES_IN_FRONT
            && let Expr::Field { base, name, .. } = &self.body.exprs[first]
        {
            behind.push(name);
            first = *base;
        }
        let means = self.res.expr_resolutions.get(first);
        let is_one =
            |means: &&Resolution| behind.is_empty() || matches!(means, Resolution::External(_));
        let def = type_named(self.db, means.filter(is_one)?, behind.iter().rev().copied())?;
        // No file declares the cases of `Currency`, only its facts.
        let is_union = def.is_std(StdId::CURRENCY) || def.key()?.kind == ItemKind::Union;
        is_union.then_some(def)
    }

    /// The union whose cases are all that `base` names. The name of one that's provided is a value too: `Viewer.name`.
    fn union_without_value(&self, base: ExprId) -> Option<TypeDefId> {
        let union = self.union_named(base)?;
        Provided::of(self.db, &union).is_none().then_some(union)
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
