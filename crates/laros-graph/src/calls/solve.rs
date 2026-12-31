//! Answers about declarations that call each other, each of which needs those about the others (Compiler → 13. The fact
//! engine → Rounds over a call group).

use std::collections::BTreeSet;
use std::sync::Arc;

use laros_base::ItemKey;

use super::CallGroup;

/// Works out the answer about each declaration of `ring`, in its order. All begin with nothing, and one that calls a
/// declaration with a new answer is worked out again, until no answer changes. It always goes through the ring from the
/// front to the back, so it makes no difference which declaration somebody asks about.
///
/// `answer` gets the last answer about each declaration in the ring, and `None` for one outside it. An answer may only
/// grow by those that it's made from, or this never ends.
pub fn solve_ring<T: Clone + Default + PartialEq>(
    ring: &CallGroup,
    callees: impl Fn(&ItemKey) -> Arc<[ItemKey]>,
    answer: impl Fn(&ItemKey, &dyn Fn(&ItemKey) -> Option<T>) -> T,
) -> Vec<T> {
    let items = &ring.0;
    let number = |item: &ItemKey| items.binary_search(item).ok();
    let mut callers = vec![Vec::new(); items.len()];
    for (caller, item) in items.iter().enumerate() {
        for callee in callees(item).iter().filter_map(number) {
            callers[callee].push(caller);
        }
    }
    let mut answers = vec![T::default(); items.len()];
    let mut waiting: BTreeSet<usize> = (0..items.len()).collect();
    let mut next = 0;
    while let Some(&at) = waiting.range(next..).next().or(waiting.first()) {
        waiting.remove(&at);
        next = at + 1;
        let new = answer(&items[at], &|item| Some(answers[number(item)?].clone()));
        if new != answers[at] {
            answers[at] = new;
            waiting.extend(&callers[at]);
        }
    }
    answers
}
