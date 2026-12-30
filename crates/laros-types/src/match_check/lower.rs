//! A `match` of a program as the plain data that the walk reads: each type with its cases, and
//! each pattern with what it takes.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_hir::{Body, DurationUnit, Literal, NumberBits, Pat, PatId, SizeUnit};

use crate::cases::{CasePath, Union};
use crate::decl::{DeclDb, can_have_a_value};
use crate::infer::BodyTypes;
use crate::ty::{Prim, Ty};

use super::values::{CaseValues, Shape, Values};

/// `null` and a value, the cases of a nullable, in the order that a message lists them in.
pub(super) const NULL: usize = 0;
pub(super) const VALUE: usize = 1;

/// What a type is to a pattern.
#[derive(Debug, Clone)]
pub(super) enum Kind {
    /// No pattern looked inside a value of it yet.
    Unread,
    Endless,
    /// `true` and `false`.
    Boolean,
    /// `null`, and a value of this type.
    Nullable(usize),
    Union(Union),
}

pub(super) struct Lowering<'a> {
    pub(super) db: &'a dyn DeclDb,
    pub(super) body: &'a Body,
    inferred: &'a BodyTypes,
    /// What the walk reads: the values of each type, by its number.
    pub(super) values: Vec<Values>,
    /// The type of each number, without its label, and what it is.
    types: Vec<(Ty, Kind)>,
    numbers: BTreeMap<Ty, usize>,
    literals: BTreeMap<LiteralValue<'a>, u32>,
    /// The name that's read as a `null` ([`shape_with_null`](Self::shape_with_null)).
    as_null: Option<&'a Name>,
}

/// A literal by its value, so that `60s` and `1m` are one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum LiteralValue<'a> {
    Number(u64),
    Text(&'a str),
}

impl<'a> Lowering<'a> {
    pub(super) fn new(db: &'a dyn DeclDb, body: &'a Body, inferred: &'a BodyTypes) -> Self {
        Self {
            db,
            body,
            inferred,
            values: Vec::new(),
            types: Vec::new(),
            numbers: BTreeMap::new(),
            literals: BTreeMap::new(),
            as_null: None,
        }
    }

    /// The number of `ty`. A label and an owner change nothing about its values.
    pub(super) fn number(&mut self, ty: &Ty) -> usize {
        let ty = without_label(ty);
        if let Some(&number) = self.numbers.get(ty) {
            return number;
        }
        let number = self.types.len();
        self.types.push((ty.clone(), Kind::Unread));
        self.values.push(Values::Endless);
        self.numbers.insert(ty.clone(), number);
        number
    }

    pub(super) fn ty(&self, number: usize) -> &Ty {
        &self.types[number].0
    }

    pub(super) fn kind(&self, number: usize) -> &Kind {
        &self.types[number].1
    }

    /// Finds the cases of the type `number`. `None` when they aren't all known: an error took one out
    /// of the union, or the type is unknown or a package's.
    pub(super) fn read(&mut self, number: usize) -> Option<()> {
        if !matches!(self.types[number].1, Kind::Unread) {
            return Some(());
        }
        let ty = self.types[number].0.clone();
        let (kind, values) = match &ty {
            Ty::Unknown | Ty::Var(_) | Ty::JsValue | Ty::CatchErr(_) => {
                return None;
            }
            Ty::Nullable(inner) => {
                let value = self.number(inner);
                let cases = vec![Vec::new(), vec![(value, inner.as_ref().clone())]];
                (Kind::Nullable(value), self.cases(cases, false))
            }
            Ty::Prim(Prim::Boolean) => {
                let cases = vec![Vec::new(), Vec::new()];
                (Kind::Boolean, self.cases(cases, false))
            }
            Ty::Adt(_) => match Union::of(self.db, &ty) {
                Some(union) if union.has_lost_case() => return None,
                Some(union) => {
                    let mut cases = Vec::with_capacity(union.len());
                    for case in union.cases() {
                        let fields = case.fields.into_iter();
                        cases.push(fields.map(|(_, ty)| (self.number(&ty), ty)).collect());
                    }
                    let values = self.cases(cases, union.has_to_be_named_whole());
                    (Kind::Union(union), values)
                }
                None => (Kind::Endless, Values::Endless),
            },
            Ty::Prim(Prim::String | Prim::Number)
            | Ty::Void
            | Ty::Never
            | Ty::SelfTy
            | Ty::Param(_)
            | Ty::Fn(_)
            | Ty::Pii(_)
            | Ty::Owned(_) => (Kind::Endless, Values::Endless),
        };
        self.types[number].1 = kind;
        self.values[number] = values;
        Some(())
    }

