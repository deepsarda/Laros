//! Calls: which function each one calls, and what it's given.

use laros_base::{ItemKey, ItemKind};
use laros_hir::{
    CallArg, Expr, ExprId, LibraryFile, LocalId, LocalOrigin, ProjectMember, Resolution,
};
use laros_types::decl::Runs;
use laros_types::{ItemSignatureKind, MemberRef, Ty};

use super::super::model::{
    BodyId, BodyPlace, Callee, Given, LinkEnd, LinkKind, NodeId, NodeKind, Origin,
};
use super::bodies::Source;
use super::reads::Read;
use super::{Cause, Walk};

impl Walk<'_> {
    /// Walks the call `expr`, and adds what its value is made from to `reads`. A case or a newtype is written like a
    /// call and only builds a value.
    pub(super) fn call(
        &mut self,
        expr: ExprId,
        callee: ExprId,
        args: &[CallArg],
        cause: Cause,
        reads: &mut Vec<Read>,
    ) {
        let of = self.of;
        let receiver = if let Expr::Field { base, .. } = of.body.exprs[callee] {
            Some(base)
        } else {
            None
        };
        let Some(called) = self.callee(expr, callee) else {
            let args = args.iter().map(|arg| arg.value);
            self.made_from(receiver.into_iter().chain(args), reads);
            return;
        };
        let is_exposed = matches!(&called, Callee::Item(item) if self.is_exposed(item));
        if let Callee::Inner(_) = called {
            self.name_called(callee);
        }
        let is_a_value = matches!(called, Callee::Held | Callee::Param(_));
        let held_in = is_a_value.then_some(callee);
        let updates = matches!(
            of.types.members.get(&callee),
            Some(MemberRef::StdMember { updates: true, .. })
        );
        let ty = of.types.expr_ty.get(expr).cloned();
        let passed = self.passed_to(&called, receiver, args);
        let node = self.call_node(called.clone(), passed.given.into(), cause, ty);
        let kind = if is_exposed {
            LinkKind::Argument
        } else {
            LinkKind::Uses
        };
        if let Some(value) = held_in.or(receiver) {
            let reads = self.reads(value);
            self.take(kind, &reads, node, passed.receiver);
        }
        let read = self.read_args(&called, receiver.is_some(), args);
        for (reads, param) in read.iter().zip(passed.args) {
            self.take(kind, reads, node, param);
        }
        if let Some(changed) = receiver.filter(|_| updates) {
            self.writes(node, changed, cause);
        }
        reads.push(self.read_of(node, cause));
    }

    /// Makes the node of a call. One of the project's code has a link to the body that runs.
    pub(super) fn call_node(
        &mut self,
        called: Callee,
        given: Box<[Given]>,
        cause: Cause,
        ty: Option<Ty>,
    ) -> u32 {
        let body = match &called {
            Callee::Item(item) => Some(BodyId {
                item: item.clone(),
                place: BodyPlace::Root,
            }),
            &Callee::Inner(function) => Some(self.id(BodyPlace::Function(function))),
            Callee::Api(_)
            | Callee::BuiltIn(_)
            | Callee::Imported(_)
            | Callee::Package(_)
            | Callee::OfStore(..)
            | Callee::Param(_)
            | Callee::Method { .. }
            | Callee::Held
            | Callee::Unknown => None,
        };
        let node = self.node(NodeKind::Call(called), cause, ty);
        let made = &mut self.bodies[self.here].graph.nodes[node as usize];
        made.given = given;
        if let Origin::Expr(call) = cause.origin {
            made.on_failure = self.on_failure.get(call).copied();
        }
        if let Some(body) = body {
            self.link(LinkKind::Calls, node, LinkEnd::Body(body), cause);
        }
        node
    }

    /// What the call `expr` calls, by the name or value `callee`. `None` where it calls nothing and builds a value.
    pub(super) fn callee(&self, expr: ExprId, callee: ExprId) -> Option<Callee> {
        let of = self.of;
        if of.types.cases.contains_key(&expr) {
            return None;
        }
        if let Some(member) = of.types.members.get(&callee) {
            return match member {
                MemberRef::StdMember { key, .. } => Some(if LibraryFile::at(&key.file).is_some() {
                    Callee::Api(key.clone())
                } else {
                    Callee::Package(key.clone())
                }),
                MemberRef::ImplMethod { method_key, .. } => Some(Callee::Item(method_key.clone())),
                MemberRef::ConstraintMethod {
                    constraint,
                    method_key,
                    ..
                } => Some(Callee::Method {
                    constraint: *constraint,
                    method: method_key.clone(),
                }),
                MemberRef::ProjectMember => match of.names.member_resolutions.get(callee) {
                    Some(ProjectMember::DbFunction(item) | ProjectMember::Shared(item)) => {
                        Some(Callee::Item(item.clone()))
                    }
                    Some(
                        ProjectMember::DbFile(_)
                        | ProjectMember::Collection(_)
                        | ProjectMember::EnvVar { .. }
                        | ProjectMember::Unknown,
                    )
                    | None => Some(Callee::Unknown),
                },
                MemberRef::RecordWith { .. }
                | MemberRef::WithOfEveryCase { .. }
                | MemberRef::UnionCase { .. } => None,
                MemberRef::Field { .. }
                | MemberRef::UnnamedField
                | MemberRef::CaseField { .. }
                | MemberRef::FieldOfEveryCase { .. }
                | MemberRef::FormField { .. }
                | MemberRef::NewtypeValue { .. } => Some(Callee::Held),
                MemberRef::StoreFunction { owner, name } => Some(match owner.key() {
                    Some(store) => Callee::OfStore(store.clone(), name.clone()),
                    None => Callee::Unknown,
                }),
                MemberRef::Unknown => Some(Callee::Unknown),
            };
        }
        match of.names.expr_resolutions.get(callee) {
            Some(Resolution::Item(item)) if item.kind == ItemKind::Function => {
                Some(Callee::Item(item.clone()))
            }
            Some(Resolution::Item(item)) if item.kind == ItemKind::Constant => Some(Callee::Held),
            Some(Resolution::Item(item)) if item.kind.is_type() => None,
            Some(&Resolution::Local(local)) => Some(self.held_by(local)),
            Some(Resolution::External(binding)) => Some(Callee::Imported(binding.clone())),
            Some(&Resolution::Std(name)) => Some(Callee::BuiltIn(name)),
            // `f()(x)`, and a function of a value whose type isn't known.
            None if !matches!(of.body.exprs[callee], Expr::Field { .. }) => Some(Callee::Held),
            Some(
                Resolution::Item(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::Currency(_)
                | Resolution::CaseWaiting
                | Resolution::FieldWaiting
                | Resolution::Unknown,
            )
            | None => Some(Callee::Unknown),
        }
    }

    /// What a call of the name `local` calls.
    fn held_by(&self, local: LocalId) -> Callee {
        if let Some(&function) = self.functions.get(local) {
            return Callee::Inner(function);
        }
        let is_param = self.of.body.locals[local].origin == LocalOrigin::Param;
        let node = self.locals.get(local).and_then(|read| read.first());
        match node.map(|read| read.from) {
            Some(Source::Node { body, node }) if is_param => Callee::Param(NodeId {
                body: self.bodies[body].graph.id.clone(),
                index: node,
            }),
            _ => Callee::Held,
        }
    }

    fn is_exposed(&self, item: &ItemKey) -> bool {
        let signature = self.db.signature(item);
        matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.runs == Runs::Exposed)
    }
}
