//! Position-free, deterministic `InferenceResult` produced by `infer(item)`.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ArenaMap, ItemKey, Name};
use laros_diagnostics::{Anchor, BodyPart, Diagnostic, Message};
use laros_hir::{BlockId, ElementId, ExprId, LocalId, PatId, StmtId};

use crate::cases::CasePath;
use crate::fits::ImplOf;
use crate::ty::{Ty, TypeDefId};

use super::cases_left::{CasesLeft, Narrowed};
use super::narrow::{Narrowing, Place};

/// Concrete member selected for a field access or method call.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemberRef {
    /// A field of a `record` or `collection`, or a value of a `store`.
    Field { owner: TypeDefId, index: usize },
    /// A field that an object of a package may have, though its types don't name it.
    UnnamedField,
    /// A field of a narrowed union new case (`shape.radius` after `shape is Circle`).
    CaseField {
        union_def: TypeDefId,
        case_index: usize,
        field_index: usize,
    },
    /// A field that every case of a union has, or every one that tests have left, where more than one may be there:
    /// `who.name`, or `event.id` of a package's event.
    FieldOfEveryCase {
        union_def: TypeDefId,
        name: Name,
        stands: FieldStands,
    },
    /// The `Field` that a form or a draft has for a field of its record: `form.title`.
    FormField { owner: TypeDefId, index: usize },
    /// A method from an inherent or interface `impl` block.
    ImplMethod {
        owner: TypeDefId,
        method_key: ItemKey,
        name: Name,
    },
    /// A function of a `store`, by its name: `pickUp` of `Selection.pickUp(drag)`.
    StoreFunction { owner: TypeDefId, name: Name },
    /// A method that the `where` around it promises for a type parameter: `a.compare(b)` where `T is Comparable`.
    /// Whose `impl` it's from, only a call of that function decides.
    ConstraintMethod {
        /// The position of the constraint among those of the functions around the call, the outermost's first.
        constraint: usize,
        /// The interface's own method.
        method_key: ItemKey,
        name: Name,
    },
    /// A function or a constant of the standard library, or a function of the package whose saved file its key names.
    StdMember {
        /// The constant, or the form that the call means. A table finds the function's inline code by it.
        /// `Async.all`, `Async.settled` and `Link.here` have a key too, though no file of the library declares them.
        key: ItemKey,
        /// Whether it changes the `mut` it's called on: `append`, which `appended` declares.
        updates: bool,
    },
    /// `.with(field: value, ...)` on a record.
    RecordWith { owner: TypeDefId },
    /// The same on a union, for the fields that every case has, or every one that tests have left. It copies the case
    /// that's there.
    WithOfEveryCase {
        union_def: TypeDefId,
        stands: FieldStands,
    },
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

/// Where a field that each case that's left has stands in the union's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldStands {
    /// In a union of new cases: `q.text` is in the case itself.
    InCase,
    /// Where each case is a type: `who.name` is in the `value` of the case.
    InValue,
    /// The case has to be looked at first. The union has both kinds, or a case that's a union itself.
    ByTag,
}

/// A value that enters a union (rule 9 of `fits`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Conversion {
    /// Outermost-first union wrapping path `(union_def, member_index)`.
    pub path: Vec<(TypeDefId, usize)>,
    /// Whether the conversion sits behind a null test (`User?` into `Account?`).
    pub behind_null: bool,
}

impl Conversion {
    /// The way of an `actual` into the union `expected`, which it fits by this `path`.
    pub(super) const fn new(path: Vec<(TypeDefId, usize)>, actual: &Ty, expected: &Ty) -> Self {
        let behind_null = matches!((actual, expected), (Ty::Nullable(_), Ty::Nullable(_)));
        Self { path, behind_null }
    }
}

