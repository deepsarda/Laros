//! What the check of a `match` finds agrees with trying every value (Compiler → The match check,
//! and Language specification → Patterns, under Exhaustiveness and Name every case).
//!
//! The types and arms are random and small. The judge lists all values of the matched type, finds
//! the first arm that takes each one, and reads the rules off that. It knows nothing of how the
//! check works.

use std::collections::BTreeSet;

use laros_test_support::fuzz::Rng;
use laros_types::match_check::values::{CaseValues, Caught, Coverage, Shape, Value, Values};
use laros_types::match_check::walk::{STEPS, cover};

/// How many values a matched type has at most, so that trying each one stays quick.
const MOST_VALUES: usize = 300;

/// The single numbers or texts that patterns name. A type whose values can't be listed has one more
/// here, for all others.
const NAMED: u32 = 2;

/// A random `match`: its types, which of them is matched, and its arms.
#[derive(Debug)]
struct Match {
    types: Vec<Values>,
    matched: usize,
    arms: Vec<Shape>,
}

/// One value, written out in full. A number or a text is a `One`, and `One(NAMED)` stands for all
/// that no arm names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Exact {
    One(u32),
    Case(usize, Vec<Exact>),
}

// The random `match`es.

/// A type after `types`, whose fields have the types in it: numbers, `boolean`, a nullable or a
/// union. Now and then it's one without a value, like `never`.
fn random_type(rng: &mut Rng, types: &[Values]) -> Values {
    let case = |fields: Vec<usize>| {
        let exists = fields.iter().all(|&field| has_a_value(&types[field]));
        CaseValues { fields, exists }
    };
    if types.is_empty() || rng.one_in(6) {
        return Values::Endless;
    }
    match rng.below(12) {
        0 | 1 => Values::Cases {
            cases: vec![],
            name_all: false,
        },
        2 | 3 => Values::Cases {
            cases: vec![case(vec![]), case(vec![])],
            name_all: false,
        },
        4 | 5 => Values::Cases {
            cases: vec![case(vec![]), case(vec![rng.below(types.len())])],
            name_all: false,
        },
        _ => {
            let cases = (0..rng.between(1, 4)).map(|_| {
                let fields = rng.below(3);
                case((0..fields).map(|_| rng.below(types.len())).collect())
            });
            Values::Cases {
                cases: cases.collect(),
                name_all: !rng.one_in(4),
            }
        }
    }
}

fn has_a_value(ty: &Values) -> bool {
    match ty {
        Values::Endless => true,
        Values::Cases { cases, .. } => cases.iter().any(|case| case.exists),
    }
}

fn random_shape(rng: &mut Rng, types: &[Values], ty: usize) -> Shape {
    if rng.one_in(4) {
        return Shape::Any;
    }
    if rng.one_in(5) {
        let sides = rng.between(2, 3);
        return Shape::Or((0..sides).map(|_| random_shape(rng, types, ty)).collect());
    }
    match &types[ty] {
        Values::Endless => Shape::One(u32::try_from(rng.below(NAMED as usize)).expect("small")),
        Values::Cases { cases, .. } if cases.is_empty() => Shape::Any,
        Values::Cases { cases, .. } => {
            let case = rng.below(cases.len());
            let fields = cases[case].fields.iter();
            Shape::Case {
                case,
                fields: fields.map(|&f| random_shape(rng, types, f)).collect(),
            }
        }
    }
}

/// Shapes that take every value of a type between them, each value in one of them.
fn random_split(rng: &mut Rng, types: &[Values], ty: usize) -> Vec<Shape> {
    let Values::Cases { cases, .. } = &types[ty] else {
        return vec![Shape::Any];
    };
    if rng.one_in(3) {
        return vec![Shape::Any];
    }
    let mut all = Vec::new();
    for (case, of) in cases.iter().enumerate() {
        let mut rows: Vec<Vec<Shape>> = vec![vec![]];
        for &field in &of.fields {
            let parts = if rows.len() < 4 {
                random_split(rng, types, field)
            } else {
                vec![Shape::Any]
            };
            let longer = |row: &Vec<Shape>| {
                let row = row.clone();
                let with = |part: &Shape| [row.clone(), vec![part.clone()]].concat();
                parts.iter().map(with).collect::<Vec<_>>()
            };
            rows = rows.iter().flat_map(longer).collect();
        }
        all.extend(rows.into_iter().map(|fields| Shape::Case { case, fields }));
    }
    all
}

