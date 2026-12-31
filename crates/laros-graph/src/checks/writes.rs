//! What a function changes that may only read, by its `@reads` or by answering a `GET` (Compiler → 13. The fact engine →
//! Does; Security → What a GET may do).

use std::collections::BTreeSet;

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::messages::E006;
use laros_diagnostics::{Anchor, Arg, Diagnostic, ItemPart};
use laros_hir::Item;
use laros_types::decl::is_marked;

use crate::facts::{DataRef, Knowing, Marks, Op, is_of_db};

use super::App;
use super::doing::{Doing, for_sure, name_of};

/// The error of the function `item`. One is enough: either what it promises is wrong, or what it does.
pub(super) fn change_in_a_read(app: &App<'_>, item: &ItemKey) -> Option<Diagnostic> {
    if item.kind != ItemKind::Function {
        return None;
    }
    let function = &*app.db.item(item)?;
    let reads = is_marked(function, "reads");
    let marked = reads.then(|| mark_of_a_write(app, function)).flatten();
    let gets = is_marked(function, "get");
    marked.or_else(|| gets.then(|| write_behind_a_get(app, function)).flatten())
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

/// Whether a function that does `op` is a write (Language specification → Effects and contexts).
const fn is_a_change(op: &Op) -> bool {
    matches!(op, Op::Write(_) | Op::Session(_) | Op::Cookie(_))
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
