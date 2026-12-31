//! Which cases of a value are left where a test has ruled others out (Language specification → Expressions → is,
//! rule 4). `null` is a case of a `T?`.

use std::collections::BTreeMap;

use crate::cases::{Union, Way, way_to};
use crate::decl::DeclDb;
use crate::fits::{apply_pii, peel_pii, without_label};
use crate::ty::Ty;

/// `null` and a value, the cases of a `T?`, in the order that a message lists them in.
pub(crate) const NULL: usize = 0;
pub(crate) const VALUE: usize = 1;

/// Which cases of a type are left, by their place in the declaration of the union. Of a `T?`, 0 is `null`, and 1 is the
/// value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum CasesLeft {
    #[default]
    All,
    /// Only these, each with what's left inside of it. In an `Actor` without the `User` of its `Account`, that's an
    /// `Account` with only its `Admin`, and a `Guest`.
    Only(BTreeMap<usize, Self>),
}

impl CasesLeft {
    /// Only the case at the end of `way`, with what's `left` of it.
    fn only_at(way: &[usize], left: Self) -> Self {
        let from_inside = way.iter().rev();
        from_inside.fold(left, |left, &case| {
            Self::Only(BTreeMap::from([(case, left)]))
        })
    }

    /// The `cases` that are left of a `ty`.
    fn of(db: &dyn DeclDb, ty: &Ty, cases: BTreeMap<usize, Self>) -> Self {
        let are_whole = cases.values().all(|left| *left == Self::All);
        if are_whole && count(db, ty) == Some(cases.len()) {
            Self::All
        } else {
            Self::Only(cases)
        }
    }

    /// What's left of the case at the end of `way`. `None` where it's ruled out.
    pub(crate) fn at(&self, way: &[usize]) -> Option<&Self> {
        if let (Self::Only(cases), [case, way @ ..]) = (self, way) {
            cases.get(case)?.at(way)
        } else {
            Some(self)
        }
    }

    /// What's left inside of `case`. Where that one is ruled out, code that asks for it again gets all of it.
    pub(crate) fn inside(&self, case: usize) -> Self {
        self.at(&[case]).cloned().unwrap_or_default()
    }

    /// What's left of the value that stands behind the `?` of a `ty`, if it has one.
    pub(super) fn behind_null(&self, ty: &Ty) -> Self {
        if matches!(ty, Ty::Nullable(_)) {
            self.inside(VALUE)
        } else {
            self.clone()
        }
    }

    /// The case that's left, if it's only one.
    pub(crate) fn only(&self) -> Option<usize> {
        if let Self::Only(cases) = self {
            let mut cases = cases.keys().copied();
            cases.next().filter(|_| cases.next().is_none())
        } else {
            None
        }
    }

    /// What's left of a `ty` without the case at the end of `way`. `None` where that's nothing. Where an error took
    /// a case out of a declaration, nobody knows what's left of it, so it stays as it was.
    pub(super) fn without(&self, db: &dyn DeclDb, ty: &Ty, way: &[usize]) -> Option<Self> {
        let (case, way) = way.split_first()?;
        let Some(count) = count(db, ty) else {
            return Some(self.clone());
        };
        let mut cases = match self {
            Self::All => (0..count).map(|case| (case, Self::All)).collect(),
            Self::Only(cases) => cases.clone(),
        };
        if let Some(left) = cases.remove(case)
            && let Some(ty) = type_of_case(db, ty, *case)
            && let Some(left) = left.without(db, &ty, way)
        {
            cases.insert(*case, left);
        }
        (!cases.is_empty()).then(|| Self::of(db, ty, cases))
    }

    /// What's left of a `ty` that has what's left in one of the two.
    fn or(self, other: Self, db: &dyn DeclDb, ty: &Ty) -> Self {
        let (Self::Only(mut cases), Self::Only(others)) = (self, other) else {
            return Self::All;
        };
        for (case, other) in others {
            let left = match cases.remove(&case).zip(type_of_case(db, ty, case)) {
                Some((left, ty)) => left.or(other, db, &ty),
                None => other,
            };
            cases.insert(case, left);
        }
        Self::of(db, ty, cases)
    }
}

/// How many cases a `ty` has. `None` where it has none, or where an error took one out of the declaration.
fn count(db: &dyn DeclDb, ty: &Ty) -> Option<usize> {
    if matches!(ty, Ty::Nullable(_)) {
        return Some(2);
    }
    let union = Union::of(db, peel_pii(ty).0).filter(|union| !union.has_lost_case())?;
    Some(union.len())
}