    fn cases(&self, cases: Vec<Vec<(usize, Ty)>>, name_all: bool) -> Values {
        let cases = cases
            .into_iter()
            .map(|fields| CaseValues {
                exists: fields.iter().all(|(_, ty)| can_have_a_value(self.db, ty)),
                fields: fields.into_iter().map(|(number, _)| number).collect(),
            })
            .collect();
        Values::Cases { cases, name_all }
    }

    /// The type of the first field of a case: the value of a nullable, or of a type case.
    fn value_in(&self, number: usize, case: usize) -> Option<usize> {
        match &self.values[number] {
            Values::Cases { cases, .. } => cases.get(case)?.fields.first().copied(),
            Values::Endless => None,
        }
    }

    /// What `pat` would take if `null` stood where it has `name`. It's nothing where no `null` can be.
    pub(super) fn shape_with_null(
        &mut self,
        pat: PatId,
        number: usize,
        name: &'a Name,
    ) -> Option<Shape> {
        self.as_null = Some(name);
        let shape = self.shape(pat, number);
        self.as_null = None;
        shape
    }

    /// What the pattern `pat` takes of a value of the type `number`. `None` when the pattern or the
    /// type has an error already or waits for something, so nothing can be said about the `match`.
    pub(super) fn shape(&mut self, pat: PatId, number: usize) -> Option<Shape> {
        laros_base::maybe_grow(|| {
            let body = self.body;
            match &body.pats[pat] {
                Pat::Bind(local) if self.as_null == Some(&body.locals[*local].name) => {
                    self.read(number)?;
                    return Some(self.null(number).unwrap_or(Shape::Or(Vec::new())));
                }
                Pat::Wildcard | Pat::Bind(_) => return Some(Shape::Any),
                Pat::Missing
                | Pat::Typed { .. }
                | Pat::Case { .. }
                | Pat::Lit(_)
                | Pat::Null
                | Pat::Or(_) => {}
            }
            let ty = self
                .inferred
                .pat_ty
                .get(pat)
                .filter(|ty| !ty.is_unknown())?;
            self.read(number)?;
            match &body.pats[pat] {
                Pat::Missing => None,
                Pat::Wildcard | Pat::Bind(_) => Some(Shape::Any),
                Pat::Null => self.null(number),
                Pat::Or(sides) => sides
                    .iter()
                    .map(|&side| self.shape(side, number))
                    .collect::<Option<_>>()
                    .map(Shape::Or),
                Pat::Typed { .. } if without_label(ty) == self.ty(number) => Some(Shape::Any),
                Pat::Typed { .. } => {
                    self.inside(number, &self.way(pat), &mut |_, _| Some(Shape::Any))
                }
                Pat::Lit(literal) => self.inside(number, &self.way(pat), &mut |this, number| {
                    this.literal(literal, number)
                }),
                Pat::Case { args, .. } => {
                    let Some(&(_, case)) = self.inferred.pat_cases.get(&pat)?.first() else {
                        // A record without fields, like the `Gone` in `Err(Gone)`.
                        return self.inside(number, &[], &mut |_, _| Some(Shape::Any));
                    };
                    self.inside(number, &[], &mut |this, number| {
                        this.case(case, args, number)
                    })
                }
            }
        })
    }

