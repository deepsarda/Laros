//! The places of a matched value, and what the arms name at each (Language specification →
//! Patterns → Name every case).

use std::collections::BTreeMap;

use super::values::{CaseValues, Shape, Values};

/// The places of the matched value that arms look at. The first is the value itself.
pub(super) struct Places<'a> {
    pub(super) types: &'a [Values],
    pub(super) all: Vec<Place>,
}

pub(super) struct Place {
    pub(super) ty: usize,
    /// The place it's in, and which field of which case it is there.
    pub(super) parent: Option<(usize, usize, usize)>,
    /// The places in it that were asked for, by case and field.
    pub(super) inner: BTreeMap<(usize, usize), usize>,
    /// The cases that an arm names here, whether or not the arm can match.
    named: Vec<bool>,
}

impl<'a> Places<'a> {
    pub(super) fn new(types: &'a [Values], matched: usize) -> Self {
        let mut places = Self {
            types,
            all: Vec::new(),
        };
        places.add(matched, None);
        places
    }

    fn add(&mut self, ty: usize, parent: Option<(usize, usize, usize)>) -> usize {
        let named = vec![false; self.cases_of(ty).len()];
        self.all.push(Place {
            ty,
            parent,
            inner: BTreeMap::new(),
            named,
        });
        self.all.len() - 1
    }

    /// The cases of the values at `place`.
    pub(super) fn cases(&self, place: usize) -> &'a [CaseValues] {
        self.cases_of(self.all[place].ty)
    }

    fn cases_of(&self, ty: usize) -> &'a [CaseValues] {
        match &self.types[ty] {
            Values::Endless => &[],
            Values::Cases { cases, .. } => cases,
        }
    }

    /// The place of the field `field` of the case `case` at `place`.
    pub(super) fn inner(&mut self, place: usize, case: usize, field: usize) -> usize {
        if let Some(&inner) = self.all[place].inner.get(&(case, field)) {
            return inner;
        }
        let ty = self.cases(place)[case].fields[field];
        let inner = self.add(ty, Some((place, case, field)));
        self.all[place].inner.insert((case, field), inner);
        inner
    }

    pub(super) fn note_named(&mut self, place: usize, shape: &Shape) {
        laros_base::maybe_grow(|| match shape {
            Shape::Any | Shape::One(_) => {}
            Shape::Or(sides) => {
                for side in sides {
                    self.note_named(place, side);
                }
            }
            Shape::Case { case, fields } => {
                self.all[place].named[*case] = true;
                for (field, shape) in fields.iter().enumerate() {
                    if *shape == Shape::Any {
                        continue;
                    }
                    let inner = self.inner(place, *case, field);
                    self.note_named(inner, shape);
                }
            }
        });
    }

    /// The places where an arm names a case and none names some other one that exists.
    pub(super) fn unnamed(&self) -> Vec<Unnamed> {
        let mut unnamed = Vec::new();
        for (index, place) in self.all.iter().enumerate() {
            let name_all = matches!(&self.types[place.ty], Values::Cases { name_all: true, .. });
            if !name_all || !place.named.contains(&true) {
                continue;
            }
            let cases: Vec<bool> = self
                .cases_of(place.ty)
                .iter()
                .zip(&place.named)
                .map(|(case, named)| case.exists && !named)
                .collect();
            if cases.contains(&true) {
                unnamed.push(Unnamed {
                    place: index,
                    cases,
                });
            }
        }
        unnamed
    }

    /// The way to `place` from the matched value.
    pub(super) fn way(&self, mut place: usize) -> Vec<(usize, usize)> {
        let mut way = Vec::new();
        while let Some((parent, case, field)) = self.all[place].parent {
            way.push((case, field));
            place = parent;
        }
        way.reverse();
        way
    }
}

/// The cases at a place that no arm names, by their index.
pub(super) struct Unnamed {
    pub(super) place: usize,
    pub(super) cases: Vec<bool>,
}