/// The type that the `case` of a `ty` has of its own. A `null` has none, and neither has a new case.
fn type_of_case(db: &dyn DeclDb, ty: &Ty, case: usize) -> Option<Ty> {
    if let Ty::Nullable(value) = ty {
        return (case == VALUE).then(|| value.as_ref().clone());
    }
    Union::of(db, peel_pii(ty).0)?.case(case)?.member
}

/// The way from a `whole` to its member `ty`.
pub(super) fn way_into(db: &dyn DeclDb, whole: &Ty, ty: &Ty) -> Option<Vec<usize>> {
    if let Way::Of(path) = way_to(db, whole, ty) {
        Some(path.into_iter().map(|(_, case)| case).collect())
    } else {
        None
    }
}

/// What tests say a value is: a type, and which cases of it are left. One that's left alone and has a type of its own is
/// that type, with all of its cases. A `null` beside it only adds the `?`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Narrowed {
    pub ty: Ty,
    pub left: CasesLeft,
}

impl Narrowed {
    /// A place that nothing is known about.
    pub(super) const UNKNOWN: Self = Self::to(Ty::Unknown);

    /// Any value of the type `ty`.
    pub(super) const fn to(ty: Ty) -> Self {
        let left = CasesLeft::All;
        Self { ty, left }
    }

    /// The same value where a test finds that it's the caller's own: `user` behind `user == Viewer.userId`.
    pub(super) fn owned(self) -> Self {
        let ty = Ty::owned(self.ty);
        Self { ty, ..self }
    }

    fn new(db: &dyn DeclDb, ty: &Ty, left: CasesLeft) -> Self {
        let (ty, is_labeled) = without_label(ty);
        let only = left.only();
        let own = only.and_then(|case| Some((case, type_of_case(db, &ty, case)?)));
        let Self { ty, left } = if let Some((case, own)) = own {
            Self::new(db, &own, left.inside(case))
        } else if let (Ty::Nullable(value), None) = (&ty, only) {
            let value = Self::new(db, value, left.inside(VALUE));
            let ty = Ty::nullable(value.ty);
            let cases = BTreeMap::from([(NULL, CasesLeft::All), (VALUE, value.left)]);
            let left = CasesLeft::of(db, &ty, cases);
            Self { ty, left }
        } else {
            Self { ty, left }
        };
        let ty = apply_pii(ty, is_labeled);
        Self { ty, left }
    }

    /// What it is where a test finds the case at the end of `way`.
    pub(super) fn with(&self, db: &dyn DeclDb, way: &[usize]) -> Self {
        let left = self.left.at(way).cloned().unwrap_or_default();
        Self::new(db, &self.ty, CasesLeft::only_at(way, left))
    }

    /// What it is where that test doesn't. `None` where it says nothing new.
    pub(super) fn without(&self, db: &dyn DeclDb, way: &[usize]) -> Option<Self> {
        let (ty, _) = without_label(&self.ty);
        let left = self.left.without(db, &ty, way)?;
        (left != self.left).then(|| Self::new(db, &self.ty, left))
    }

    /// What a value is that's one of the two, and a `whole` where no test says anything. `None` where nobody knows.
    pub(super) fn or(&self, other: &Self, db: &dyn DeclDb, whole: &Ty) -> Option<Self> {
        if self.ty.contains_unknown() || other.ty.contains_unknown() {
            return Some(Self::UNKNOWN);
        }
        let (of, _) = without_label(whole);
        let left = self.within(db, &of)?.or(other.within(db, &of)?, db, &of);
        Some(Self::new(db, whole, left))
    }

    /// What it leaves of a `whole`, which it's a part of. `None` where it's no case of it.
    fn within(&self, db: &dyn DeclDb, whole: &Ty) -> Option<CasesLeft> {
        let (ty, _) = without_label(&self.ty);
        if ty == *whole {
            return Some(self.left.clone());
        }
        let Ty::Nullable(value) = whole else {
            let way = way_into(db, whole, &ty)?;
            return Some(CasesLeft::only_at(&way, self.left.clone()));
        };
        // A class of a package that extends the one of the `value` is no case of it, so any value may be left.
        let of_the_value = |left: &CasesLeft| {
            let (ty, left) = (ty.behind_null().clone(), left.clone());
            Self { ty, left }.within(db, value).unwrap_or_default()
        };
        if !matches!(ty, Ty::Nullable(_)) {
            let left = of_the_value(&self.left);
            return Some(CasesLeft::only_at(&[VALUE], left));
        }
        let null = self.left.at(&[NULL]).map(|left| (NULL, left.clone()));
        let there = self.left.at(&[VALUE]);
        let there = there.map(|left| (VALUE, of_the_value(left)));
        let cases = null.into_iter().chain(there).collect();
        Some(CasesLeft::of(db, whole, cases))
    }
}
