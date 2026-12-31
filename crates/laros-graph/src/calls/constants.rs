//! A constant at the top of a file that needs itself (Language specification → Declarations → Constants, rule 6).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::F067;
use laros_diagnostics::{Anchor, Arg, BodyRef, Diagnostic, ItemPart, Link, Message, NoteId};

use super::{How, Step};

/// The error of a ring of calls with these `constants`, in the order in which they're written: at the first of them whose
/// own value can't be made without itself, with the shortest way round. `steps` gives those of a declaration's code.
#[must_use]
pub fn needs_itself(
    constants: &[ItemKey],
    steps: impl Fn(&ItemKey) -> Vec<Step>,
) -> Option<Diagnostic> {
    let mut steps = Known {
        read: steps,
        steps: BTreeMap::new(),
    };
    let way = constants
        .iter()
        .find_map(|constant| way_back_to(constant, &mut steps))?;
    let ((constant, _), (last, _)) = (way.first()?, way.last()?);
    let at = Anchor::Item {
        item: constant.clone(),
        part: ItemPart::Name,
    };
    let name = named(constant);
    if last == constant {
        return Some(Diagnostic::new(F067::Itself { name }, at));
    }
    let message: Message = if matches!(last.kind, ItemKind::Constant | ItemKind::Record) {
        let other = named(last);
        F067::InConstant { name, other }.into()
    } else {
        let function = named(last);
        F067::InFunction { name, function }.into()
    };
    let chain: Vec<Link> = way.iter().map(|(item, step)| link(item, step)).collect();
    Some(Diagnostic::new(message, at).with_chain(chain))
}

/// The steps of the declarations that have been asked for.
struct Known<F> {
    read: F,
    steps: BTreeMap<ItemKey, Vec<Step>>,
}

/// A declaration that the way from a constant gets to.
struct Found {
    item: ItemKey,
    /// Whether a call is on the way to it. Such a call may be given what a value holds, so it may run what's kept in one.
    is_called: bool,
    /// The step to it, and the place in the list of the declaration whose step that is.
    from: Option<(usize, Step)>,
}

/// The shortest way from the value of `constant` back to it: each declaration on it, with its step to the next one. A
/// function that a value only holds isn't run when that value is made.
fn way_back_to<F: Fn(&ItemKey) -> Vec<Step>>(
    constant: &ItemKey,
    known: &mut Known<F>,
) -> Option<Vec<(ItemKey, Step)>> {
    let mut seen = BTreeSet::new();
    let mut found = vec![Found {
        item: constant.clone(),
        is_called: false,
        from: None,
    }];
    let mut at = 0;
    while let Some(Found {
        item, is_called, ..
    }) = found.get(at)
    {
        let is_called = *is_called;
        let steps = known.steps.entry(item.clone());
        let steps = steps.or_insert_with_key(&known.read);
        for step in steps.iter().filter(|it| is_called || it.how != How::Kept) {
            let from = Some((at, step.clone()));
            if step.to == *constant {
                return Some(way_to(&found, from));
            }
            let is_called = is_called || step.how == How::Called;
            if seen.insert((step.to.clone(), is_called)) {
                found.push(Found {
                    item: step.to.clone(),
                    is_called,
                    from,
                });
            }
        }
        at += 1;
    }
    None
}

/// The way that ends with the step `last`, from its start.
fn way_to(found: &[Found], last: Option<(usize, Step)>) -> Vec<(ItemKey, Step)> {
    let mut way = Vec::new();
    let mut last = last;
    while let Some((at, step)) = last {
        way.push((found[at].item.clone(), step));
        last = found[at].from.clone();
    }
    way.reverse();
    way
}

fn link(item: &ItemKey, step: &Step) -> Link {
    let body = BodyRef {
        item: item.clone(),
        part: step.part,
    };
    Link {
        at: Anchor::Body {
            body,
            node: step.at,
        },
        note: Arg::Note(NoteId::StandsIn, Box::new([named(item).into()])),
    }
}

/// The name of a declaration that others name, so it has one.
fn named(item: &ItemKey) -> Name {
    let name = item.name.ident().cloned();
    name.expect("a declaration that's named has a name")
}
