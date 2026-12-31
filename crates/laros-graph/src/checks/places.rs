//! Whether the code of a body can run where it stands (The graph → Where code may run: places, client files and
//! packages).

use laros_base::ItemKey;
use laros_hir::{FileKind, PlaceSet, classify_file_kind};
use laros_types::DeclDb;

use crate::body_graph::{BodyGraph, Callee, NodeId, NodeKind, Region, context_of_a_file};
use crate::facts::{Elem, Facts, GraphCase, GraphError, tied_to};

/// The nodes of `body`, whose facts are `facts`, that need something which one of the body's places doesn't have. A
/// node has one error at most.
pub(super) fn place_errors(db: &dyn DeclDb, body: &BodyGraph, facts: &[Facts]) -> Vec<GraphError> {
    let mut errors = Vec::new();
    for ((index, node), facts) in (0..).zip(&body.nodes).zip(facts) {
        let places = places_of(&body.id.item, body.regions[node.region as usize]);
        // Code that has a place by itself has the error there, and not at each call of it.
        let told = if let NodeKind::Call(Callee::Item(called)) = &node.kind {
            fixed_places(called)
        } else if let NodeKind::Call(Callee::Inner(_)) = &node.kind {
            fixed_places(&body.id.item)
        } else {
            PlaceSet::NONE
        };
        let refused = facts.runs_on.iter().filter_map(|(elem, via_unknown)| {
            let Elem::Own(why) = elem else {
                return None;
            };
            let is_refused = !via_unknown && places.has(why.place) && !told.has(why.place);
            is_refused.then_some(why)
        });
        // What the call itself needs comes before what the function behind it does.
        let own = tied_to(db, &node.kind).map(|(_, because)| because);
        if let Some(why) = refused.min_by_key(|why| own.as_ref() != Some(&why.because)) {
            let refused_at = NodeId {
                body: body.id.clone(),
                index,
            };
            errors.push(GraphError {
                case: GraphCase::WrongPlace(why.clone()),
                from: refused_at.clone(),
                refused_at,
            });
        }
    }
    errors
}

/// Where code of `item` runs that stands in `region`. None where that's up to whoever calls it.
fn places_of(item: &ItemKey, region: Region) -> PlaceSet {
    match region {
        // Some contexts are anywhere, like the one of a function for `filter`.
        Region::Fixed(context) if context.rule().places != PlaceSet::ALL => context.rule().places,
        Region::Fixed(_) | Region::Callers => fixed_places(item),
    }
}

/// Where all code of `item` runs. A component's runs in the browser, and makes the first HTML on a server too.
fn fixed_places(item: &ItemKey) -> PlaceSet {
    let file = classify_file_kind(&item.file).kind;
    if item.kind.has_component_body() || file == FileKind::Client {
        return PlaceSet::PAGE;
    }
    context_of_a_file(file).map_or(PlaceSet::NONE, |context| context.rule().places)
}
