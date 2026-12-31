//! What stands on a route as text, for `laros inspect` and the tests.

use std::fmt::Write as _;

use laros_base::ItemKind;

use crate::print::name_of;
use crate::routes::{Route, written};
use crate::skeleton::Step;

use super::{Binding, RouteGraph};

/// Writes out what stands on `route`: a line for each body with the part that shows it, whose markup it belongs to, what's
/// required there, and what it gets for each value that it takes. Then one for each part, with the part that it's in and
/// its id.
#[must_use]
pub fn print_route(route: &Route, graph: &RouteGraph) -> String {
    let layouts = route.layouts.iter().map(name_of);
    let mut out = format!(
        "route  {}  page {}  layouts [{}]\ninstances\n",
        written(&route.address),
        name_of(&route.page),
        listed(layouts)
    );
    let number = |at: Option<u32>| at.map_or_else(|| "none".to_owned(), |it| it.to_string());
    let or_none = |all: String| {
        if all.is_empty() {
            "none".to_owned()
        } else {
            all
        }
    };
    for (at, it) in (0..).zip(&graph.instances) {
        let owner = &graph.instances[it.owner as usize].item;
        let owner = if owner.kind == ItemKind::Page {
            "page".to_owned()
        } else {
            name_of(owner)
        };
        let gates = or_none(listed(graph.gates(at).iter().map(|it| it.name())));
        let taken = (0..).zip(&it.shape.bound);
        let taken = taken.filter(|(_, bound)| bound.root == it.root);
        let taken =
            taken.map(|(bound, of)| format!("{} = {}", of.name, bound_to(graph, at, bound)));
        let _ = write!(
            out,
            "{at:>3}  {:<16}  at {:<4}  owner {owner}  gates {gates}  bindings: {}",
            name(graph, at),
            number(it.placed_at),
            or_none(listed(taken))
        );
        if !it.repeats.is_empty() {
            let _ = write!(out, "  again at {}", listed(&it.repeats));
        }
        out.push('\n');
    }
    out.push_str("parts\n");
    for (at, part) in (0..).zip(&graph.parts) {
        let shape = &graph.instances[part.instance as usize].shape;
        let path: Vec<String> = graph.path(at).into_iter().map(Step::to_string).collect();
        let _ = writeln!(
            out,
            "{at:>3}  {:<9}  instance {:<3}  in {:<4}  {}",
            shape.parts[part.part as usize].kind.word(),
            part.instance,
            number(part.parent),
            path.join(" › ")
        );
    }
    out
}

fn listed(all: impl IntoIterator<Item = impl ToString>) -> String {
    let all: Vec<String> = all.into_iter().map(|it| it.to_string()).collect();
    all.join(", ")
}

/// `Table`, `Table/row` for a function in it, and `Table/body 4` for one without a name.
fn name(graph: &RouteGraph, at: u32) -> String {
    let it = &graph.instances[at as usize];
    let item = name_of(&it.item);
    if it.root == 0 {
        return item;
    }
    let own = it.shape.parts[it.root as usize].steps.iter();
    match own.flat_map(|step| &step.name).next() {
        Some(own) => format!("{item}/{own}"),
        None => format!("{item}/body {}", it.root),
    }
}

/// `Arg(3, Use AddToCart#0)`: what the instance 3 gives with that tag.
fn bound_to(graph: &RouteGraph, at: u32, bound: u32) -> String {
    let step = |instance: u32, part: u32| {
        let shape = &graph.instances[instance as usize].shape;
        let own = shape.parts[part as usize].steps.last();
        own.map(Step::to_string).unwrap_or_default()
    };
    let bindings = graph.bindings(at, bound).into_iter().map(|it| match it {
        Binding::Arg(at) => {
            let part = graph.parts[at as usize];
            format!("Arg({}, {})", part.instance, step(part.instance, part.part))
        }
        Binding::Markup { instance, part, .. } => {
            format!("Markup({instance}, {})", step(instance, part))
        }
        Binding::Function { instance, root } => format!("Function({instance}, body {root})"),
        Binding::Item { instance, item } => format!("Function({instance}, {})", name_of(&item)),
        Binding::Next { layout } => {
            let next = (0..).zip(&graph.instances);
            let next = next.filter(|(at, it)| it.owner == *at && it.written_in == Some(layout));
            format!("Next({})", listed(next.map(|(at, _)| at)))
        }
    });
    let bindings: Vec<String> = bindings.collect();
    bindings.join(" or ")
}
