//! What a function changes that promises only to read (Compiler → 13. The fact engine → Does).

use std::collections::BTreeSet;

use laros_base::ItemKey;
use laros_diagnostics::messages::E006;
use laros_diagnostics::{Arg, Diagnostic};

use crate::facts::{DataRef, Marks, Op, is_of_db};

use super::App;
use super::doing::{Doing, for_sure, name_of};

/// The first thing that the function `item` writes although it's marked `@reads`. One error is enough: the mark is wrong,
/// or what the function does.
pub(super) fn change_in_a_read(app: &App<'_>, item: &ItemKey) -> Option<Diagnostic> {
    let declared = app.db.item(item)?;
    if !declared.attrs.iter().any(|mark| mark.as_str() == "reads") {
        return None;
    }
    let change = Doing::first(app, item, &|op| matches!(op, Op::Write(_)))?;
    let (name, does) = (Arg::from(declared.name.clone()), change.does.clone());
    let mark = mark_that_writes(app, item);
    Some(change.refused(E006::MarkedReads { name, does, mark }))
}

/// The `@writes(…)` of a function that has `@reads` now. In `db/` it names the data that the function changes, and
/// anywhere else the service that it calls, which its `@reads` names already.
fn mark_that_writes(app: &App<'_>, item: &ItemKey) -> String {
    let data: Vec<DataRef> = if is_of_db(item) {
        let known = (app.known)(item);
        let block = known.facts.bodies.first();
        let nodes = block.into_iter().flat_map(|block| &block.nodes);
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
