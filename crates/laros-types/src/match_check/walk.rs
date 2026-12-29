//! Which values the arms of a `match` take, leave out and catch, worked out on plain data: types
//! and patterns are numbers and lists here, so it needs no program.
//!
//! The arms are the rows of a table, and its columns are the places of the value that are still to
//! be looked at. Each step splits the values by what stands at one place: the rows go into one
//! table for each case that a row names there, and the cases that none names go on together. So
//! every value ends in one table, where
//!
//! - no row is left: no arm takes it, or
//! - the first row takes whatever comes: its arm takes it.
//!
//! An arm that takes no value can never match. A row is looked at only where it still can match,
//! so the time goes with the number of arms, and not with arms times cases. Only `|`s and
//! wildcards side by side in several fields can multiply it, which is what the limit is for.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::places::{Places, Unnamed};
use super::values::{CaseValues, Caught, Coverage, Shape, Value, Values};

/// How many rows may be looked at before a `match` counts as too complex.
pub const STEPS: usize = 1_000_000;

/// The check took more than its limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooComplex;

/// Checks `arms` against a value of the type `matched`, in at most `steps` steps. There has to be such a
/// value: where the type has none, no `match` on it ever runs.
pub fn cover(
    types: &[Values],
    matched: usize,
    arms: &[Shape],
    steps: usize,
) -> Result<Coverage, TooComplex> {
    let mut places = Places::new(types, matched);
    for arm in arms {
        places.note_named(0, arm);
    }
    let unnamed = places.unnamed();
    let mut walk = Walk {
        choices: vec![Choice::Open; places.all.len()],
        places,
        unnamed,
        takes: vec![false; arms.len()],
        coverage: Coverage::default(),
        steps,
    };
    let rows = arms.iter().enumerate().map(|(arm, shape)| Row {
        arm,
        cells: vec![shape],
    });
    walk.split(&[0], rows.collect())?;

    let mut coverage = walk.coverage;
    coverage.left_out.sort();
    coverage.never_match = (0..arms.len()).filter(|&arm| !walk.takes[arm]).collect();
    for caught in coverage.caught.values_mut() {
        caught.sort_by(|a, b| in_order_of_cases(a).cmp(in_order_of_cases(b)));
        caught.dedup();
    }
    Ok(coverage)
}

/// What's known of the value at a place, in the table that the walk is at.
#[derive(Clone)]
enum Choice {
    Open,
    Case(usize),
    /// One of the cases that no row names.
    OneOf(Rc<[usize]>),
    One(u32),
    AllBut(Rc<[u32]>),
}

impl Choice {
    fn may_be(&self, case: usize) -> bool {
        match self {
            Self::Open => true,
            Self::Case(chosen) => *chosen == case,
            Self::OneOf(cases) => cases.binary_search(&case).is_ok(),
            Self::One(_) | Self::AllBut(_) => false,
        }
    }
}

/// An arm, or one side of a `|` in it: what it takes at each place that's still to be looked at.
#[derive(Clone)]
struct Row<'s> {
    arm: usize,
    cells: Vec<&'s Shape>,
}

impl<'s> Row<'s> {
    /// The row once `column` is looked at: the places inside stand where it stood.
    fn with(&self, column: usize, inside: impl IntoIterator<Item = &'s Shape>) -> Self {
        let mut cells = self.cells[..column].to_vec();
        cells.extend(inside);
        cells.extend_from_slice(&self.cells[column + 1..]);
        Self {
            arm: self.arm,
            cells,
        }
    }
}

/// The rows that go on for each thing that a row names at a place, and those for the rest.
struct Split<K, R> {
    named: BTreeMap<K, Vec<R>>,
    rest: Vec<R>,
}

struct Walk<'a> {
    places: Places<'a>,
    choices: Vec<Choice>,
    unnamed: Vec<Unnamed>,
    /// Which arms take a value.
    takes: Vec<bool>,
    coverage: Coverage,
    steps: usize,
}

impl<'a> Walk<'a> {
    fn step(&mut self, steps: usize) -> Result<(), TooComplex> {
        self.steps = self.steps.checked_sub(steps).ok_or(TooComplex)?;
        Ok(())
    }

