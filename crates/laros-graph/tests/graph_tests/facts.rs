//! Facts join by one rule: nothing is lost, the order doesn't matter, and what's known for sure wins over what came
//! through code whose type isn't known (Compiler → 13. The fact engine → Fact values, as data, and The `Unknown` bit).

use laros_base::Name;
use laros_graph::facts::{
    BrowserInput, ConstValue, Does, Elem, ElemSet, Exclusion, Facts, Failure, Input, Key, Knowing,
    Label, Need, Op, Raised, RunsOnSeed, Slot, Term, TermRoot,
};
use laros_hir::{Ambient, DurationUnit, Literal, NumberBits, Place, SizeUnit, StdId, StdKind};
use laros_types::TypeDefId;

/// What a set knows of one element, in the order in which joining goes up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Known {
    Absent,
    ThroughUnknown,
    ForSure,
}

/// One for each of the three elements that the tests use.
type Model = [Known; 3];

/// They're in the order of the sets: what a caller's argument brings comes last.
fn elements() -> [Elem<u32>; 3] {
    [Elem::Own(1), Elem::Own(2), Elem::Slot(Slot::Markup(0))]
}

fn every_model() -> Vec<Model> {
    let every = [Known::Absent, Known::ThroughUnknown, Known::ForSure];
    let models = every
        .iter()
        .flat_map(|a| every.iter().flat_map(move |b| every.map(|c| [*a, *b, c])));
    models.collect()
}

fn written(model: Model) -> Vec<(Elem<u32>, bool)> {
    let pairs = elements().into_iter().zip(model);
    let present = pairs.filter(|(_, known)| *known != Known::Absent);
    present
        .map(|(elem, known)| (elem, known == Known::ThroughUnknown))
        .collect()
}

fn set(model: Model) -> ElemSet<u32> {
    written(model).into_iter().collect()
}

fn joined(mut left: ElemSet<u32>, right: &ElemSet<u32>) -> ElemSet<u32> {
    left.join(right);
    left
}

#[test]
fn a_set_gives_back_each_of_its_elements_with_its_bit_in_order() {
    let models = every_model();
    assert_eq!(models.len(), 27);
    for model in models {
        let set = set(model);
        let elems: Vec<_> = set.iter().map(|(elem, bit)| (elem.clone(), bit)).collect();
        assert_eq!(elems, written(model));
        assert_eq!(set.is_empty(), elems.is_empty(), "{model:?}");
        for (elem, known) in elements().iter().zip(model) {
            let bit = (known != Known::Absent).then_some(known == Known::ThroughUnknown);
            assert_eq!(set.via_unknown(elem), bit, "{elem:?} in {model:?}");
        }
    }
    assert_eq!(
        ElemSet::of(1),
        set([Known::ForSure, Known::Absent, Known::Absent])
    );
    assert_eq!(ElemSet::default(), set([Known::Absent; 3]));
}

/// Up to four, so one can stand there twice, and with either bit first.
#[test]
fn the_order_and_the_number_of_times_that_an_element_is_put_in_change_nothing() {
    let single: Vec<_> = elements()
        .into_iter()
        .flat_map(|elem| [(elem.clone(), true), (elem, false)])
        .collect();
    let mut lists = vec![Vec::new()];
    let mut from = 0;
    for _ in 0..4 {
        let to = lists.len();
        for at in from..to {
            lists.extend(
                single
                    .iter()
                    .map(|elem| [&lists[at][..], std::slice::from_ref(elem)].concat())
                    .collect::<Vec<_>>(),
            );
        }
        from = to;
    }
    assert_eq!(lists.len(), 1 + 6 + 36 + 216 + 1296);
    for list in lists {
        let known = |elem: &Elem<u32>| {
            let of_elem = list.iter().filter(|(it, _)| it == elem);
            let known = of_elem.map(|(_, bit)| {
                if *bit {
                    Known::ThroughUnknown
                } else {
                    Known::ForSure
                }
            });
            known.max().unwrap_or(Known::Absent)
        };
        let model = elements().each_ref().map(known);
        assert_eq!(
            list.iter().cloned().collect::<ElemSet<_>>(),
            set(model),
            "{list:?}"
        );
    }
}

#[test]
fn joining_two_sets_keeps_the_most_that_either_knows_and_says_whether_that_is_new() {
    for left in every_model() {
        for right in every_model() {
            let most: Model = std::array::from_fn(|at| left[at].max(right[at]));
            let mut both = set(left);
            let is_new = both.join(&set(right));
            assert_eq!(both, set(most), "{left:?} and {right:?}");
            assert_eq!(is_new, most != left, "{left:?} and {right:?}");
        }
    }
}

#[test]
fn the_order_and_the_grouping_of_joins_change_nothing() {
    let sets: Vec<_> = every_model().into_iter().map(set).collect();
    for a in &sets {
        assert_eq!(joined(a.clone(), a), *a, "with itself");
        assert_eq!(joined(a.clone(), &ElemSet::default()), *a, "with nothing");
        for b in &sets {
            let ab = joined(a.clone(), b);
            assert_eq!(ab, joined(b.clone(), a), "{a:?} and {b:?}");
            for c in &sets {
                let bc = joined(b.clone(), c);
                assert_eq!(
                    joined(ab.clone(), c),
                    joined(a.clone(), &bc),
                    "{a:?}, {b:?} and {c:?}"
                );
            }
        }
    }
}

