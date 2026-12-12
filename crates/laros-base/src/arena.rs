//! Deterministic, position-free typed arena and index primitives for HIR and IR tables.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Index, IndexMut};

/// A typed, 32-bit index into an [`Arena<T>`].
///
/// Indices are compact (`u32`), deterministic, position-free, and implement
/// `Copy`, `Eq`, `Ord`, and `Hash` regardless of whether `T` does.
pub struct Idx<T> {
    raw: u32,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Idx<T> {
    /// Constructs an index from a raw `u32` offset.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    /// Returns the underlying `u32` offset.
    #[must_use]
    pub const fn into_raw(self) -> u32 {
        self.raw
    }
}

impl<T> Copy for Idx<T> {}

impl<T> Clone for Idx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for Idx<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T> Eq for Idx<T> {}

impl<T> PartialOrd for Idx<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Idx<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw.cmp(&other.raw)
    }
}

impl<T> Hash for Idx<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<T> fmt::Debug for Idx<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Idx({})", self.raw)
    }
}

/// Contiguous, deterministic typed arena indexed by [`Idx<T>`].
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Arena<T> {
    data: Vec<T>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    /// Creates an empty arena.
    #[must_use]
    pub const fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// Allocates `value` in the arena and returns its deterministic [`Idx<T>`].
    ///
    /// # Panics
    ///
    /// Panics if the arena exceeds `u32::MAX` entries.
    pub fn alloc(&mut self, value: T) -> Idx<T> {
        let raw = u32::try_from(self.data.len()).expect("arena capacity overflowed u32");
        self.data.push(value);
        Idx::from_raw(raw)
    }

    /// Returns the number of entries in the arena.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns `true` if the arena holds no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns a shared reference to the entry at `idx`, if in bounds.
    #[must_use]
    pub fn get(&self, idx: Idx<T>) -> Option<&T> {
        self.data.get(idx.raw as usize)
    }

    /// Returns a mutable reference to the entry at `idx`, if in bounds.
    #[must_use]
    pub fn get_mut(&mut self, idx: Idx<T>) -> Option<&mut T> {
        self.data.get_mut(idx.raw as usize)
    }

    /// Iterates over all `(Idx<T>, &T)` pairs in allocation order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (Idx<T>, &T)> + ExactSizeIterator {
        self.data.iter().enumerate().map(|(i, v)| {
            (
                Idx::from_raw(u32::try_from(i).expect("arena index fits in u32")),
                v,
            )
        })
    }
}

impl<T> Index<Idx<T>> for Arena<T> {
    type Output = T;

    fn index(&self, idx: Idx<T>) -> &Self::Output {
        &self.data[idx.raw as usize]
    }
}

impl<T> IndexMut<Idx<T>> for Arena<T> {
    fn index_mut(&mut self, idx: Idx<T>) -> &mut Self::Output {
        &mut self.data[idx.raw as usize]
    }
}

impl<T: fmt::Debug> fmt::Debug for Arena<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_index_iter_and_equality_are_deterministic() {
        let mut a = Arena::new();
        assert!(a.is_empty());
        assert_eq!(a.len(), 0);

        let i0 = a.alloc("first");
        let i1 = a.alloc("second");
        assert_eq!(i0.into_raw(), 0);
        assert_eq!(i1.into_raw(), 1);
        assert!(i0 < i1);
        assert_eq!(a[i0], "first");
        assert_eq!(a[i1], "second");
        assert_eq!(a.get(Idx::from_raw(2)), None);

        *a.get_mut(i1).unwrap() = "updated";
        assert_eq!(a.get_mut(Idx::from_raw(99)), None);
        a[i0] = "renamed";
        assert_eq!(a[i0], "renamed");

        let collected: Vec<(u32, &str)> = a.iter().map(|(id, v)| (id.into_raw(), *v)).collect();
        assert_eq!(collected, vec![(0, "renamed"), (1, "updated")]);

        let reversed: Vec<(u32, &str)> =
            a.iter().rev().map(|(id, v)| (id.into_raw(), *v)).collect();
        assert_eq!(reversed, vec![(1, "updated"), (0, "renamed")]);
        assert_eq!(a.iter().len(), 2);

        let mut b: Arena<&str> = Arena::default();
        b.alloc("renamed");
        b.alloc("updated");
        assert_eq!(a, b);
        assert_eq!(format!("{i0:?}"), "Idx(0)");
        assert_eq!(
            format!("{a:?}"),
            r#"{Idx(0): "renamed", Idx(1): "updated"}"#
        );
    }
}
