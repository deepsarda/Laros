//! What a call does that every context allows, and that the callers of the function around it still have to know, like
//! that it starts a session (Compiler → 13. The fact engine → Seeds, op by op).

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind};
use laros_hir::{LibraryOp, Runs};
use laros_types::{DeclDb, ItemSignatureKind, Ty, TypeDefId};

use crate::body_graph::{BodyGraph, Callee, LinkEnd, LinkKind, Named, NodeKind, ValueNode};

use super::written::{Marks, is_of_db};
use super::{Op, SessionOp};

/// What the calls in a declaration are read by.
pub(super) struct Effects {
    /// What's written in front of it about data.
    marks: Marks,
    /// The type of the status that it `reports`.
    reports: Option<TypeDefId>,
    is_of_db: bool,
}

impl Effects {
    pub(super) fn new(db: &dyn DeclDb, item: &ItemKey) -> Self {
        let signature = db.signature(item);
        let reports = if let ItemSignatureKind::Function(sig) = &signature.kind
            && let Some(Ty::Adt(status)) = sig.reports.first()
        {
            Some(status.def.clone())
        } else {
            None
        };
        Self {
            marks: Marks::on(db, item),
            reports,
            is_of_db: is_of_db(item),
        }
    }

    /// What a call of `callee` does by itself, whose value in front of the dot is `cookie` if that's one.
    pub(super) fn of_a_call(&self, callee: &Callee, cookie: Option<&ItemKey>) -> Vec<Op> {
        match callee {
            Callee::Api(key) if Runs::of(key).is_some_and(Runs::calls_a_service) => {
                self.of_a_service()
            }
            Callee::Api(key) => {
                let does = LibraryOp::of(key);
                does.map_or_else(Vec::new, |does| self.of_the_library(does, cookie))
            }
            Callee::BuiltIn(name) => {
                let does = Runs::of_name(*name).and_then(|runs| runs.does);
                does.map_or_else(Vec::new, |does| self.of_the_library(does, cookie))
            }
            Callee::Imported(_) | Callee::Package(_) => self.of_a_service(),
            Callee::Item(_)
            | Callee::Inner(_)
            | Callee::OfStore(..)
            | Callee::Param(_)
            | Callee::Method { .. }
            | Callee::Held
            | Callee::Unknown => Vec::new(),
        }
    }

    fn of_the_library(&self, does: LibraryOp, cookie: Option<&ItemKey>) -> Vec<Op> {
        let op = match does {
            // A test may stand in `db/` too, and nothing in front of it says what it does.
            LibraryOp::InATest => Some(Op::Outside),
            LibraryOp::StartSession => Some(Op::Session(SessionOp::Start)),
            LibraryOp::UpdateSession => Some(Op::Session(SessionOp::Update)),
            LibraryOp::ClearSession => Some(Op::Session(SessionOp::Clear)),
            LibraryOp::SetCookie => cookie.cloned().map(Op::Cookie),
            LibraryOp::IdempotencyKey => Some(Op::IdempotencyKey),
            LibraryOp::AsOwner => Some(Op::AsOwner),
            LibraryOp::Report => self.reports.clone().map(Op::Reports),
            LibraryOp::Log | LibraryOp::Outside => self.outside(),
        };
        op.into_iter().collect()
    }

    /// What a call of another service or of a package does: what's written in front of the function around it. Without
    /// that nobody knows more than that it reaches something outside.
    fn of_a_service(&self) -> Vec<Op> {
        let mut ops: Vec<Op> = self.marks.ops().collect();
        if ops.is_empty() {
            ops.extend(self.outside());
        }
        ops
    }

    /// In `db/`, what's written in front of a function is all that it does outside.
    fn outside(&self) -> Option<Op> {
        (!self.is_of_db).then_some(Op::Outside)
    }
}

/// The cookie in front of the dot of each call in `body` that has one there: `currency.set("EUR")`.
pub(super) fn cookies_of(body: &BodyGraph) -> BTreeMap<u32, &ItemKey> {
    let mut found = BTreeMap::new();
    for link in &body.links {
        if let LinkEnd::Node(call) = link.to
            && link.kind == LinkKind::Uses
            && let NodeKind::Value(ValueNode::Named(Named::Item(item))) =
                &body.nodes[link.from as usize].kind
            && item.kind == ItemKind::Cookie
        {
            // What's given to the call comes behind it.
            found.entry(call).or_insert(item);
        }
    }
    found
}
