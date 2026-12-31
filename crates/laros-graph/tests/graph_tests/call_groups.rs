//! The rings of an app's calls: "items each of which can reach every other by following calls" (Compiler → 13. The fact
//! engine → Recursion: bodies that call each other, solved in rounds → Call groups). A declaration that's in none, and
//! doesn't call itself, needs no rounds.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_graph::calls::CallGroups;

/// The function with this number, whose key sorts as the number does.
fn function(number: usize) -> ItemKey {
    ItemKey {
        file: FilePath::new("lib/a.lr").expect("a valid path"),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new(&format!("f{number:06}"))),
        nth: 0,
        container: None,
    }
}

/// The rings of an app with these functions, each with those that it calls.
fn groups(calls: &[Vec<usize>]) -> CallGroups {
    let functions: Vec<ItemKey> = (0..calls.len()).map(function).collect();
    groups_of(&functions, calls)
}

/// The same for functions whose keys are made already. One that isn't among them has no code in the app.
fn groups_of(functions: &[ItemKey], calls: &[Vec<usize>]) -> CallGroups {
    let key = |number: usize| match functions.get(number) {
        Some(key) => key.clone(),
        None => function(number),
    };
    let callees = |of: &Vec<usize>| of.iter().map(|&number| key(number)).collect();
    let calls = functions.iter().zip(calls);
    let calls: BTreeMap<ItemKey, Arc<[ItemKey]>> =
        calls.map(|(key, of)| (key.clone(), callees(of))).collect();
    CallGroups::new(&calls, || {})
}

/// Each function that `from` gets to by one call or more.
fn reached(calls: &[Vec<usize>], from: usize) -> BTreeSet<usize> {
    let mut reached = BTreeSet::new();
    let mut next = calls[from].clone();
    while let Some(number) = next.pop() {
        if reached.insert(number) {
            next.extend(&calls[number]);
        }
    }
    reached
}

/// Every app of four functions there can be, 65,536 in all: each of them calls each other one, and itself, or doesn't.
#[test]
fn a_ring_holds_the_functions_that_get_to_each_other_and_stands_behind_those_that_it_calls() {
    const ALL: [usize; 4] = [0, 1, 2, 3];
    let functions = ALL.map(function);
    let number = |key: &ItemKey| {
        functions
            .iter()
            .position(|it| it == key)
            .expect("one of them")
    };
    for app in 0..1_u32 << 16 {
        let does_call = |from: usize, to: usize| app >> (from * 4 + to) & 1 == 1;
        let calls = ALL.map(|from| {
            ALL.into_iter()
                .filter(|&to| does_call(from, to))
                .collect::<Vec<_>>()
        });
        let reach = ALL.map(|from| reached(&calls, from));
        // Those that it gets to and that get back to it: itself among them, if there's a way round.
        let ring_of = |from: usize| -> Vec<usize> {
            let there_and_back =
                |to: &usize| reach[from].contains(to) && reach[*to].contains(&from);
            ALL.into_iter().filter(there_and_back).collect()
        };

        let groups = groups_of(&functions, &calls);
        let rings: Vec<Vec<usize>> = groups
            .rings()
            .map(|ring| ring.iter().map(number).collect())
            .collect();
        let mut sorted = rings.clone();
        sorted.sort();
        let mut wanted: Vec<Vec<usize>> = ALL
            .map(ring_of)
            .into_iter()
            .filter(|ring| !ring.is_empty())
            .collect();
        wanted.sort();
        wanted.dedup();
        assert_eq!(sorted, wanted, "{calls:?}");

        for (at, ring) in rings.iter().enumerate() {
            let later: Vec<_> = rings[at + 1..].iter().flatten().collect();
            let does_get_to = |to: &&usize| reach[ring[0]].contains(to);
            assert_eq!(
                later.into_iter().find(does_get_to),
                None,
                "{ring:?} calls it: {calls:?}"
            );
        }
        let names = functions
            .each_ref()
            .map(|function| groups.group_of(function));
        for (one, other) in ALL
            .into_iter()
            .flat_map(|one| ALL.map(|other| (one, other)))
        {
            let is_in_one_ring = names[one].is_some() && names[one] == names[other];
            assert_eq!(
                is_in_one_ring,
                ring_of(one).contains(&other),
                "{one} and {other}: {calls:?}"
            );
        }
    }
}

/// "A group is named after its first item, by key, and never by a number, which a call elsewhere in the app could
/// change."
#[test]
fn a_ring_keeps_its_name_when_others_come_before_it_and_behind_it() {
    let calls =
        |zero: usize, five: usize| vec![vec![zero], vec![], vec![3], vec![2], vec![], vec![five]];
    // The functions 2 and 3 call each other. Function 0 and function 5 call function 1, or themselves.
    let before = groups(&calls(1, 1));
    assert_eq!(before.rings().count(), 1);
    let after = groups(&calls(0, 5));
    assert_eq!(after.rings().count(), 3);
    for number in [2, 3] {
        let name = before.group_of(&function(number));
        assert!(name.is_some());
        assert_eq!(after.group_of(&function(number)), name);
    }
    for number in [0, 5] {
        assert_eq!(before.group_of(&function(number)), None);
        assert!(after.group_of(&function(number)).is_some());
    }
}

/// What's called may have no code of the app's: a function of a file that's gone, or that an edit is just taking out.
#[test]
fn a_call_of_something_that_the_app_does_not_have_is_no_part_of_a_ring() {
    let calls = groups(&[vec![7], vec![0, 7, 1]]);
    assert_eq!(calls.rings().collect::<Vec<_>>(), [&[function(1)][..]]);
    assert_eq!(calls.group_of(&function(7)), None);
}

/// "`call_groups` runs Tarjan's algorithm with an explicit stack". So the thread's own may be small, however long a chain
/// of calls is.
#[test]
fn a_chain_and_a_ring_of_very_many_functions_need_no_deep_stack() {
    const FUNCTIONS: usize = 100_000;
    let on_a_small_stack = || {
        let mut calls: Vec<Vec<usize>> = (1..=FUNCTIONS).map(|next| vec![next]).collect();
        calls[FUNCTIONS - 1].clear();
        assert_eq!(groups(&calls), CallGroups::default(), "a chain");
        calls[FUNCTIONS - 1].push(0);
        let all = groups(&calls);
        let rings: Vec<usize> = all.rings().map(<[ItemKey]>::len).collect();
        assert_eq!(rings, [FUNCTIONS], "a ring");
    };
    let thread = std::thread::Builder::new().stack_size(128 * 1024);
    let done = thread.spawn(on_a_small_stack).expect("a thread").join();
    assert!(done.is_ok());
}