/// Arms as somebody writes them: often one for each part of the value, with some of them lost,
/// moved, joined by a `|` or replaced by a catch-all, and otherwise at random.
fn random_arms(rng: &mut Rng, types: &[Values], matched: usize) -> Vec<Shape> {
    let mut arms = Vec::new();
    if !rng.one_in(4) {
        arms = random_split(rng, types, matched);
        while arms.len() > 1 && rng.one_in(2) {
            let arm = arms.remove(rng.below(arms.len()));
            match rng.below(4) {
                0 => {}
                1 => arms.push(Shape::Any),
                2 => arms.insert(rng.below(arms.len() + 1), arm),
                _ => {
                    let beside = rng.below(arms.len());
                    let other = std::mem::replace(&mut arms[beside], Shape::Any);
                    arms[beside] = Shape::Or(vec![other, arm]);
                }
            }
        }
    }
    let more = if arms.is_empty() { 1 } else { 0 };
    for _ in 0..rng.between(more, 3) {
        let arm = random_shape(rng, types, matched);
        arms.insert(rng.below(arms.len() + 1), arm);
    }
    arms
}

/// A `match` on a type that has a value, and not too many of them.
fn random_match(rng: &mut Rng) -> Match {
    loop {
        let mut types = Vec::new();
        for _ in 0..rng.between(2, 6) {
            types.push(random_type(rng, &types));
        }
        let matched = types.len() - 1;
        let count = how_many(&types, matched);
        if (1..=MOST_VALUES).contains(&count) {
            let arms = random_arms(rng, &types, matched);
            return Match {
                types,
                matched,
                arms,
            };
        }
    }
}

// The judge.

fn how_many(types: &[Values], ty: usize) -> usize {
    match &types[ty] {
        Values::Endless => NAMED as usize + 1,
        Values::Cases { cases, .. } => cases
            .iter()
            .map(|case| {
                let fields = case.fields.iter().map(|&field| how_many(types, field));
                fields.fold(1, usize::saturating_mul)
            })
            .fold(0, usize::saturating_add),
    }
}

/// Every value of a type.
fn all_values(types: &[Values], ty: usize) -> Vec<Exact> {
    let Values::Cases { cases, .. } = &types[ty] else {
        return (0..=NAMED).map(Exact::One).collect();
    };
    let mut all = Vec::new();
    for (case, of) in cases.iter().enumerate() {
        let mut rows: Vec<Vec<Exact>> = vec![vec![]];
        for &field in &of.fields {
            let values = all_values(types, field);
            let with = |row: &Vec<Exact>| {
                let row = row.clone();
                let longer = |value: &Exact| [row.clone(), vec![value.clone()]].concat();
                values.iter().map(longer).collect::<Vec<_>>()
            };
            rows = rows.iter().flat_map(with).collect();
        }
        all.extend(rows.into_iter().map(|fields| Exact::Case(case, fields)));
    }
    all
}

/// Whether a pattern takes a value.
fn takes(shape: &Shape, value: &Exact) -> bool {
    match (shape, value) {
        (Shape::Any, _) => true,
        (Shape::Or(sides), _) => sides.iter().any(|side| takes(side, value)),
        (Shape::One(named), Exact::One(value)) => named == value,
        (Shape::Case { case, fields }, Exact::Case(of, values)) => {
            case == of && fields.iter().zip(values).all(|(f, v)| takes(f, v))
        }
        (Shape::One(_), Exact::Case(..)) | (Shape::Case { .. }, Exact::One(_)) => {
            unreachable!("a pattern of another type")
        }
    }
}

/// Whether `value` is one of those that the check says with `said`.
fn is_said(said: &Value, value: &Exact) -> bool {
    match (said, value) {
        (Value::Any, _) => true,
        (Value::One(named), Exact::One(value)) => named == value,
        (Value::AllBut(named), Exact::One(value)) => !named.contains(value),
        (Value::Case { case, fields }, Exact::Case(of, values)) => {
            case == of && fields.iter().zip(values).all(|(f, v)| is_said(f, v))
        }
        (Value::One(_) | Value::AllBut(_), Exact::Case(..))
        | (Value::Case { .. }, Exact::One(_)) => {
            unreachable!("a value of another type")
        }
    }
}

/// A place in a value: a case and one of its fields, and so on.
type Way = Vec<(usize, usize)>;

/// Adds each case that a pattern names, with its place.
fn note_named(shape: &Shape, way: &Way, named: &mut BTreeSet<(Way, usize)>) {
    match shape {
        Shape::Any | Shape::One(_) => {}
        Shape::Or(sides) => {
            for side in sides {
                note_named(side, way, named);
            }
        }
        Shape::Case { case, fields } => {
            named.insert((way.clone(), *case));
            for (field, shape) in fields.iter().enumerate() {
                note_named(shape, &inside(way, *case, field), named);
            }
        }
    }
}

fn inside(way: &Way, case: usize, field: usize) -> Way {
    [way.as_slice(), &[(case, field)]].concat()
}

