//! What the steps of a part are called, by the code that they come from.

use laros_base::Name;
use laros_hir::{
    Attr, AttrPrefix, BinaryOp, Body, Expr, ExprId, MatchArm, Pat, PatId, Stmt, TypeRef,
};

use crate::body_graph::{Branch, Origin, PartKind};

use super::model::{Step, StepKind};

impl Step {
    /// The step `kind` that `name` says, without the words that are lost to an error.
    pub(super) fn new(kind: StepKind, name: impl IntoIterator<Item = Name>) -> Self {
        let name = name.into_iter().filter(|word| !word.is_missing());
        Self {
            kind,
            name: name.collect(),
            nth: 0,
            is_keyed: kind == StepKind::For,
        }
    }
}

/// The step of the part `kind` itself, before it has its number.
pub(super) fn of_part(body: &Body, kind: PartKind, origin: Origin) -> Step {
    let word = match kind {
        PartKind::Insertion => return Step::new(StepKind::Insert, shown(body, origin)),
        PartKind::Use => return Step::new(StepKind::Use, [tag(body, origin)]),
        PartKind::Element | PartKind::Boundary => tag(body, origin),
        PartKind::If => Name::new("if"),
        PartKind::For => Name::new("for"),
        PartKind::Match => Name::new("match"),
        PartKind::Text => Name::new("text"),
    };
    Step::new(
        StepKind::Part,
        [word].into_iter().chain(tested(body, origin)),
    )
}

fn tag(body: &Body, origin: Origin) -> Name {
    if let Origin::Element(element) = origin {
        body.elements[element].tag.clone()
    } else {
        Name::missing()
    }
}

/// The name of the value that's declared at `origin`.
pub(super) fn declared(body: &Body, origin: Origin) -> Option<Name> {
    if let Origin::Local(local) = origin {
        Some(body.locals[local].name.clone())
    } else {
        None
    }
}

/// The names that an `if` or a `match` tests, like `add.status`, or that of a loop's row.
fn tested(body: &Body, origin: Origin) -> Vec<Name> {
    if let Origin::Stmt(stmt) = origin
        && let Stmt::For { local, .. } = body.stmts[stmt]
    {
        return vec![body.locals[local].name.clone()];
    }
    let value = if let Origin::Stmt(stmt) = origin
        && let Stmt::If { cond, .. } = body.stmts[stmt]
    {
        cond
    } else if let Origin::Expr(expr) = origin
        && let &(Expr::If { cond: value, .. } | Expr::Match { value, .. }) = &body.exprs[expr]
    {
        value
    } else {
        return Vec::new();
    };
    path(body, value).unwrap_or_default()
}

/// The names of the markup that's shown, also the `heading` of `heading ?? <h3>None</h3>`.
fn shown(body: &Body, origin: Origin) -> Vec<Name> {
    let Origin::Expr(mut value) = origin else {
        return Vec::new();
    };
    while let Expr::Binary {
        op: BinaryOp::Nullish,
        lhs,
        ..
    } = body.exprs[value]
    {
        value = lhs;
    }
    path(body, value).unwrap_or_default()
}

/// The names of `value`, if it's a variable or a field of one.
fn path(body: &Body, value: ExprId) -> Option<Vec<Name>> {
    let mut fields = Vec::new();
    let mut at = value;
    while let Expr::Field { base, name, .. } = &body.exprs[at] {
        fields.push(name.clone());
        at = *base;
    }
    let Expr::Path(path) = &body.exprs[at] else {
        return None;
    };
    let names = path.segments.iter().cloned();
    Some(names.chain(fields.into_iter().rev()).collect())
}

/// Whether the tag at `origin` has a `key=`.
pub(super) fn is_keyed(body: &Body, origin: Origin) -> bool {
    let is_key = |it: &Attr| it.prefix == AttrPrefix::Plain && it.name.as_str() == "key";
    matches!(origin, Origin::Element(element) if body.elements[element].attrs.iter().any(is_key))
}

/// The step into what a `<Boundary>` has between its tags.
pub(super) fn of_content() -> Step {
    Step::new(StepKind::Boundary, [Name::new("content")])
}

/// The step into a branch of the part `around`.
pub(super) fn of_branch(body: &Body, around: Origin, branch: Branch) -> Step {
    match branch {
        Branch::Then => Step::new(StepKind::If, [Name::new("then")]),
        Branch::Else => Step::new(StepKind::If, [Name::new("else")]),
        Branch::Row => Step::new(StepKind::For, tested(body, around)),
        Branch::Arm(at) => arm(body, around, at as usize),
        Branch::Catch => Step::new(StepKind::Boundary, [Name::new("catch")]),
    }
}

/// An arm counts among those that are written, whether they hold a part or not.
fn arm(body: &Body, around: Origin, at: usize) -> Step {
    let arms: &[MatchArm] = if let Origin::Expr(value) = around
        && let Expr::Match { arms, .. } = &body.exprs[value]
    {
        arms
    } else {
        &[]
    };
    let mut names = arms.iter().map(|arm| case(body, arm.pat));
    let mut in_front: Vec<Option<Name>> = names.by_ref().take(at).collect();
    let name = names.next().flatten();
    in_front.retain(|other| *other == name);
    Step {
        nth: u32::try_from(in_front.len()).expect("a `match` has fewer than 2^32 arms"),
        ..Step::new(StepKind::Arm, name)
    }
}

/// The case that the pattern of an arm takes: `Done`, `null`, or the type that it tests.
fn case(body: &Body, pat: PatId) -> Option<Name> {
    match &body.pats[pat] {
        Pat::Case { path, .. } => path.segments.last().cloned(),
        Pat::Typed { ty, .. } => match &body.types[*ty] {
            TypeRef::Named { path, .. } => path.segments.last().cloned(),
            TypeRef::Nullable(_) | TypeRef::Function { .. } | TypeRef::Missing => None,
        },
        Pat::Null => Some(Name::new("null")),
        Pat::Missing | Pat::Wildcard | Pat::Bind(_) | Pat::Lit(_) | Pat::Or(_) => None,
    }
}
