//! The rings of the calls in an app, found with Tarjan's algorithm.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use laros_base::ItemKey;

/// After how many declarations the search asks whether it's still needed.
const ASKS_AFTER: usize = 4096;

/// The rings of calls in an app: declarations each of which gets to every other one by calls. One that calls itself is a
/// ring too. Any other declaration that's in none can be worked out by itself, after what it calls.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CallGroups {
    rings: Vec<CallGroup>,
    /// The number of the ring that a declaration is in.
    ring_of: HashMap<ItemKey, usize>,
}

/// A ring: its declarations, sorted by their keys. So a call elsewhere in the app changes none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CallGroup(pub Arc<[ItemKey]>);

impl CallGroups {
    /// Finds the rings of an app with these declarations, each with its [`callees`](super::callees). Now and then it
    /// calls `go_on`, which may stop it.
    #[must_use]
    pub fn new(calls: &BTreeMap<ItemKey, Arc<[ItemKey]>>, go_on: impl Fn()) -> Self {
        let items: Vec<&ItemKey> = calls.keys().collect();
        let number = |item: &ItemKey| items.binary_search(&item).ok();
        let numbered = calls
            .values()
            .map(|of| of.iter().filter_map(number).collect());
        let mut search = Search {
            calls: numbered.collect(),
            found: vec![None; items.len()],
            open: Vec::new(),
            rings: Vec::new(),
        };
        for item in 0..items.len() {
            if item % ASKS_AFTER == 0 {
                go_on();
            }
            if search.found[item].is_none() {
                search.go_from(item);
            }
        }
        let keys = |ring: Vec<usize>| ring.into_iter().map(|item| items[item].clone()).collect();
        let rings = search.rings.into_iter().map(|ring| CallGroup(keys(ring)));
        let rings: Vec<CallGroup> = rings.collect();
        let numbered = rings.iter().enumerate();
        let ring_of = numbered.flat_map(|(at, ring)| ring.0.iter().map(move |it| (it.clone(), at)));
        Self {
            ring_of: ring_of.collect(),
            rings,
        }
    }

    /// The rings, each after those that its declarations call, and the declarations of each sorted by their keys.
    pub fn rings(&self) -> impl Iterator<Item = &[ItemKey]> {
        self.rings.iter().map(|ring| &*ring.0)
    }

    /// The ring that `item` is in, if it's in one.
    #[must_use]
    pub fn group_of(&self, item: &ItemKey) -> Option<CallGroup> {
        Some(self.rings[*self.ring_of.get(item)?].clone())
    }
}

/// Tarjan's algorithm. The way that it's on is a list and not the program's stack, since a chain of calls can be as long
/// as the app.
struct Search {
    /// What each declaration calls, by numbers.
    calls: Vec<Vec<usize>>,
    /// Each declaration that it has got to, by its number.
    found: Vec<Option<Found>>,
    /// The declarations whose ring isn't known yet, in the order in which it got to them.
    open: Vec<usize>,
    rings: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, Copy)]
struct Found {
    /// Its place in `open` when it was found.
    at: usize,
    /// The first place in `open` that its calls get back to.
    back_to: usize,
    is_open: bool,
}

impl Search {
    fn go_from(&mut self, start: usize) {
        // Each declaration on the way, with how many of its calls have been followed.
        let mut way = vec![(start, 0)];
        self.enter(start);
        while let Some((item, followed)) = way.last_mut() {
            let item = *item;
            if let Some(&callee) = self.calls[item].get(*followed) {
                *followed += 1;
                match self.found[callee] {
                    None => {
                        self.enter(callee);
                        way.push((callee, 0));
                    }
                    Some(known) if known.is_open => self.gets_back(item, known.at),
                    Some(_) => {}
                }
                continue;
            }
            way.pop();
            let Some(done) = self.found[item] else {
                continue;
            };
            if done.back_to == done.at {
                self.close(item, done.at);
            } else if let Some(&(caller, _)) = way.last() {
                self.gets_back(caller, done.back_to);
            }
        }
    }

    fn enter(&mut self, item: usize) {
        let at = self.open.len();
        self.found[item] = Some(Found {
            at,
            back_to: at,
            is_open: true,
        });
        self.open.push(item);
    }

    fn gets_back(&mut self, item: usize, to: usize) {
        if let Some(found) = &mut self.found[item] {
            found.back_to = found.back_to.min(to);
        }
    }

    /// Takes the group that starts with `first` out of what's open, and keeps it if it's a ring.
    fn close(&mut self, first: usize, at: usize) {
        let mut group = self.open.split_off(at);
        for &item in &group {
            if let Some(found) = &mut self.found[item] {
                found.is_open = false;
            }
        }
        if group.len() > 1 || self.calls[first].contains(&first) {
            group.sort_unstable();
            self.rings.push(group);
        }
    }
}
