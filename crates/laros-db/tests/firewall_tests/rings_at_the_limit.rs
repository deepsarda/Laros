//! The two ways to find the ring of calls that a function is in: by the calls that it gets to, and, where that's more
//! than [`MOST_LOOKED_AT`] declarations, among the rings of the whole app. "Both ways find the same group" (Compiler → 13.
//! The fact engine → Recursion: bodies that call each other, solved in rounds → Call groups).

use std::fmt::Write;

use laros_base::ItemKey;
use laros_db::graph::calls::{MOST_LOOKED_AT, call_groups, group_of};
use laros_db::{ItemId, LarosDb, file_items};
use laros_graph::calls::CallGroup;

use crate::{Keys, executed_queries, fp};

const FILE: &str = "lib/ring.lr";

/// `f0` calls `f1`, and so on, and the last of these `functions` calls `f0`. `beside` calls `f0` too, and nobody calls
/// `beside`. Gives the keys of those in the ring, and that of `beside`.
fn ring_of(functions: usize) -> (LarosDb, Vec<ItemKey>, ItemKey) {
    let mut text = String::from("function void beside() { f0() }\n");
    for at in 0..functions {
        let next = (at + 1) % functions;
        writeln!(text, "function void f{at}() {{ f{next}() }}").expect("a `String` takes it");
    }
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(FILE), text);
    let items = file_items(&db, db.laros_file(&fp(FILE)).expect("a Laros file"));
    let mut keys: Vec<ItemKey> = items.all_items().map(|item| item.key.clone()).collect();
    let beside = keys.remove(0);
    assert_eq!(beside.name.ident().expect("a name").as_str(), "beside");
    assert_eq!(keys.len(), functions);
    keys.sort();
    (db, keys, beside)
}

/// Whether the rings of the whole app were looked for since the last question.
fn looked_at_the_whole_app(db: &LarosDb) -> bool {
    let ran = executed_queries(db, &Keys::default());
    ran.iter().any(|(query, _)| query == "call_groups")
}

/// Each function of the ring gets to all of them, and to nothing else.
#[test]
fn a_ring_is_the_same_whether_its_calls_are_followed_or_those_of_the_whole_app() {
    for (functions, asks) in [(MOST_LOOKED_AT, false), (MOST_LOOKED_AT + 1, true)] {
        let (db, ring, _) = ring_of(functions);
        let whole = Some(CallGroup(ring.as_slice().into()));
        for item in &ring {
            let own = group_of(&db, ItemId::new(&db, item.clone()));
            assert_eq!(own, whole, "{item:?} in a ring of {functions}");
        }
        assert_eq!(looked_at_the_whole_app(&db), asks, "a ring of {functions}");

        let of_the_app = call_groups(&db);
        for item in &ring {
            let own = of_the_app.group_of(item);
            assert_eq!(own, whole, "{item:?} in a ring of {functions}");
        }
    }
}

/// `beside` gets to itself and to the whole ring, so it's over the limit where a function of the ring isn't yet.
#[test]
fn a_function_that_calls_into_a_ring_is_in_none_on_both_sides_of_the_limit() {
    for (functions, asks) in [(MOST_LOOKED_AT - 1, false), (MOST_LOOKED_AT, true)] {
        let (db, _, beside) = ring_of(functions);
        let own = group_of(&db, ItemId::new(&db, beside.clone()));
        assert_eq!(own, None, "beside a ring of {functions}");
        assert_eq!(looked_at_the_whole_app(&db), asks, "a ring of {functions}");
        let of_the_app = call_groups(&db).group_of(&beside);
        assert_eq!(of_the_app, None, "beside a ring of {functions}");
    }
}
