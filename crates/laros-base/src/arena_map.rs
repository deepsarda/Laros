//! [`ArenaMap`]: a value for some of an arena's indices, stored densely by index.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::Index;

use crate::arena::Idx;

/// A map from some indices of one arena to values, held in a vector by index: a lookup is one
/// array access, and iteration is in index order, so it's deterministic.
pub struct ArenaMap<K, V> {
    slots: Vec<Option<V>>,
    len: usize,
    _key: PhantomData<fn() -> K>,
}

impl<K, V> Default for ArenaMap<K, V> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            len: 0,
            _key: PhantomData,
        }
    }
}

impl<T, V> ArenaMap<Idx<T>, V> {
    /// An empty map.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value of `idx`, returning the value it replaces.
    pub fn insert(&mut self, idx: Idx<T>, value: V) -> Option<V> {
        let slot = idx.into_raw() as usize;
        if slot >= self.slots.len() {
            self.slots.resize_with(slot + 1, || None);
        }
        let previous = self.slots[slot].replace(value);
        if previous.is_none() {
            self.len += 1;
        }
        previous
    }

    /// The value of `idx`, if it has one.
    #[must_use]
    pub fn get(&self, idx: Idx<T>) -> Option<&V> {
        self.slots.get(idx.into_raw() as usize)?.as_ref()
    }

    /// The value of `idx`, if it has one, to change.
    pub fn get_mut(&mut self, idx: Idx<T>) -> Option<&mut V> {
        self.slots.get_mut(idx.into_raw() as usize)?.as_mut()
    }

    /// Whether `idx` has a value.
    #[must_use]
    pub fn contains(&self, idx: Idx<T>) -> bool {
        self.get(idx).is_some()
    }

    /// How many indices have a value.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether no index has a value.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Every index with its value, in index order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (Idx<T>, &V)> {
        self.slots.iter().enumerate().filter_map(|(slot, value)| {
            let raw = u32::try_from(slot).expect("arena index fits in u32");
            value.as_ref().map(|value| (Idx::from_raw(raw), value))
        })
    }

    /// Every value, in index order.
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.slots.iter().filter_map(Option::as_ref)
    }

    /// Every value, in index order, to change.
    pub fn values_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut V> {
        self.slots.iter_mut().filter_map(Option::as_mut)
    }
}

impl<T, V> Index<Idx<T>> for ArenaMap<Idx<T>, V> {
    type Output = V;

    fn index(&self, idx: Idx<T>) -> &V {
        self.get(idx).expect("the index has a value in this map")
    }
}

impl<T, V> FromIterator<(Idx<T>, V)> for ArenaMap<Idx<T>, V> {
    fn from_iter<I: IntoIterator<Item = (Idx<T>, V)>>(iter: I) -> Self {
        let mut map = Self::new();
        map.extend(iter);
        map
    }
}

impl<T, V> Extend<(Idx<T>, V)> for ArenaMap<Idx<T>, V> {
    fn extend<I: IntoIterator<Item = (Idx<T>, V)>>(&mut self, iter: I) {
        for (idx, value) in iter {
            self.insert(idx, value);
        }
    }
}

impl<T, V: Clone> Clone for ArenaMap<Idx<T>, V> {
    fn clone(&self) -> Self {
        Self {
            slots: self.slots.clone(),
            len: self.len,
            _key: PhantomData,
        }
    }
}

/// Two maps are equal when they give the same indices the same values, however much room
/// each holds.
impl<T, V: PartialEq> PartialEq for ArenaMap<Idx<T>, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<T, V: Eq> Eq for ArenaMap<Idx<T>, V> {}

impl<T, V: Hash> Hash for ArenaMap<Idx<T>, V> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len.hash(state);
        for (idx, value) in self.iter() {
            idx.hash(state);
            value.hash(state);
        }
    }
}

impl<T, V: fmt::Debug> fmt::Debug for ArenaMap<Idx<T>, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_get_iterate_in_index_order_and_compare_by_entries() {
        let mut map: ArenaMap<Idx<()>, &str> = ArenaMap::new();
        assert!(map.is_empty());
        assert_eq!(map.insert(Idx::from_raw(3), "three"), None);
        assert_eq!(map.insert(Idx::from_raw(1), "one"), None);
        assert_eq!(map.insert(Idx::from_raw(3), "THREE"), Some("three"));
        assert_eq!(map.len(), 2);
        assert_eq!(map.get(Idx::from_raw(1)), Some(&"one"));
        assert_eq!(map.get(Idx::from_raw(2)), None);
        assert_eq!(map.get(Idx::from_raw(9)), None);
        assert_eq!(
            map.iter().collect::<Vec<_>>(),
            vec![(Idx::from_raw(1), &"one"), (Idx::from_raw(3), &"THREE")]
        );
        let same: ArenaMap<Idx<()>, &str> =
            [(Idx::from_raw(3), "THREE"), (Idx::from_raw(1), "one")]
                .into_iter()
                .collect();
        assert_eq!(map, same);
        assert_eq!(format!("{map:?}"), "{Idx(1): \"one\", Idx(3): \"THREE\"}");
    }
}
