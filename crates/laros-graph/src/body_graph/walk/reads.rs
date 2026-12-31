//! What a value is made from: the nodes that its code reads, and the nodes that it makes itself.

use std::collections::BTreeSet;

use laros_base::{ItemKey, ItemKind, Name};
use laros_hir::{
    BinaryOp, Expr, ExprId, LocalId, LocalOrigin, MapKey, Pat, PatId, ProjectMember, Resolution,
    StatusPart, StdId, StrPart, UnaryOp,
};
use laros_types::{MemberRef, Ty, TypeDefId};

use super::super::model::{
    BodyPlace, Branch, Callee, LinkEnd, LinkKind, Named, NodeKind, Origin, StepKind, ValueNode,
};
use super::bodies::{Gives, Source};
use super::{Cause, Context, Walk};
use crate::facts::Term;

/// A node whose value some code reads.
#[derive(Debug, Clone)]
pub(super) struct Read {
    pub(super) from: Source,
    pub(super) fields: Vec<Name>,
    /// The code that reads it, as long as it goes: `c.items.length`.
    pub(super) cause: Cause,
    /// Whether it's still the node's own value, or a part of it, and nothing that's made from it. A field that's read
    /// next is then another part of the node's value.
    pub(super) is_own: bool,
    pub(super) is_awaited: bool,
    /// Whether it only picks which value is used.
    pub(super) is_condition: bool,
    /// What it is of a live value beside the data, like `add.status`.
    pub(super) status: Option<StatusPart>,
    /// Whether it's what an arm has taken out of a live value: the `p` of `Done(p)`. That's worked out where the arm is,
    /// while the live value itself goes on changing.
    pub(super) is_answer: bool,
    /// Its place among the names that inner bodies read around them, if it may be one.
    pub(super) capture: Option<usize>,
}

impl Read {
    pub(super) const fn whole(from: Source, cause: Cause) -> Self {
        Self {
            from,
            fields: Vec::new(),
            cause,
            is_own: true,
            is_awaited: false,
            is_condition: false,
            status: None,
            is_answer: false,
            capture: None,
        }
    }

    /// The same for a value that's made from it.
    pub(super) fn closed(&self) -> Self {
        Self {
            is_own: false,
            ..self.clone()
        }
    }

    /// The same for a value that it only picks.
    pub(super) fn picking(&self) -> Self {
        Self {
            is_condition: true,
            ..self.closed()
        }
    }
}

/// What a name stands for that's bound to the value. Whoever bound it has waited for the value.
///
/// A value that reads one thing twice, like `a + a`, is made from it once. Otherwise a name for such a value, read twice in
/// the next one, and so on, would double them each time.
pub(super) fn waited(reads: &[Read]) -> Vec<Read> {
    let mut seen = BTreeSet::new();
    let once = reads.iter().filter(|it| {
        let how = (it.is_own, it.is_condition, it.is_answer);
        seen.insert((it.from, &it.fields, it.status, how))
    });
    let waited = |read: &Read| Read {
        is_awaited: false,
        ..read.clone()
    };
    once.map(waited).collect()
}

