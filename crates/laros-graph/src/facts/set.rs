//! The set that every fact is: sorted, so two that hold the same are equal, whatever came first.

use laros_base::ItemKey;

/// One member of a fact's value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Elem<E> {
    Own(E),
    /// What the caller's argument brings here. A call puts that in its place.
    Slot(Slot),
}

/// A hole in what a body does, for the code that its caller passes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    /// The function that's passed as this parameter.
    Callback(u32),
    /// A method that a type parameter's constraint promises. `constraint` counts the `where`s of the functions around
    /// the call, the outermost's first.
    Method { constraint: usize, method: ItemKey },
    /// The markup that's passed as this parameter.
    Markup(u32),
}

/// A set of elements. Each one also says whether it came only through code whose type isn't known: an error about it
/// may then only follow from another one, so nobody hears of it (Compiler → 13. The fact engine → The `Unknown` bit).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ElemSet<E> {
    /// Sorted by the element, and each one once.
    elems: Box<[(Elem<E>, bool)]>,
}

impl<E> Default for ElemSet<E> {
    fn default() -> Self {
        let elems = Box::default();
        Self { elems }
    }
}

impl<E: Ord> ElemSet<E> {
    /// The set of `elem` alone, from code whose type is known.
    #[must_use]
    pub fn of(elem: E) -> Self {
        Self::from_iter([(Elem::Own(elem), false)])
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.elems.is_empty()
    }

    /// Each element with its bit, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&Elem<E>, bool)> {
        self.elems.iter().map(|(elem, bit)| (elem, *bit))
    }

    /// Whether `elem` came only through code whose type isn't known. `None` if it isn't in here.
    #[must_use]
    pub fn via_unknown(&self, elem: &Elem<E>) -> Option<bool> {
        let at = self.elems.binary_search_by(|(it, _)| it.cmp(elem)).ok()?;
        Some(self.elems[at].1)
    }

    /// Adds what `other` holds, and says whether that changed anything. An element that either of them has from known
    /// code is from known code.
    pub fn join(&mut self, other: &Self) -> bool
    where
        E: Clone,
    {
        let is_new = |(elem, bit): &(Elem<E>, bool)| match self.via_unknown(elem) {
            Some(known_bit) => known_bit && !bit,
            None => true,
        };
        if !other.elems.iter().any(is_new) {
            return false;
        }
        *self = self.elems.iter().chain(&other.elems).cloned().collect();
        true
    }

    /// The set of what `change` makes of each element. What a slot stands for stays.
    #[must_use]
    pub fn map(&self, change: impl Fn(&E) -> E) -> Self {
        let elems = self.elems.iter().map(|(elem, bit)| match elem {
            Elem::Own(elem) => (Elem::Own(change(elem)), *bit),
            Elem::Slot(slot) => (Elem::Slot(slot.clone()), *bit),
        });
        elems.collect()
    }

    /// The same elements as they leave code whose type isn't known.
    #[must_use]
    pub fn through_unknown(self) -> Self {
        let elems = self.elems.into_iter();
        let elems = elems.map(|(elem, _)| (elem, true)).collect();
        Self { elems }
    }
}

impl<E: Ord> FromIterator<(Elem<E>, bool)> for ElemSet<E> {
    fn from_iter<I: IntoIterator<Item = (Elem<E>, bool)>>(elems: I) -> Self {
        let mut elems: Vec<_> = elems.into_iter().collect();
        // Of two that are the same, the one from known code comes first, and stays.
        elems.sort();
        elems.dedup_by(|later, first| later.0 == first.0);
        let elems = elems.into_boxed_slice();
        Self { elems }
    }
}
