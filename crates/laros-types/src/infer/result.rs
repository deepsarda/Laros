//! Position-free, deterministic `InferenceResult` produced by `infer(item)`.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ArenaMap, ItemKey, Name};
use laros_diagnostics::{BodyPart, Diagnostic};
use laros_hir::{BlockId, ElementId, ExprId, LocalId, PatId, StmtId};

use crate::cases::CasePath;
use crate::ty::{Ty, TypeDefId};

use super::narrow::Narrowing;

/// Concrete member selected for a field access or method call.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemberRef {
    /// A field of a `record` or `collection`, or a value of a `store`.
    Field { owner: TypeDefId, index: usize },
    /// A field of a narrowed union new case (`shape.radius` after `shape is Circle`).
    CaseField {
        union_def: TypeDefId,
        case_index: usize,
        field_index: usize,
    },
    /// A method from an inherent or interface `impl` block. On a type parameter, whose `impl` only the
    /// call decides, `owner` is the interface that a `where` names.
    ImplMethod {
        owner: TypeDefId,
        method_key: ItemKey,
        name: Name,
    },
    /// A function of a `store`, by its name: `pickUp` of `Selection.pickUp(drag)`.
    StoreFunction { owner: TypeDefId, name: Name },
    /// A function of the standard library.
    StdMember {
        /// The form that the call means. A table finds the function's inline code by it.
        key: ItemKey,
        /// Whether it changes the `mut` it's called on: `append`, which `appended` declares.
        updates: bool,
    },
    /// `.with(field: value, ...)` on a record.
    RecordWith { owner: TypeDefId },
    /// `.value` on a newtype.
    NewtypeValue { owner: TypeDefId },
    /// A qualified union case (`Shape.Circle` or `Plan.Pro`).
    UnionCase {
        union_def: TypeDefId,
        member_index: usize,
    },
    /// A static member of a project module (`db.file.fn`, `content.col`, `env.KEY`).
    ProjectMember,
    /// Unknown member (after emitting an error or when receiver is `Unknown`).
    Unknown,
}

/// A value that enters a union (rule 9 of `fits`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Conversion {
    /// Outermost-first union wrapping path `(union_def, member_index)`.
    pub path: Vec<(TypeDefId, usize)>,
    /// Whether the conversion sits behind a null test (`User?` into `Account?`).
    pub behind_null: bool,
}

/// Placeholder for package/binding crossings populated fully once package metadata lands.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Crossing {
    pub expr: ExprId,
    pub target: Ty,
}

/// The type arguments of one call of a generic function.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Instantiation {
    pub callee_or_type: Option<TypeDefId>,
    pub type_args: Vec<Ty>,
}

/// Deferred trait/interface obligation recorded during generic inference.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Obligation {
    pub expr: ExprId,
    pub ty: Ty,
    pub interface: TypeDefId,
}

/// A `call()?` site on a plain-value (non-`Result`) call, recorded for the Phase 3 fact engine
/// to verify whether the call can fail for platform reasons.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlainTrySite {
    pub try_expr: ExprId,
    pub operand_expr: ExprId,
    pub value_ty: Ty,
}

/// A `<Boundary>` `@catch` block skipped during `infer` so Phase 3's `catch_report` /
/// `catch_infer` queries can type it once cross-component error unions are known.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CatchBlockInfo {
    pub boundary_element: ElementId,
    pub catch_stmt: StmtId,
    pub error_local: Option<LocalId>,
    pub retry_local: Option<LocalId>,
    pub block: BlockId,
}

/// What type checking found out about one declaration, with no position in it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct InferenceResult {
    pub block: BodyTypes,
    /// Of its signature body: its attributes' arguments and its defaults.
    pub signature: BodyTypes,
    /// `<Boundary>` `@catch` blocks deferred to Phase 3.
    pub catch_blocks: Vec<CatchBlockInfo>,
    /// Every other [`ItemKey`] queried while inferring this body (recorded automatically by
    /// `TrackingInferDb`).
    pub compiled_against: BTreeSet<ItemKey>,
    /// All type-inference diagnostics for this body.
    pub diagnostics: Vec<Diagnostic>,
}

impl InferenceResult {
    /// The types of one of the two bodies: that of a [`BodyRef`](laros_diagnostics::BodyRef) is its `part`.
    #[must_use]
    pub const fn of(&self, part: BodyPart) -> &BodyTypes {
        match part {
            BodyPart::Block => &self.block,
            BodyPart::Signature => &self.signature,
        }
    }
}

/// The types of the code in one of a declaration's two bodies. An [`ExprId`] alone doesn't say which body it's in,
/// since each counts its own from zero, so what's found by one always stands in here.
///
/// Invariant: contains ZERO [`Ty::Var`] anywhere in `expr_ty`, `pat_ty`, `local_ty`,
/// `instantiations`, `obligations`, or `plain_try_sites`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BodyTypes {
    pub expr_ty: ArenaMap<ExprId, Ty>,
    /// The type of each pattern: its own for `User u` and `42`, and otherwise the matched one.
    /// `Unknown` for one that can't be right.
    pub pat_ty: ArenaMap<PatId, Ty>,
    pub local_ty: ArenaMap<LocalId, Ty>,
    /// Resolved union case `(union_def, member_index)` for bare/qualified case expressions.
    pub cases: BTreeMap<ExprId, (TypeDefId, usize)>,
    /// The way from the matched value to the case that a pattern means: one step for `Circle(r)`,
    /// two for `User u` on an `Actor`. A pattern that takes the value itself, like `User u` on a
    /// `User?`, has none.
    pub pat_cases: BTreeMap<PatId, CasePath>,
    /// Concrete resolved member for every field/method expression.
    pub members: BTreeMap<ExprId, MemberRef>,
    /// Each value that enters a union where it stands. The error that a `?` passes on and a tested name have
    /// maps of their own below, since in `Account a = load()?` the value enters one union and the error another.
    pub conversions: BTreeMap<ExprId, Conversion>,
    /// Each `?` whose error enters the union that the function's errors are.
    pub error_conversions: BTreeMap<ExprId, Conversion>,
    /// Each name and field path that a test made a member of its union, with the cases it's read out of,
    /// outermost first: the `who` of `who.name` behind `who is Admin`. Its type is the member's.
    pub read_out_of: BTreeMap<ExprId, Vec<(TypeDefId, usize)>>,
    /// Package/binding boundary crossings (used by lowering in later phases).
    pub crossings: BTreeMap<ExprId, Crossing>,
    /// Flow-sensitive narrowing facts computed for condition/test expressions.
    pub narrowings: BTreeMap<ExprId, Narrowing>,
    /// The type arguments of each call of a generic function. A case of a generic union needs none: they're in
    /// the type of its expression.
    pub instantiations: BTreeMap<ExprId, Instantiation>,
    /// Constraint obligations verified at call sites.
    pub obligations: Vec<Obligation>,
    /// Plain-value `call()?` sites handed to Phase 3's fact engine.
    pub plain_try_sites: Vec<PlainTrySite>,
}
