//! Calls that need a provided value which may be missing (Language specification → Effects and contexts → requires,
//! rule 3; The graph → Facts → Needs).

use std::collections::BTreeSet;

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::A001;
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Diagnostic, Message};
use laros_hir::{Expr, ExprId, Item};
use laros_types::decl::{Runs, clause_with, is_marked, may_use};
use laros_types::{DeclDb, ItemSignatureKind, Provided, Ty, TypeDefId};

use crate::body_graph::{Callee, ItemGraph, NodeKind, Origin, TypedBody};
use crate::signed_out::{GuestRun, run_without};

/// A call in server code of a function that turns away whoever has no `value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedOfACall {
    call: ExprId,
    callee: ItemKey,
    value: TypeDefId,
}

/// The calls in the function `item` that need something which its own `requires` doesn't make sure of.
#[must_use]
pub fn needs_of_calls(db: &dyn DeclDb, item: &Item, graph: &ItemGraph) -> Vec<NeedOfACall> {
    if !is_server_code(db, item) {
        return Vec::new();
    }
    let signature = db.signature(&item.key);
    let there = come_with(db, signature.requires_and_uses().0);
    let needs = calls(graph).filter_map(|(call, callee)| {
        let signature = db.signature(callee);
        let mut required = signature.requires_and_uses().0.iter().filter_map(def_of);
        let value = required.find(|value| {
            // Where there's always a value, nobody is turned away.
            db.provided(value) == Some(Provided::OrRefusal) && !there.contains(value)
        })?;
        Some(NeedOfACall {
            call,
            callee: callee.clone(),
            value: value.clone(),
        })
    });
    needs.collect()
}

/// The errors of those `needs` of `item`, whose block is `of`, that no test around the call covers either.
#[must_use]
pub fn uncovered(
    db: &dyn DeclDb,
    item: &Item,
    of: TypedBody<'_>,
    needs: &[NeedOfACall],
) -> Vec<Diagnostic> {
    let signature = db.signature(&item.key);
    let (_, uses) = signature.requires_and_uses();
    let may_be_missing = uses.iter().filter(|ty| matches!(ty, Ty::Nullable(_)));
    let tests: Vec<(BTreeSet<TypeDefId>, GuestRun)> = may_be_missing
        .filter_map(|ty| {
            let value = def_of(ty)?.as_item()?;
            Some((come_with(db, [ty]), run_without(of, value)))
        })
        .collect();
    let is_tested = |need: &&NeedOfACall| {
        let mut tests = tests.iter();
        tests.any(|(there, run)| {
            there.contains(&need.value) && !run.can_run(Origin::Expr(need.call))
        })
    };
    let open = needs.iter().filter(|need| !is_tested(need));
    open.map(|need| at_call(&item.key, need.call, message(db, item, uses, need)))
        .collect()
}

/// The errors of the calls in the `@schedule` function `item` that count by the address of whoever sent a request.
#[must_use]
pub fn limits_without_an_address(
    db: &dyn DeclDb,
    item: &Item,
    graph: &ItemGraph,
) -> Vec<Diagnostic> {
    if !is_marked(item, "schedule") {
        return Vec::new();
    }
    let limited = calls(graph).filter(|(_, callee)| is_limited_by_address(db, callee));
    let errors = limited.map(|(call, callee)| {
        let error = A001::Limit {
            function: name_of(&item.key),
            callee: name_of(callee),
        };
        at_call(&item.key, call, error.into())
    });
    errors.collect()
}

fn message(db: &dyn DeclDb, item: &Item, uses: &[Ty], need: &NeedOfACall) -> Message {
    let (function, callee) = (name_of(&item.key), name_of(&need.callee));
    let value = need.value.name();
    if is_marked(item, "schedule") {
        return A001::Schedule {
            function,
            callee,
            value,
        }
        .into();
    }
    if !may_use(item) {
        return A001::Helper {
            function,
            callee,
            value,
        }
        .into();
    }
    if uses.iter().any(|ty| def_of(ty) == Some(&need.value)) {
        return A001::Maybe { callee, value }.into();
    }
    let signature = db.signature_body(&item.key);
    let requires = clause_with(&signature, "requires", value);
    let uses = clause_with(&signature, "uses", &format!("{value}?"));
    if is_marked(item, "public") {
        return A001::Public {
            function,
            callee,
            value,
            requires,
            uses,
        }
        .into();
    }
    A001::Function {
        function,
        callee,
        value,
        requires,
        uses,
    }
    .into()
}

/// Whether `item` is a function that only a server runs. The `@identity` provider may call none that reads a provided
/// value at all, which is an error of its own.
fn is_server_code(db: &dyn DeclDb, item: &Item) -> bool {
    let signature = db.signature(&item.key);
    let is_server = matches!(
        &signature.kind,
        ItemSignatureKind::Function(function)
            if matches!(function.runs, Runs::Exposed | Runs::Server)
    );
    is_server && !is_marked(item, "identity")
}

/// The calls of the project's own functions in all bodies of `graph`.
fn calls(graph: &ItemGraph) -> impl Iterator<Item = (ExprId, &ItemKey)> {
    let nodes = graph.bodies.iter().flat_map(|body| &body.nodes);
    nodes.filter_map(|node| {
        if let (NodeKind::Call(Callee::Item(callee)), Origin::Expr(call)) =
            (&node.kind, node.origin)
        {
            Some((call, callee))
        } else {
            None
        }
    })
}

/// The types of `values`, and of everything that their providers require, through any chain: where there's an `Admin`,
/// there's the `Viewer` that its provider asks for.
fn come_with<'a>(db: &dyn DeclDb, values: impl IntoIterator<Item = &'a Ty>) -> BTreeSet<TypeDefId> {
    let mut found = BTreeSet::new();
    let mut waiting: Vec<TypeDefId> = values.into_iter().filter_map(def_of).cloned().collect();
    while let Some(value) = waiting.pop() {
        if let Some(provider) = db.provider_of(&value)
            && !found.contains(&value)
        {
            let signature = db.signature(&provider);
            let (requires, _) = signature.requires_and_uses();
            waiting.extend(requires.iter().filter_map(def_of).cloned());
        }
        found.insert(value);
    }
    found
}

fn def_of(ty: &Ty) -> Option<&TypeDefId> {
    if let Ty::Adt(value) = ty.behind_null() {
        Some(&value.def)
    } else {
        None
    }
}

/// Whether `@rateLimit(…, by: Ip)` stands in front of `item`.
fn is_limited_by_address(db: &dyn DeclDb, item: &ItemKey) -> bool {
    let signature = db.signature_body(item);
    let attributes = signature.signature_entries.attr_args.iter();
    let limits = attributes.filter(|it| it.attr.as_str() == "rateLimit");
    let mut args = limits.flat_map(|it| it.args.iter().flatten());
    args.any(|arg| {
        let is_address = |name: &Name| name.as_str() == "Ip";
        let is_named = arg.name.as_ref().is_some_and(|it| it.as_str() == "by");
        is_named
            && matches!(&signature.exprs[arg.value], Expr::Path(path) if path.segments.last().is_some_and(is_address))
    })
}

fn at_call(item: &ItemKey, call: ExprId, error: Message) -> Diagnostic {
    let body = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let node = BodyNode::Expr(call.into_raw());
    Diagnostic::new(error, Anchor::Body { body, node })
}

fn name_of(item: &ItemKey) -> Name {
    item.name.ident().cloned().unwrap_or_else(Name::missing)
}