impl Walk<'_> {
    /// Walks the value `expr`, and gives what it's made from.
    pub(super) fn reads(&mut self, expr: ExprId) -> Vec<Read> {
        let mut reads = Vec::new();
        self.read(expr, &mut reads);
        reads
    }

    pub(super) fn read(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        laros_base::maybe_grow(|| self.read_code(expr, reads));
    }

    fn read_code(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        let of = self.of;
        let cause = self.enter(Origin::Expr(expr));
        if let Some(outside) = self.outside(expr) {
            let ty = of.types.expr_ty.get(expr).cloned();
            let node = if let NodeKind::Call(constant) = outside {
                self.call_node(constant, Box::default(), cause, ty)
            } else {
                self.node(outside, cause, ty)
            };
            reads.push(self.read_of(node, cause));
            return;
        }
        match &of.body.exprs[expr] {
            Expr::Path(_) => {
                if let Some(&Resolution::Local(local)) = of.names.expr_resolutions.get(expr) {
                    let from = reads.len();
                    self.read_local(local, cause, reads);
                    if of.body.locals[local].origin == LocalOrigin::Ref {
                        let ty = of.types.expr_ty.get(expr).cloned();
                        let node = self.node(NodeKind::Value(ValueNode::Dom), cause, ty);
                        self.uses(&reads.split_off(from), node);
                        reads.push(self.read_of(node, cause));
                    }
                }
            }
            Expr::Field { base, name, .. } => {
                let from = reads.len();
                self.read(*base, reads);
                let member = of.types.members.get(&expr);
                let is_field = member.is_some_and(is_a_field);
                let status = member.and_then(|member| status_of(member, name));
                for read in reads[from..].iter_mut().filter(|read| read.is_own) {
                    read.cause = cause;
                    if is_field {
                        read.fields.push(name.clone());
                        // What a stream has sent stays that, although `status` stands in front of it.
                        read.status = read.status.max(status);
                        if let Some(capture) = read.capture {
                            self.captures[capture].goes_on(read);
                        }
                    } else {
                        read.is_own = false;
                    }
                }
            }
            Expr::Call { callee, args, .. } => self.call(expr, *callee, args, cause, reads),
            // What a `Result` holds is its own, like the data of a live value.
            &(Expr::Try(value) | Expr::ChainEnd(value)) => self.read(value, reads),
            &Expr::Unary {
                op: UnaryOp::Await,
                operand,
            } => {
                let from = reads.len();
                self.read(operand, reads);
                for read in &mut reads[from..] {
                    read.is_awaited = true;
                }
            }
            &Expr::Binary {
                op: BinaryOp::Nullish,
                lhs,
                rhs,
            } => {
                self.read(lhs, reads);
                self.read(rhs, reads);
            }
            &Expr::Unary { operand, .. } => self.made_from([operand], reads),
            &Expr::Binary { lhs, rhs, .. } => self.made_from([lhs, rhs], reads),
            &(Expr::Is { value, .. } | Expr::Refused { value, .. }) => {
                self.made_from([value], reads);
            }
            &Expr::Index { base, index } => self.made_from([base, index], reads),
            Expr::List(items) => self.made_from(items.iter().copied(), reads),
            Expr::Map(entries) => {
                for (key, value) in entries {
                    let key = if let MapKey::Value(key) = key {
                        Some(*key)
                    } else {
                        None
                    };
                    self.made_from(key.into_iter().chain([*value]), reads);
                }
            }
            Expr::Record { fields, .. } => {
                self.made_from(fields.iter().map(|&(_, value)| value), reads);
            }
            Expr::Str { parts, tag, .. } => {
                self.made_from(tag.iter().copied().chain(inserted(parts)), reads);
            }
            Expr::Raise(value) => {
                self.raise(StepKind::Raise, cause);
                if let Some(value) = value {
                    self.reads(*value);
                }
            }
            Expr::NotFound => self.raise(StepKind::NotFound, cause),
            &Expr::Element(element) => self.element(element),
            &Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let tested = self.tested(cond, reads);
                self.decided(&tested, Branch::Then, |this| this.read(then_expr, reads));
                self.decided(&tested, Branch::Else, |this| this.read(else_expr, reads));
            }
            Expr::Match { value, arms, .. } => self.arms(*value, arms, reads),
            &Expr::Block(block) => self.block(block, false, reads),
            &Expr::Lambda(lambda) => {
                let read = self.lambda(expr, lambda, cause);
                reads.push(read);
            }
            &Expr::Timer {
                arg, param, block, ..
            } => {
                self.made_from(arg, reads);
                self.block_at(BodyPlace::Timer(expr), Context::Handler, None, |this| {
                    if let Some((param, _)) = param {
                        this.declare(ValueNode::Param, param, None);
                    }
                    this.body(block, Gives::Nothing);
                });
            }
            Expr::SelfValue => {
                let own = self.own.clone();
                reads.extend(own.map(|own| self.read_name(&own, cause)));
            }
            Expr::Missing | Expr::Lit(_) | Expr::EmptyBraces | Expr::Nothing | Expr::Null => {}
        }
    }

    /// Reads the value of a name of the block.
    pub(super) fn read_local(&mut self, local: LocalId, cause: Cause, reads: &mut Vec<Read>) {
        let known = if self.of.body.locals[local].origin == LocalOrigin::Function {
            vec![Read::whole(Source::Function(local), cause)]
        } else {
            self.locals.get(local).cloned().unwrap_or_default()
        };
        reads.extend(known.iter().map(|read| self.read_name(read, cause)));
    }

    /// The node of `expr`, if it reads a value that isn't the declaration's own by its name: `Viewer`, `Theme.mode`,
    /// `env.apiKey`, a constant of the project or the library. The name of a type or a module that only stands in front of a function has no type.
    pub(super) fn outside(&self, expr: ExprId) -> Option<NodeKind> {
        let of = self.of;
        let ty = of.types.expr_ty.get(expr)?;
        let of_item = |item: &ItemKey| {
            if item.kind == ItemKind::Constant {
                return Some(NodeKind::Call(Callee::Item(item.clone())));
            }
            let is_a_value = !matches!(ty, Ty::Fn(_) | Ty::Unknown);
            is_a_value.then(|| NodeKind::Value(ValueNode::Named(Named::Item(item.clone()))))
        };
        let named = match of.names.member_resolutions.get(expr) {
            Some(ProjectMember::EnvVar { config, name }) => Named::Env {
                config: config.clone(),
                name: name.clone(),
            },
            Some(ProjectMember::Collection(item) | ProjectMember::Shared(item)) => {
                return of_item(item);
            }
            Some(
                ProjectMember::DbFile(_) | ProjectMember::DbFunction(_) | ProjectMember::Unknown,
            ) => return None,
            None => match (of.types.members.get(&expr), &of.body.exprs[expr]) {
                (Some(MemberRef::StdMember { key, .. }), _) if key.kind == ItemKind::Constant => {
                    return Some(NodeKind::Call(Callee::Api(key.clone())));
                }
                (Some(MemberRef::Field { owner, .. }), Expr::Field { name, .. }) => {
                    let store = owner.key().filter(|it| it.kind == ItemKind::Store)?;
                    Named::StoreField(store.clone(), name.clone())
                }
                _ => match of.names.expr_resolutions.get(expr)? {
                    Resolution::Item(item) => return of_item(item),
                    &Resolution::Std(StdId::DOM) => return Some(NodeKind::Value(ValueNode::Dom)),
                    &Resolution::Std(value) if !ty.is_unknown() => Named::Std(value),
                    Resolution::External(binding) => Named::Imported(binding.clone()),
                    Resolution::Local(_)
                    | Resolution::TypeParam(_)
                    | Resolution::SelfType
                    | Resolution::Std(_)
                    | Resolution::Currency(_)
                    | Resolution::CaseWaiting
                    | Resolution::FieldWaiting
                    | Resolution::Unknown => return None,
                },
            },
        };
        Some(NodeKind::Value(ValueNode::Named(named)))
    }

    /// Walks the `parts` of a value that's something else than each of them, like a sum or a list.
    pub(super) fn made_from(
        &mut self,
        parts: impl IntoIterator<Item = ExprId>,
        reads: &mut Vec<Read>,
    ) {
        let from = reads.len();
        for part in parts {
            self.read(part, reads);
        }
        for read in &mut reads[from..] {
            read.is_own = false;
        }
    }

    /// Ends the part around it with a failure, or the page.
    fn raise(&mut self, step: StepKind, cause: Cause) {
        let node = self.node(NodeKind::Step(step), cause, None);
        if let Some(part) = self.around.part {
            self.link(LinkKind::Raises, node, LinkEnd::Node(part), cause);
        }
    }

    /// Lets the names of `pat` stand for the value that it matches, which is made from `matched`.
    /// `term` says which value is matched.
    pub(super) fn bind(&mut self, pat: PatId, matched: &[Read], term: &Term) {
        let of = self.of;
        let bound = match &of.body.pats[pat] {
            Pat::Bind(local) | Pat::Typed { local, .. } => {
                self.locals.insert(*local, waited(matched));
                self.terms.insert(*local, term.clone());
                return;
            }
            // What a state holds is the live value's data. What another case holds is a part of the value that no
            // field names, so whoever reads it counts as reading all.
            Pat::Case { .. } if of.types.pat_ty.get(pat).is_some_and(|ty| ty.is_live()) => {
                let answer = |read: &Read| Read {
                    is_answer: true,
                    ..read.clone()
                };
                matched.iter().map(answer).collect()
            }
            Pat::Case { .. } => matched.iter().map(Read::closed).collect(),
            Pat::Or(_) | Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null => matched.to_vec(),
        };
        let is_whole = matches!(of.body.pats[pat], Pat::Or(_));
        let term = if is_whole {
            term.clone()
        } else {
            Term::default()
        };
        for &inside in of.body.pats[pat].inside() {
            laros_base::maybe_grow(|| self.bind(inside, &bound, &term));
        }
    }
}

/// Whether the member is a part of the data in front of the dot. The `length` of a list isn't, since it's worked out from
/// all of it, but what a live value has is: a part that shows an action's `status` reads nothing else of the action. And
/// a server knows `Location.path`, but not `Location.hash`.
pub(super) fn is_a_field(member: &MemberRef) -> bool {
    match member {
        MemberRef::Field {
            owner: TypeDefId::Std(library),
            ..
        } => library.is_live() || *library == StdId::LOCATION,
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

/// What `field` is of a live value beside its data, if the member is a part of one.
fn status_of(member: &MemberRef, field: &Name) -> Option<StatusPart> {
    let MemberRef::Field { owner, .. } = member else {
        return None;
    };
    if let &TypeDefId::Std(live) = owner {
        StatusPart::of(live, field.as_str())
    } else {
        StatusPart::in_record(owner.key()?, field.as_str())
    }
}

/// The values that stand in a text.
pub(super) fn inserted(parts: &[StrPart]) -> impl Iterator<Item = ExprId> {
    parts.iter().filter_map(|part| match part {
        StrPart::Interp(value) => Some(*value),
        StrPart::Text(_) => None,
    })
}