impl Match {
    /// "If any arm names a case of a union, every case of that union must be named, at that
    /// position": the cases of `value` that no arm names, though one names another case there. It
    /// doesn't hold for the unions that are an exception.
    fn note_unnamed(
        &self,
        ty: usize,
        value: &Exact,
        way: &Way,
        named: &BTreeSet<(Way, usize)>,
        unnamed: &mut BTreeSet<(Way, usize)>,
    ) {
        let (Values::Cases { cases, name_all }, Exact::Case(case, values)) =
            (&self.types[ty], value)
        else {
            return;
        };
        let here = named.iter().any(|(place, _)| place == way);
        if *name_all && here && !named.contains(&(way.clone(), *case)) {
            unnamed.insert((way.clone(), *case));
        }
        for (field, value) in values.iter().enumerate() {
            let ty = cases[*case].fields[field];
            self.note_unnamed(ty, value, &inside(way, *case, field), named, unnamed);
        }
    }

    /// What's wrong with `found`, by trying every value.
    fn judge(&self, found: &Coverage) -> Result<Kinds, String> {
        let mut named = BTreeSet::new();
        for arm in &self.arms {
            note_named(arm, &vec![], &mut named);
        }
        let mut left_out = 0;
        let mut used = vec![false; self.arms.len()];
        let mut caught = vec![BTreeSet::new(); self.arms.len()];
        for value in all_values(&self.types, self.matched) {
            let said = found.left_out.iter().filter(|said| is_said(said, &value));
            let said = said.count();
            let Some(arm) = self.arms.iter().position(|arm| takes(arm, &value)) else {
                left_out += 1;
                if said != 1 {
                    return Err(format!(
                        "no arm takes {value:?}, and it's said {said} times"
                    ));
                }
                continue;
            };
            if said > 0 {
                return Err(format!(
                    "arm {arm} takes {value:?}, and it's said to be left out"
                ));
            }
            used[arm] = true;
            self.note_unnamed(self.matched, &value, &vec![], &named, &mut caught[arm]);
        }

        let never: Vec<usize> = (0..used.len()).filter(|&arm| !used[arm]).collect();
        if found.never_match != never {
            return Err(format!("the arms that take no value are {never:?}"));
        }
        for (arm, caught) in caught.iter().enumerate() {
            let said: &[Caught] = found.caught.get(&arm).map_or(&[], Vec::as_slice);
            let as_set: BTreeSet<(Way, usize)> =
                said.iter().map(|c| (c.way.clone(), c.case)).collect();
            if as_set != *caught || as_set.len() != said.len() {
                return Err(format!("arm {arm} catches {caught:?} without a name"));
            }
        }
        // A `Value` that says no value at all would be an arm to add that can never match.
        let all = all_values(&self.types, self.matched);
        if let Some(said) = found
            .left_out
            .iter()
            .find(|s| !all.iter().any(|v| is_said(s, v)))
        {
            return Err(format!(
                "{said:?} is said to be left out, and there's no such value"
            ));
        }
        Ok(Kinds {
            covered: left_out == 0,
            never: !never.is_empty(),
            caught: caught.iter().any(|caught| !caught.is_empty()),
        })
    }

    fn size(&self) -> usize {
        format!("{self:?}").len()
    }
}

/// What a `match` was an example of.
struct Kinds {
    covered: bool,
    never: bool,
    caught: bool,
}

#[test]
fn the_check_of_a_match_agrees_with_trying_every_value() {
    const CASES: usize = 10_000;
    let (mut covered, mut never, mut caught, mut fine) = (0, 0, 0, 0);
    let mut wrong: Vec<(usize, String)> = Vec::new();
    for case in 0..CASES {
        let one = random_match(&mut Rng::for_case(0x6d_6174_6368, case));
        let found = cover(&one.types, one.matched, &one.arms, STEPS);
        let judged = match &found {
            Ok(found) => one.judge(found),
            Err(too_complex) => Err(format!("{too_complex:?}")),
        };
        match judged {
            Ok(kinds) => {
                covered += usize::from(kinds.covered);
                never += usize::from(kinds.never);
                caught += usize::from(kinds.caught);
                fine += usize::from(kinds.covered && !kinds.never && !kinds.caught);
            }
            Err(why) => wrong.push((
                one.size(),
                format!("case {case}: {why}\n{one:#?}\nfound: {found:#?}"),
            )),
        }
    }
    wrong.sort();
    if let Some((_, smallest)) = wrong.first() {
        panic!(
            "{} of {CASES} are wrong. The smallest is {smallest}",
            wrong.len()
        );
    }
    // There has to be enough of each kind, or this proves nothing.
    for (kind, count) in [
        ("covers every value", covered),
        ("leaves some out", CASES - covered),
        ("has an arm that never matches", never),
        ("catches a case without a name", caught),
        ("has nothing wrong", fine),
    ] {
        assert!(count > CASES / 20, "only {count} of {CASES}: {kind}");
    }
}