/// What one use of a generic function makes of it. Which function that is, `members` and the resolved names say.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Instantiation {
    pub type_args: Vec<Ty>,
    /// The `impl` for each constraint in the function's `where`, in their order. `None` where there's an error.
    pub impls: Vec<Option<ImplOf>>,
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
    /// Every [`ItemKey`] queried while inferring this body, that of the declaration itself too, but none of the
    /// library's (recorded automatically by `TrackingInferDb`).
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
/// Invariant: no type in the result holds a [`Ty::Var`]. While the body is read, one may.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BodyTypes {
    /// The type of each value. The name of a function that's called, like `label` in `label(who)`, is none and has no
    /// type here: a caller that still fits a changed signature comes out equal. In `names.map(label)` it's a value.
    pub expr_ty: ArenaMap<ExprId, Ty>,
    /// The type of each pattern: its own for `User u` and `42`, and otherwise the matched one.
    /// `Unknown` for one that can't be right.
    pub pat_ty: ArenaMap<PatId, Ty>,
    pub local_ty: ArenaMap<LocalId, Ty>,
    /// Resolved union case `(union_def, member_index)` for bare/qualified case expressions.
    pub cases: BTreeMap<ExprId, (TypeDefId, usize)>,
    /// The way from the matched value to the case that a pattern means: one step for `Circle(r)`,
    /// two for `User u` on an `Actor`. A pattern that takes the value itself, like `User u` on a
    /// `User?`, has none, and the name of a record without fields has one of no steps.
    pub pat_cases: BTreeMap<PatId, CasePath>,
    /// Concrete resolved member for every field/method expression. A call has none itself: its callee does, like the
    /// `names.join` of `names.join(", ")`.
    pub members: BTreeMap<ExprId, MemberRef>,
    /// Each value that enters a union where it stands. The error that a `?` passes on and a tested name have
    /// maps of their own below, since in `Account a = load()?` the value enters one union and the error another.
    pub conversions: BTreeMap<ExprId, Conversion>,
    /// Each expression that holds values which enter a union one by one: the list of a `for` whose variable has the
    /// union's type, and a call in `Async.settled` or a read in `Async.all` beside one that gives the union.
    pub inner_conversions: BTreeMap<ExprId, Conversion>,
    /// Each `?` whose error enters the union that the function's errors are.
    pub error_conversions: BTreeMap<ExprId, Conversion>,
    /// Each name and field path that a test made a member of its union, with the cases it's read out of,
    /// outermost first: the `who` of `who.name` behind `who is Admin`. Its type is the member's.
    pub read_out_of: BTreeMap<ExprId, Vec<(TypeDefId, usize)>>,
    /// Each value that goes into JavaScript in its JSON form, or comes out of it and is decoded, and that has another
    /// type there, with the type of its place. Where the type stays the same, `expr_ty` says how the value crosses, and
    /// nothing is in here: the `number` that a binding file's `countOf()` gives, or a `string` out of a database.
    pub crossings: BTreeMap<ExprId, Ty>,
    /// Flow-sensitive narrowing facts computed for condition/test expressions.
    pub narrowings: BTreeMap<ExprId, Narrowing>,
    /// The same for an arm of a `match`, by its pattern: what holds in it, on top of what the arms above have ruled out.
    /// One that says nothing isn't in here.
    pub arm_narrowings: BTreeMap<PatId, Vec<(Place, Narrowed)>>,
    /// Each block that no code gets to the end of. Behind an `if` or a `match` holds what holds at the end of every
    /// branch that isn't one of them. A branch without braces says it by its type, which is `never`.
    pub blocks_that_leave: BTreeSet<BlockId>,
    /// Of each matched value from which a test in front has ruled out cases, those that are left. They're cases of the
    /// type that it has in `expr_ty`.
    pub cases_left: BTreeMap<ExprId, CasesLeft>,
    /// Each call of a generic function, and each one used as a value, like `label` in `names.map(label)`. A case of
    /// a generic union needs none: its type arguments are in the type of its expression.
    pub instantiations: BTreeMap<ExprId, Instantiation>,
    /// The type arguments of each tag of a generic component.
    pub tag_type_args: BTreeMap<ElementId, Vec<Ty>>,
    /// Each attribute of a component whose text in quotes is a value of another type than `string`, by its place in the
    /// tag, counted from `0`: the `Link` of `<Card to="/blog" />`, the `Duration` of `every="30s"`.
    pub quoted_props: BTreeMap<(ElementId, u32), Ty>,
    /// Plain-value `call()?` sites handed to Phase 3's fact engine.
    pub plain_try_sites: Vec<PlainTrySite>,
    /// Each value whose failure an `Async.settled` holds, so that no `?` goes behind it: the `charge(a)` of
    /// `Async.settled(charge(a), charge(b))`.
    pub held_failures: BTreeSet<ExprId>,
    /// Each call that the platform may fail, as far as the type of its function says: nobody has looked inside of that.
    /// A lambda that passes such a failure on is in here too. The call that takes it isn't, where the `?` in it leaves
    /// the function around: `Async.all(ids, (string id) => db.prices.of(id)?)`.
    pub may_fail: BTreeSet<ExprId>,
    /// The error of each call on a line of its own that gives a value which nothing takes. It counts if the call does
    /// nothing else, which only the graph knows.
    pub idle_calls: BTreeMap<ExprId, Message>,
    /// Each expression that is a `Field` of a form or a draft and is read as its value, whose type `expr_ty` has.
    pub field_reads: BTreeSet<ExprId>,
    /// Each name that only the expected type knows, like the `System` of `System { content: q }`. Name lookup's
    /// error, that nothing is called that, doesn't hold for one.
    pub settled: Vec<Anchor>,
}

impl BodyTypes {
    /// Does `change` to every type in here. It names each field, so that a new one has to say whether it has any.
    pub(super) fn each_ty(&mut self, mut change: impl FnMut(&mut Ty)) {
        let Self {
            expr_ty,
            pat_ty,
            local_ty,
            cases: _,
            pat_cases: _,
            members: _,
            conversions: _,
            inner_conversions: _,
            error_conversions: _,
            read_out_of: _,
            crossings,
            narrowings,
            arm_narrowings,
            blocks_that_leave: _,
            cases_left: _,
            instantiations,
            tag_type_args,
            quoted_props,
            plain_try_sites,
            held_failures: _,
            may_fail: _,
            idle_calls: _,
            field_reads: _,
            settled: _,
        } = self;
        let narrowings = narrowings.values_mut();
        let narrowed = narrowings.flat_map(|it| it.if_true.iter_mut().chain(&mut it.if_false));
        let narrowed = narrowed.chain(arm_narrowings.values_mut().flatten());
        expr_ty
            .values_mut()
            .chain(pat_ty.values_mut())
            .chain(local_ty.values_mut())
            .chain(crossings.values_mut())
            .chain(narrowed.map(|(_, narrowed)| &mut narrowed.ty))
            .chain(instantiations.values_mut().flat_map(|it| &mut it.type_args))
            .chain(tag_type_args.values_mut().flatten())
            .chain(quoted_props.values_mut())
            .chain(plain_try_sites.iter_mut().map(|site| &mut site.value_ty))
            .for_each(&mut change);
    }
}