#[test]
fn a_set_that_leaves_unknown_code_has_every_element_only_through_that_code() {
    for model in every_model() {
        let marked = model.map(|known| known.min(Known::ThroughUnknown));
        assert_eq!(set(model).through_unknown(), set(marked), "{model:?}");
    }
}

fn type_named(name: &str) -> TypeDefId {
    TypeDefId::Std(StdId::of(name, StdKind::Type).expect("a type of the library"))
}

/// One element in every set there is. A new field of `Facts` has to be added here, or this doesn't build.
fn one_of_each() -> Facts {
    Facts {
        key: Key {
            direct: ElemSet::of(Input::Zone),
            via_arg: ElemSet::of(Input::Browser(BrowserInput::Ambient(Ambient::Clock))),
        },
        runs_on: ElemSet::of(Exclusion {
            place: Place::BrowserPage,
            because: RunsOnSeed::DbCall,
        }),
        does: Does {
            ops: ElemSet::of(Op::Outside),
            in_request: ElemSet::of(Op::RateLimit),
            ctx_ops: ElemSet::of(Op::AsOwner),
            raises: ElemSet::of(Raised::Platform),
            fails: ElemSet::of(Failure::Bug),
        },
        needs: ElemSet::of(Need::Store(type_named("Outbox"))),
        knows: ElemSet::of(Knowing::Session),
        awaited: ElemSet::of(3),
        labels: ElemSet::of(Label::Pii),
    }
}

/// Takes one set out of the facts.
type Empty = fn(&mut Facts);

const EMPTY: [Empty; 12] = [
    |facts| facts.key.direct = ElemSet::default(),
    |facts| facts.key.via_arg = ElemSet::default(),
    |facts| facts.runs_on = ElemSet::default(),
    |facts| facts.does.ops = ElemSet::default(),
    |facts| facts.does.in_request = ElemSet::default(),
    |facts| facts.does.ctx_ops = ElemSet::default(),
    |facts| facts.does.raises = ElemSet::default(),
    |facts| facts.does.fails = ElemSet::default(),
    |facts| facts.needs = ElemSet::default(),
    |facts| facts.knows = ElemSet::default(),
    |facts| facts.awaited = ElemSet::default(),
    |facts| facts.labels = ElemSet::default(),
];

#[test]
fn joining_facts_joins_each_of_their_sets() {
    let full = one_of_each();
    let mut nothing = full.clone();
    for (at, empty) in EMPTY.iter().enumerate() {
        empty(&mut nothing);
        let mut without = full.clone();
        empty(&mut without);
        assert!(without.join(&full), "set {at} is new, and `join` says so");
        assert_eq!(without, full, "set {at} is joined");
        assert!(!without.join(&full), "nothing is new the second time");
    }
    assert_eq!(
        nothing,
        Facts::default(),
        "`EMPTY` has a line for every set"
    );
    assert!(nothing.join(&full));
    assert_eq!(nothing, full, "all at once");

    let mut kept = full.clone();
    assert!(!kept.join(&Facts::default()));
    assert_eq!(kept, full, "what's there stays");
}

#[test]
fn a_field_of_any_value_is_any_value() {
    let field =
        |root: TermRoot, path: &[&str]| Term::new(root, path.iter().map(|name| Name::new(name)));
    let any = field(TermRoot::Any, &[]);
    assert_eq!((any.root(), any.path()), (&TermRoot::Any, &[][..]));
    assert_eq!(field(TermRoot::Any, &["owner", "id"]), any);

    let one = ConstValue::Number(1.0_f64.to_bits());
    for root in [
        TermRoot::Param(0),
        TermRoot::Provided(type_named("Outbox")),
        TermRoot::Const(one),
    ] {
        let term = field(root.clone(), &["owner", "id"]);
        let path = [Name::new("owner"), Name::new("id")];
        assert_eq!((term.root(), term.path()), (&root, &path[..]));
    }
}

/// A text, a number and a `boolean` tell two tags apart. The others don't so far, and then a tag may be about any
/// value.
#[test]
fn a_literal_is_a_value_that_two_tags_can_be_told_apart_by_only_if_it_is_a_text_a_number_or_a_boolean()
 {
    let five = NumberBits::from_f64(5.0);
    let number = |value: f64| Literal::Number(NumberBits::from_f64(value));
    let cases = [
        (
            Literal::String("5".into()),
            Some(ConstValue::Text("5".into())),
        ),
        (
            Literal::String(String::new()),
            Some(ConstValue::Text("".into())),
        ),
        (
            Literal::Number(five),
            Some(ConstValue::Number(5.0_f64.to_bits())),
        ),
        (number(0.0), Some(ConstValue::Number(0.0_f64.to_bits()))),
        (number(-0.0), Some(ConstValue::Number(0.0_f64.to_bits()))),
        (Literal::Number(NumberBits::UNKNOWN), None),
        (Literal::Bool(true), Some(ConstValue::Boolean(true))),
        (Literal::Bool(false), Some(ConstValue::Boolean(false))),
        (
            Literal::Duration {
                value: five,
                unit: DurationUnit::M,
            },
            None,
        ),
        (
            Literal::Size {
                value: five,
                unit: SizeUnit::MB,
            },
            None,
        ),
        (Literal::Percent(five), None),
        (
            Literal::Rate {
                count: five,
                per: five,
                unit: DurationUnit::M,
            },
            None,
        ),
    ];
    for (literal, value) in cases {
        assert_eq!(ConstValue::of(&literal), value, "{literal:?}");
    }
}
