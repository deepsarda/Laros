//! What a function does that only reads, by its `@reads`, by answering a `GET`, or since nothing in it changes anything
//! (Compiler → 13. The fact engine → Does; Security → What a GET may do; API reference → 10.5).

use std::collections::BTreeSet;

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::messages::E006;
use laros_diagnostics::{Anchor, Arg, BodyPart, BodyRef, Diagnostic, ItemPart};
use laros_hir::{Item, METHODS, Shared};
use laros_types::decl::is_marked;

use crate::body_graph::{BodyPlace, Callee, NodeKind, Origin};
use crate::chain::Known;
use crate::facts::{DataRef, Elem, Knowing, Marks, Op, is_of_db};

use super::App;
use super::doing::{Doing, for_sure, name_of};

/// The error of the function `item`. One is enough: either what it promises is wrong, or what it does.
pub(super) fn change_in_a_read(app: &App<'_>, item: &ItemKey) -> Option<Diagnostic> {
    if item.kind != ItemKind::Function {
        return None;
    }
    let function = &*app.db.item(item)?;
    let reads = is_marked(function, "reads");
    let gets = is_marked(function, "get");
    if !(reads || gets || function.shared == Shared::Expose) {
        return None;
    }
    let marked = reads.then(|| mark_of_a_write(app, function)).flatten();
    let answers = || gets.then(|| write_behind_a_get(app, function)).flatten();
    marked
        .or_else(answers)
        .or_else(|| what_only_a_write_has(app, function))
}

/// The first thing that `function` writes although it's marked `@reads`.
fn mark_of_a_write(app: &App<'_>, function: &Item) -> Option<Diagnostic> {
    let change = Doing::first(app, &function.key, &|op| matches!(op, Op::Write(_)))?;
    let (name, does) = (Arg::from(function.name.clone()), change.does.clone());
    let mark = mark_that_writes(app, &function.key);
    Some(change.refused(E006::MarkedReads { name, does, mark }))
}

/// The first change of a function that answers a `GET` and has a value from a cookie. A public one that only counts its
/// visitors has none.
fn write_behind_a_get(app: &App<'_>, function: &Item) -> Option<Diagnostic> {
    let summary = (app.known)(&function.key).facts.summary();
    let value = for_sure(&summary.facts.knows).find_map(|knowing| match knowing {
        Knowing::CookieVia(value) => Some(Arg::from(value.name())),
        Knowing::Identity(_) | Knowing::Session => None,
    })?;
    let Doing { does, way, .. } = Doing::first(app, &function.key, &is_a_change)?;
    let name = Arg::from(function.name.clone());
    let at = Anchor::Item {
        item: function.key.clone(),
        part: ItemPart::Name,
    };
    Some(Diagnostic::new(E006::AnswersAGet { name, value, does }, at).with_chain(way))
}

/// An `Idempotency.key` or an `after response` in a function that changes nothing.
fn what_only_a_write_has(app: &App<'_>, function: &Item) -> Option<Diagnostic> {
    let known = (app.known)(&function.key);
    if says_it_writes(function) || may_change(&known) {
        return None;
    }
    let name = Arg::from(function.name.clone());
    if let Some(key) = Doing::first(app, &function.key, &|op| *op == Op::IdempotencyKey) {
        let does = key.does.clone();
        return Some(key.refused(E006::KeyOfASave { name, does }));
    }
    // A function that isn't exposed belongs to whoever calls it, which may be one that saves.
    if function.shared != Shared::Expose {
        return None;
    }
    let mut places = known.graph.bodies.iter().map(|body| &body.id.place);
    let block = places.find_map(|place| {
        if let BodyPlace::AfterResponse(block) = place {
            Some(*block)
        } else {
            None
        }
    })?;
    let body = BodyRef {
        item: function.key.clone(),
        part: BodyPart::Block,
    };
    let node = Origin::Stmt(block).anchor();
    let at = Anchor::Body { body, node };
    Some(Diagnostic::new(E006::AfterResponseInARead { name }, at))
}

/// Whether `function` is a write by what stands in front of it, whatever its code does. `@get` is the one method for a
/// function that reads.
fn says_it_writes(function: &Item) -> bool {
    let mut methods = METHODS.iter().filter(|&&method| method != "get");
    is_marked(function, "writes") || methods.any(|method| is_marked(function, method))
}

/// Whether a function that does `op` is a write (Language specification → Effects and contexts).
const fn is_a_change(op: &Op) -> bool {
    matches!(op, Op::Write(_) | Op::Session(_) | Op::Cookie(_))
}

/// Whether the function changes something, or calls code that nobody knows. A package is known: a function that only
/// calls one that no destination names counts as a read.
fn may_change(Known { graph, facts }: &Known) -> bool {
    let nodes = facts.bodies.iter().flat_map(|body| &body.nodes);
    let mut ops = nodes.flat_map(|facts| facts.does.ops.iter());
    let mut nodes = graph.bodies.iter().flat_map(|body| &body.nodes);
    ops.any(|(op, _)| matches!(op, Elem::Own(op) if is_a_change(op)))
        || nodes.any(|node| {
            matches!(
                node.kind,
                NodeKind::Call(
                    Callee::Param(_) | Callee::Method { .. } | Callee::Held | Callee::Unknown
                )
            )
        })
}

/// The `@writes(…)` of a function that has `@reads` now. In `db/` it names the data that the function changes, and
/// anywhere else the service that it calls, which its `@reads` names already.
fn mark_that_writes(app: &App<'_>, item: &ItemKey) -> String {
    let data: Vec<DataRef> = if is_of_db(item) {
        let known = (app.known)(item);
        let nodes = known.facts.bodies.iter().flat_map(|body| &body.nodes);
        let ops = nodes.flat_map(|facts| for_sure(&facts.does.ops));
        let written = ops.filter_map(|op| {
            if let Op::Write(data) = op {
                Some(data.clone())
            } else {
                None
            }
        });
        written.collect()
    } else {
        Marks::on(app.db, item).reads
    };
    let names: BTreeSet<&str> = data.iter().filter_map(|it| name_of(&it.tag)).collect();
    let names: Vec<&str> = names.into_iter().collect();
    format!("@writes({})", names.join(", "))
}