    /// The `null` of the type `number`, if it has one.
    fn null(&self, number: usize) -> Option<Shape> {
        let (case, fields) = (NULL, Vec::new());
        matches!(self.kind(number), Kind::Nullable(_)).then_some(Shape::Case { case, fields })
    }

    fn way(&self, pat: PatId) -> CasePath {
        let way = self.inferred.pat_cases.get(&pat);
        way.cloned().unwrap_or_default()
    }

    /// The shape `last` in the value at the end of `way`, past a `null` on each step.
    fn inside(
        &mut self,
        number: usize,
        way: &[(crate::ty::TypeDefId, usize)],
        last: &mut dyn FnMut(&mut Self, usize) -> Option<Shape>,
    ) -> Option<Shape> {
        self.read(number)?;
        let (case, way) = match (self.kind(number), way) {
            (Kind::Nullable(_), way) => (VALUE, way),
            (_, []) => return last(self, number),
            (_, [(_, case), way @ ..]) => (*case, way),
        };
        let value = self.value_in(number, case)?;
        let fields = vec![self.inside(value, way, last)?];
        Some(Shape::Case { case, fields })
    }

    fn case(&mut self, case: usize, args: &[PatId], number: usize) -> Option<Shape> {
        let Values::Cases { cases, .. } = &self.values[number] else {
            return None;
        };
        let mut fields = cases.get(case)?.fields.clone();
        fields.truncate(args.len());
        let mut fields: Vec<Shape> = fields
            .iter()
            .zip(args)
            .map(|(&field, &arg)| self.shape(arg, field))
            .collect::<Option<_>>()?;
        // A state may leave off its last fields, and a type case without a value holds nothing.
        let Values::Cases { cases, .. } = &self.values[number] else {
            return None;
        };
        fields.resize(cases[case].fields.len(), Shape::Any);
        Some(Shape::Case { case, fields })
    }

    fn literal(&mut self, literal: &'a Literal, number: usize) -> Option<Shape> {
        let value = match literal {
            Literal::Bool(value) => {
                return matches!(self.kind(number), Kind::Boolean).then(|| Shape::Case {
                    case: usize::from(!value),
                    fields: Vec::new(),
                });
            }
            Literal::String(text) => {
                if let Kind::Union(union) = self.kind(number)
                    && let Some(case) = union.case_of_text(text)
                {
                    let fields = Vec::new();
                    return Some(Shape::Case { case, fields });
                }
                LiteralValue::Text(text)
            }
            Literal::Number(value) | Literal::Percent(value) => in_units(*value, 1.0)?,
            Literal::Duration { value, unit } => in_units(*value, milliseconds(*unit))?,
            Literal::Size { value, unit } => in_units(*value, bytes(*unit))?,
            Literal::Rate { .. } => return None,
        };
        let next = u32::try_from(self.literals.len()).ok()?;
        Some(Shape::One(*self.literals.entry(value).or_insert(next)))
    }
}

/// `ty` without its label `Pii` and its owner, which a pattern looks through.
fn without_label(mut ty: &Ty) -> &Ty {
    while let Ty::Pii(inner) | Ty::Owned(inner) = ty {
        ty = inner;
    }
    ty
}

/// `None` for a number that the lexer refused.
fn in_units<'a>(value: NumberBits, unit: f64) -> Option<LiteralValue<'a>> {
    let value = NumberBits::from_f64(value.to_f64()? * unit).to_f64()?;
    Some(LiteralValue::Number(value.to_bits()))
}

const fn milliseconds(unit: DurationUnit) -> f64 {
    match unit {
        DurationUnit::Ms => 1.0,
        DurationUnit::S => 1_000.0,
        DurationUnit::M => 60_000.0,
        DurationUnit::H => 3_600_000.0,
        DurationUnit::D => 86_400_000.0,
    }
}

const fn bytes(unit: SizeUnit) -> f64 {
    match unit {
        SizeUnit::B => 1.0,
        SizeUnit::KB => 1_000.0,
        SizeUnit::MB => 1_000_000.0,
        SizeUnit::GB => 1_000_000_000.0,
    }
}
