//! Places the skeletons of a route's bodies in each other (The route graph → The placement walk).

use std::sync::Arc;

use laros_base::{ItemKey, ItemKind, Name, maybe_grow};

use crate::routes::Route;
use crate::skeleton::{Handed, Inserted, ShapeUse, SkeletonShape, UseCallee};

use super::{Binding, Instance, PlacedPart, RouteGraph};

/// All that stands on `route`. `shape_of` gives the skeleton of a declaration, if it shows something.
#[must_use]
pub fn place(
    route: &Route,
    shape_of: &dyn Fn(&ItemKey) -> Option<Arc<SkeletonShape>>,
) -> RouteGraph {
    let mut placing = Placing {
        way: route.layouts.iter().chain([&route.page]).collect(),
        shape_of,
        graph: RouteGraph::default(),
    };
    placing.item(placing.way[0], None, None);
    placing.graph
}

struct Placing<'a> {
    /// The layouts, the outermost first, and then the page.
    way: Vec<&'a ItemKey>,
    shape_of: &'a dyn Fn(&ItemKey) -> Option<Arc<SkeletonShape>>,
    graph: RouteGraph,
}

/// What came of a body that a part shows.
enum Shown {
    /// It's placed. This is its first part.
    At(u32),
    /// It's one of those that the part is in.
    Again,
    /// It has nothing to show.
    Nothing,
}

impl Placing<'_> {
    /// Places the declaration `item` in the part `placed_at`. The code of `written_in` names it.
    fn item(&mut self, item: &ItemKey, placed_at: Option<u32>, written_in: Option<u32>) -> Shown {
        match (self.shape_of)(item) {
            Some(shape) => self.body((item.clone(), shape, 0), placed_at, written_in),
            None => Shown::Nothing,
        }
    }

    /// Places a function that's written in the instance `written_in`, by the part of the skeleton that it starts with.
    fn function(&mut self, written_in: u32, root: u32, placed_at: u32) {
        let of = &self.graph.instances[written_in as usize];
        let body = (of.item.clone(), Arc::clone(&of.shape), root);
        self.body(body, Some(placed_at), Some(written_in));
    }

    fn body(
        &mut self,
        (item, shape, root): (ItemKey, Arc<SkeletonShape>, u32),
        placed_at: Option<u32>,
        written_in: Option<u32>,
    ) -> Shown {
        // Its own code may show it again, straight or through others. The markup in its tag isn't its own: in
        // `<Card><Card /></Card>`, no card shows itself.
        let mut around = written_in;
        while let Some(at) = around {
            let outer = &mut self.graph.instances[at as usize];
            if (outer.root, &outer.item) == (root, &item) {
                outer.repeats.extend(placed_at);
                return Shown::Again;
            }
            around = outer.written_in;
        }
        let at = number(self.graph.instances.len());
        let owner = match written_in {
            Some(outer) if !matches!(item.kind, ItemKind::Page | ItemKind::Layout) => {
                self.graph.instances[outer as usize].owner
            }
            _ => at,
        };
        self.graph.instances.push(Instance {
            item,
            shape,
            root,
            placed_at,
            written_in,
            owner,
            repeats: Vec::new(),
        });
        let first = self.part(at, root, placed_at);
        maybe_grow(|| self.inside(at, root, None, first));
        Shown::At(first)
    }

    fn part(&mut self, instance: u32, part: u32, parent: Option<u32>) -> u32 {
        self.graph.parts.push(PlacedPart {
            instance,
            part,
            parent,
        });
        number(self.graph.parts.len() - 1)
    }

    /// Places the parts that are in the part `start` of the instance's skeleton, of a tag only those for its prop `fills`.
    /// They go into the placed part `into`.
    fn inside(&mut self, instance: u32, start: u32, fills: Option<&Name>, into: u32) {
        let shape = Arc::clone(&self.graph.instances[instance as usize].shape);
        // The parts around the next one, each with the placed part that what's in it goes into.
        let mut around = vec![(start, into)];
        for (at, part) in shape.inside(start) {
            while around.last().is_some_and(|it| Some(it.0) > part.parent) {
                around.pop();
            }
            // The markup in the tag of a component stands where the component shows it.
            let Some(&(outer, into)) = around.last().filter(|it| Some(it.0) == part.parent) else {
                continue;
            };
            if outer == start && part.fills.as_ref() != fills {
                continue;
            }
            let placed = self.part(instance, at, Some(into));
            let into = if let Some(shown) = shape.use_at(at) {
                self.shown(shown, placed)
            } else {
                if let Some(Inserted::Bound(value)) = shape.inserted_at(at) {
                    self.bound(instance, value, placed);
                }
                Some(placed)
            };
            around.extend(into.map(|into| (at, into)));
        }
    }

    /// Places what the use `of` shows, which is the placed part `at`. Gives the placed part that the markup in its tag goes
    /// into, if that's not up to a component.
    fn shown(&mut self, of: &ShapeUse, at: u32) -> Option<u32> {
        let instance = self.graph.parts[at as usize].instance;
        match &of.callee {
            UseCallee::Item(item) => match self.item(item, Some(at), Some(instance)) {
                Shown::At(first) => (item.kind == ItemKind::Store).then_some(first),
                Shown::Again => Some(at),
                Shown::Nothing => None,
            },
            // The library's components have no parts, and show what they get right in themselves.
            UseCallee::Library(_) => {
                for passed in &of.passed {
                    match &passed.value {
                        Handed::Bound(value) => self.bound(instance, *value, at),
                        Handed::Body(root) => self.function(instance, *root, at),
                        Handed::Item(item) => {
                            self.item(item, Some(at), Some(instance));
                        }
                    }
                }
                Some(at)
            }
            UseCallee::Bound(value) => {
                self.bound(instance, *value, at);
                None
            }
            UseCallee::Inner(root) => {
                self.function(instance, *root, at);
                None
            }
            UseCallee::Unknown => None,
        }
    }

    /// Places what the instance has for the value at the place `bound` of its skeleton: markup, or a function's.
    fn bound(&mut self, instance: u32, bound: u32, into: u32) {
        for binding in self.graph.bindings(instance, bound) {
            match binding {
                Binding::Markup {
                    instance,
                    part,
                    prop,
                } => self.inside(instance, part, Some(&prop), into),
                Binding::Function { instance, root } => self.function(instance, root, into),
                Binding::Item { instance, item } => {
                    self.item(&item, Some(into), Some(instance));
                }
                Binding::Next { layout } => {
                    let of = &self.graph.instances[layout as usize].item;
                    let next = self.way.iter().skip_while(|it| **it != of).nth(1).copied();
                    if let Some(next) = next {
                        self.item(next, Some(into), Some(layout));
                    }
                }
                Binding::Arg(_) => {}
            }
        }
    }
}

fn number(at: usize) -> u32 {
    u32::try_from(at).expect("fewer than 2^32 parts")
}
