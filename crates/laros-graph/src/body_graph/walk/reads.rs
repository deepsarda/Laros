//! What a value is made from: the nodes that its code reads, and the nodes that it makes itself.

use laros_base::Name;
use laros_hir::{Expr, ExprId, Pat, PatId, Resolution};
use laros_types::{MemberRef, TypeDefId};

use super::super::model::{Callee, LinkKind, NodeKind, Origin, StepKind};
use super::{Cause, Walk};

/// A node whose value some code reads.
#[derive(Debug, Clone)]
pub(super) struct Read {
    pub(super) node: u32,
    pub(super) fields: Vec<Name>,
    /// The code that reads it, as long as it goes: `c.items.length`.
    pub(super) cause: Cause,
    /// Whether it's still the node's own value, or a part of it, and nothing that's made from it. A field that's read
    /// next is then another part of the node's value.
    is_own: bool,
}

impl Read {
    pub(super) const fn whole(node: u32, cause: Cause) -> Self {
        Self {
            node,
            fields: Vec::new(),
            cause,
            is_own: true,
        }
    }
}

impl Walk<'_> {
    /// Walks the value `expr`, and gives what it's made from.
    pub(super) fn reads(&mut self, expr: ExprId) -> Vec<Read> {
        let mut reads = Vec::new();
        self.read(expr, &mut reads);
        reads
    }

    fn read(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        laros_base::maybe_grow(|| self.read_code(expr, reads));
    }

    fn read_code(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        let of = self.of;
        let cause = self.enter(Origin::Expr(expr));
        let ty = || of.types.expr_ty.get(expr).cloned();
        match &of.body.exprs[expr] {
            Expr::Path(_) => {
                if let Some(&Resolution::Local(local)) = of.names.expr_resolutions.get(expr) {
                    let read = self.locals.get(local).into_iter().flatten();
                    reads.extend(read.map(|read| Read {
                        cause,
                        ..read.clone()
                    }));
                }
            }
            Expr::Field { base, name, .. } => {
                let from = reads.len();
                self.read(*base, reads);
                let is_field = of.types.members.get(&expr).is_some_and(is_a_field);
                for read in reads[from..].iter_mut().filter(|read| read.is_own) {
                    read.cause = cause;
                    if is_field {
                        read.fields.push(name.clone());
                    } else {
                        read.is_own = false;
                    }
                }
            }
            Expr::Call { callee, args, .. } => {
                let called = self.callee(*callee);
                let node = self.node(NodeKind::Call(called), cause, ty());
                let mut given = Vec::new();
                if let Expr::Field { base, .. } = of.body.exprs[*callee] {
                    self.read(base, &mut given);
                }
                for arg in args {
                    self.read(arg.value, &mut given);
                }
                self.uses(&given, node);
                reads.push(Read::whole(node, cause));
            }
            Expr::Raise(value) => {
                let node = self.node(NodeKind::Step(StepKind::Raise), cause, None);
                if let Some(part) = self.around.part {
                    self.link(LinkKind::Raises, node, part, cause);
                }
                if let Some(value) = value {
                    self.reads(*value);
                }
            }
            &Expr::Element(element) => self.element(element),
            // The rows of the walk table that aren't built yet.
            Expr::Refused { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::If { .. }
            | Expr::Match { .. }
            | Expr::Lambda(_)
            | Expr::Block(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::Record { .. }
            | Expr::Str { .. }
            | Expr::Timer { .. }
            | Expr::NotFound
            | Expr::SelfValue => {}
            Expr::Missing | Expr::Lit(_) | Expr::EmptyBraces | Expr::Nothing | Expr::Null => {}
        }
    }

    fn callee(&self, callee: ExprId) -> Callee {
        if let Some(Resolution::Item(item)) = self.of.names.expr_resolutions.get(callee) {
            Callee::Item(item.clone())
        } else {
            Callee::Unknown
        }
    }

    /// Lets the names of `pat` stand for the value that it matches, which is made from `matched`.
    pub(super) fn bind(&mut self, pat: PatId, matched: &[Read]) {
        let of = self.of;
        let bound = match &of.body.pats[pat] {
            Pat::Bind(local) | Pat::Typed { local, .. } => {
                self.locals.insert(*local, matched.to_vec());
                return;
            }
            // What a state holds is the live value's data. What another case holds is a part of the value that no
            // field names, so whoever reads it counts as reading all.
            Pat::Case { .. } if of.types.pat_ty.get(pat).is_some_and(|ty| ty.is_live()) => {
                matched.to_vec()
            }
            Pat::Case { .. } => matched
                .iter()
                .map(|read| Read {
                    is_own: false,
                    ..read.clone()
                })
                .collect(),
            Pat::Or(_) | Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null => matched.to_vec(),
        };
        for &inside in of.body.pats[pat].inside() {
            laros_base::maybe_grow(|| self.bind(inside, &bound));
        }
    }
}

/// Whether the member is a part of the data in front of the dot. The `length` of a list isn't, since it's worked out from
/// all of it, but what a live value has is: a part that shows an action's `status` reads nothing else of the action.
fn is_a_field(member: &MemberRef) -> bool {
    match member {
        MemberRef::Field {
            owner: TypeDefId::Std(library),
            ..
        } => library.is_live(),
        MemberRef::Field { .. }
        | MemberRef::UnnamedField
        | MemberRef::CaseField { .. }
        | MemberRef::FieldOfEveryCase { .. }
        | MemberRef::FormField { .. } => true,
        MemberRef::ImplMethod { .. }
        | MemberRef::StoreFunction { .. }
        | MemberRef::ConstraintMethod { .. }
        | MemberRef::StdMember { .. }
        | MemberRef::RecordWith { .. }
        | MemberRef::WithOfEveryCase { .. }
        | MemberRef::NewtypeValue { .. }
        | MemberRef::UnionCase { .. }
        | MemberRef::ProjectMember
        | MemberRef::Unknown => false,
    }
}