    /// Goes on with the values that `rows` are for. `columns` are the places that a cell of each stands for.
    fn split(&mut self, columns: &[usize], rows: Vec<Row<'_>>) -> Result<(), TooComplex> {
        self.step(rows.len() + 1)?;
        let Some(first) = rows.first() else {
            return self.leave_out();
        };
        let Some(column) = first.cells.iter().position(|cell| **cell != Shape::Any) else {
            let arm = first.arm;
            return self.take(arm);
        };
        let place = columns[column];
        laros_base::maybe_grow(|| match &self.places.types[self.places.all[place].ty] {
            Values::Endless => self.split_by_value(columns, column, &rows),
            Values::Cases { cases, .. } => self.split_by_case(columns, column, &rows, cases),
        })
    }

    fn split_by_value(
        &mut self,
        columns: &[usize],
        column: usize,
        rows: &[Row<'_>],
    ) -> Result<(), TooComplex> {
        let split = self.divide(rows, column, |shape| match shape {
            Shape::One(value) => Some(*value),
            Shape::Any | Shape::Case { .. } | Shape::Or(_) => None,
        })?;
        let place = columns[column];
        let columns = without(columns, column, &[]);
        let named: Rc<[u32]> = split.named.keys().copied().collect();
        for (value, rows) in split.named {
            self.choices[place] = Choice::One(value);
            let rows = rows.iter().map(|(row, _)| row.with(column, []));
            self.split(&columns, rows.collect())?;
        }
        self.choices[place] = Choice::AllBut(named);
        let rows = split.rest.iter().map(|(row, _)| row.with(column, []));
        self.split(&columns, rows.collect())?;
        self.choices[place] = Choice::Open;
        Ok(())
    }

    fn split_by_case(
        &mut self,
        columns: &[usize],
        column: usize,
        rows: &[Row<'_>],
        cases: &[CaseValues],
    ) -> Result<(), TooComplex> {
        let split = self.divide(rows, column, |shape| match shape {
            Shape::Case { case, .. } => Some(*case),
            Shape::Any | Shape::One(_) | Shape::Or(_) => None,
        })?;
        let place = columns[column];
        let rest: Rc<[usize]> = (0..cases.len())
            .filter(|case| cases[*case].exists && !split.named.contains_key(case))
            .collect();
        for (case, rows) in split.named {
            if !cases[case].exists {
                continue;
            }
            self.choices[place] = Choice::Case(case);
            // A field that every row leaves alone needs no column.
            let looked_at: Vec<usize> = (0..cases[case].fields.len())
                .filter(|&field| {
                    rows.iter()
                        .any(|(_, shape)| *field_of(shape, field) != Shape::Any)
                })
                .collect();
            let inner: Vec<usize> = looked_at
                .iter()
                .map(|&field| self.places.inner(place, case, field))
                .collect();
            self.choices.resize(self.places.all.len(), Choice::Open);
            let rows = rows.iter().map(|(row, shape)| {
                row.with(
                    column,
                    looked_at.iter().map(|&field| field_of(shape, field)),
                )
            });
            self.split(&without(columns, column, &inner), rows.collect())?;
        }
        if !rest.is_empty() {
            self.choices[place] = Choice::OneOf(rest);
            let rows = split.rest.iter().map(|(row, _)| row.with(column, []));
            self.split(&without(columns, column, &[]), rows.collect())?;
        }
        self.choices[place] = Choice::Open;
        Ok(())
    }

    /// Puts each row where it can still match, by what `key` finds in its cell of `column`. A row that takes
    /// whatever comes goes everywhere, and no row after one that takes every value can match.
    fn divide<'r, 's, K: Ord>(
        &mut self,
        rows: &'r [Row<'s>],
        column: usize,
        key: impl Fn(&Shape) -> Option<K>,
    ) -> Result<Split<K, (&'r Row<'s>, &'s Shape)>, TooComplex> {
        let mut split = Split {
            named: BTreeMap::new(),
            rest: Vec::new(),
        };
        let mut sides = Vec::new();
        for row in rows {
            sides.push(row.cells[column]);
            while let Some(shape) = sides.pop() {
                if let Shape::Or(inner) = shape {
                    sides.extend(inner.iter().rev());
                    self.step(inner.len())?;
                } else if let Some(key) = key(shape) {
                    let before = &split.rest;
                    let rows = split.named.entry(key).or_insert_with(|| before.clone());
                    rows.push((row, shape));
                } else {
                    self.step(split.named.len())?;
                    for rows in split.named.values_mut() {
                        rows.push((row, shape));
                    }
                    split.rest.push((row, shape));
                    let takes_the_rest =
                        |(at, cell): (usize, &&Shape)| at == column || **cell == Shape::Any;
                    if row.cells.iter().enumerate().all(takes_the_rest) {
                        return Ok(split);
                    }
                }
            }
        }
        Ok(split)
    }

    /// The arm `arm` takes the values that the choices stand for.
    fn take(&mut self, arm: usize) -> Result<(), TooComplex> {
        self.takes[arm] = true;
        for index in 0..self.unnamed.len() {
            self.step(1)?;
            let Unnamed { place, cases } = &self.unnamed[index];
            if !self.is_possible(*place) {
                continue;
            }
            let caught: Vec<usize> = match &self.choices[*place] {
                Choice::Case(case) => Vec::from_iter(cases[*case].then_some(*case)),
                Choice::OneOf(rest) => rest.iter().copied().filter(|&case| cases[case]).collect(),
                Choice::Open => (0..cases.len()).filter(|&case| cases[case]).collect(),
                Choice::One(_) | Choice::AllBut(_) => Vec::new(),
            };
            if caught.is_empty() {
                continue;
            }
            let way = self.places.way(*place);
            self.step(caught.len())?;
            let all = self.coverage.caught.entry(arm).or_default();
            all.extend(caught.into_iter().map(|case| Caught {
                way: way.clone(),
                case,
            }));
        }
        Ok(())
    }

    /// Whether some of the values that the choices stand for have the place `place`.
    fn is_possible(&self, mut place: usize) -> bool {
        while let Some((parent, case, _)) = self.places.all[place].parent {
            let exists = self.places.cases(parent)[case].exists;
            if !exists || !self.choices[parent].may_be(case) {
                return false;
            }
            place = parent;
        }
        true
    }

    /// No arm takes the values that the choices stand for.
    fn leave_out(&mut self) -> Result<(), TooComplex> {
        let values = self.values_at(0)?;
        self.coverage.left_out.extend(values);
        Ok(())
    }

    /// The values that the choices at `place` and inside it stand for.
    fn values_at(&mut self, place: usize) -> Result<Vec<Value>, TooComplex> {
        let case = match &self.choices[place] {
            Choice::Open => return Ok(vec![Value::Any]),
            Choice::One(value) => return Ok(vec![Value::One(*value)]),
            Choice::AllBut(named) => return Ok(vec![Value::AllBut(named.clone())]),
            Choice::OneOf(cases) => {
                let cases = cases.clone();
                self.step(cases.len())?;
                let fields = |case: usize| self.places.cases(place)[case].fields.len();
                let whole = cases.iter().map(|&case| Value::Case {
                    case,
                    fields: vec![Value::Any; fields(case)],
                });
                return Ok(whole.collect());
            }
            Choice::Case(case) => *case,
        };
        let mut all: Vec<Vec<Value>> = vec![Vec::new()];
        let count = self.places.cases(place)[case].fields.len();
        for field in 0..count {
            let inner = self.places.all[place].inner.get(&(case, field)).copied();
            let values = match inner {
                Some(inner) => laros_base::maybe_grow(|| self.values_at(inner))?,
                None => vec![Value::Any],
            };
            self.step(all.len() * values.len())?;
            all = all
                .iter()
                .flat_map(|before| {
                    values.iter().map(move |value| {
                        let mut fields = before.clone();
                        fields.push(value.clone());
                        fields
                    })
                })
                .collect();
        }
        let whole = all.into_iter().map(|fields| Value::Case { case, fields });
        Ok(whole.collect())
    }
}

/// What sorts `caught` by the first case on its way that differs, so that what's in a union's first case
/// comes in front of its second.
fn in_order_of_cases(caught: &Caught) -> impl Iterator<Item = usize> + '_ {
    let way = caught.way.iter().flat_map(|&(case, field)| [case, field]);
    way.chain([caught.case])
}

/// `columns` with those inside `column` in its place.
fn without(columns: &[usize], column: usize, inside: &[usize]) -> Vec<usize> {
    [&columns[..column], inside, &columns[column + 1..]].concat()
}

/// What the shape of a case takes in one of its fields.
fn field_of(shape: &Shape, field: usize) -> &Shape {
    match shape {
        Shape::Case { fields, .. } => fields.get(field).unwrap_or(&Shape::Any),
        Shape::Any | Shape::One(_) | Shape::Or(_) => &Shape::Any,
    }
}
