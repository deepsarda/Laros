//! Calls: which function each one calls, and what it's given.

use laros_base::{ItemKey, ItemKind};
use laros_hir::{CallArg, Expr, ExprId, LibraryFile, ProjectMember, Resolution};
use laros_types::decl::Runs;
use laros_types::{ItemSignatureKind, MemberRef, Ty};

use super::super::model::{Callee, LinkEnd, LinkKind, NodeKind};
use super::reads::Read;
use super::{Cause, Walk, number};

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
        let args = args.iter().map(|arg| arg.value);
        let receiver = if let Expr::Field { base, .. } = of.body.exprs[callee] {
            Some(base)
        } else {
            None
        };
        let Some(called) = self.callee(expr, callee) else {
            self.made_from(receiver.into_iter().chain(args), reads);
            return;
        };
        let is_exposed = matches!(&called, Callee::Item(item) if self.is_exposed(item));
        let held_in = matches!(called, Callee::Held).then_some(callee);
        let ty = of.types.expr_ty.get(expr).cloned();
        let node = self.call_node(called, cause, ty);
        let mut given = Vec::new();
        for value in held_in.or(receiver).into_iter().chain(args) {
            self.read(value, &mut given);
        }
        let kind = if is_exposed {
            LinkKind::Argument
        } else {
            LinkKind::Uses
        };
        self.take(kind, &given, node);
        reads.push(Read::whole(node, cause));
    }

    /// Makes the node of a call. One of the project's code has a link to the body that runs.
    pub(super) fn call_node(&mut self, called: Callee, cause: Cause, ty: Option<Ty>) -> u32 {
        let body = if let Callee::Item(item) = &called {
            Some(LinkEnd::Item(item.clone()))
        } else {
            None
        };
        let node = self.node(NodeKind::Call(called), cause, ty);
        if let Some(body) = body {
            self.link(LinkKind::Calls, node, body, cause);
        }
        node
    }

    /// What the call `expr` calls, by the name or value `callee`. `None` where it calls nothing and builds a value.
    fn callee(&self, expr: ExprId, callee: ExprId) -> Option<Callee> {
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
                MemberRef::StoreFunction { .. } | MemberRef::Unknown => Some(Callee::Unknown),
            };
        }
        match of.names.expr_resolutions.get(callee) {
            Some(Resolution::Item(item)) if item.kind == ItemKind::Function => {
                Some(Callee::Item(item.clone()))
            }
            Some(Resolution::Item(item)) if item.kind == ItemKind::Constant => Some(Callee::Held),
            Some(Resolution::Item(item)) if item.kind.is_type() => None,
            Some(&Resolution::Local(local)) => {
                let place = of.body.params.iter().position(|&param| param == local);
                Some(place.map_or(Callee::Held, |place| Callee::Param(number(place))))
            }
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

    fn is_exposed(&self, item: &ItemKey) -> bool {
        let signature = self.db.signature(item);
        matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.runs == Runs::Exposed)
    }
}
