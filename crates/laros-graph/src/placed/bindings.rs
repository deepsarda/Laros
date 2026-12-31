//! What a body gets on a route for each value that it takes.

use laros_base::{ItemKey, ItemKind, Name};

use crate::skeleton::{Handed, UseCallee};

use super::{Instance, PlacedPart, RouteGraph};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    /// What a placed part gives that shows the body.
    Arg(u32),
    /// The markup that's written for the prop `prop` in a tag: at the part `part` of the instance's skeleton.
    Markup {
        instance: u32,
        part: u32,
        prop: Name,
    },
    /// A function that's written in the instance, by the part of the skeleton that it starts with.
    Function { instance: u32, root: u32 },
    /// A function of the app that the instance names.
    Item { instance: u32, item: ItemKey },
    /// What a layout has around it: the next layout, or the page.
    Next { layout: u32 },
}

impl RouteGraph {
    /// What the instance `at` has for the value at the place `bound` of its skeleton. There are several where the code
    /// picks one, like `footer=@{big ? footer : <b>Tea</b>}`, and for a body that shows itself again. Markup that only
    /// exists when the program runs is a [`Binding::Arg`], as any other value is.
    #[must_use]
    pub fn bindings(&self, at: u32, bound: u32) -> Vec<Binding> {
        let mut at = at;
        let shape = &self.instances[at as usize].shape;
        let bound = &shape.bound[bound as usize];
        // A function reads what the code around it takes.
        while self.instances[at as usize].root != bound.root {
            let Some(outer) = self.instances[at as usize].written_in else {
                return Vec::new();
            };
            at = outer;
        }
        let of = &self.instances[at as usize];
        if of.item.kind == ItemKind::Layout && of.root == 0 {
            return vec![Binding::Next { layout: at }];
        }
        let mut found = self.markup_for(of, &bound.name);
        if found.is_empty() {
            found.extend(of.placed_at.map(Binding::Arg));
        }
        found.extend(of.repeats.iter().copied().map(Binding::Arg));
        found
    }

    /// The markup that `of` gets for `prop` in its tag, and the functions that give it some, as far as the code says which.
    fn markup_for(&self, of: &Instance, prop: &Name) -> Vec<Binding> {
        let mut found = Vec::new();
        let Some(placed_at) = of.placed_at else {
            return found;
        };
        let PlacedPart { instance, part, .. } = self.parts[placed_at as usize];
        let shape = &self.instances[instance as usize].shape;
        // Only a tag gives something by a name. One of the library's says nothing about the parameters of a function.
        let shown = shape.use_at(part);
        let Some(shown) = shown.filter(|it| matches!(it.callee, UseCallee::Item(_))) else {
            return found;
        };
        if shape.is_filled(part, prop) {
            let prop = prop.clone();
            found.push(Binding::Markup {
                instance,
                part,
                prop,
            });
        }
        for passed in shown.passed.iter().filter(|it| it.prop == *prop) {
            match passed.value {
                Handed::Body(root) => found.push(Binding::Function { instance, root }),
                Handed::Item(ref item) => {
                    let item = item.clone();
                    found.push(Binding::Item { instance, item });
                }
                Handed::Bound(bound) => {
                    let mut given = self.bindings(instance, bound);
                    given.retain(|it| !matches!(it, Binding::Arg(_)));
                    found.extend(given);
                }
            }
        }
        found
    }
}
