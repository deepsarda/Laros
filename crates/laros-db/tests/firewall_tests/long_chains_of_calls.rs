//! A long chain of functions, each calling the next. A question about the first goes down to the last, on the stack of
//! whoever asks (Compiler → 13. The fact engine → Queries, and what an edit rebuilds, "Stack depth"; 9. Incremental
//! builds and the 50 ms target, "Stack depth while verifying").

use std::fmt::Write;
use std::thread;

use laros_db::graph::summary::summary;
use laros_db::{ItemId, LarosDb, file_items};
use laros_graph::print::print_summary;

use crate::fp;

const CHAIN: &str = "lib/chain.lr";
const LAST: &str = "lib/last.lr";

/// `f0` calls `f1`, and so on to `last`, which stands in a file of its own and doesn't wait.
fn chain(functions: usize) -> LarosDb {
    let mut text = String::from("import { last } from \"~/lib/last\"\n");
    for at in 0..functions {
        let next = match at + 1 {
            next if next < functions => format!("f{next}"),
            _ => "last".to_owned(),
        };
        writeln!(text, "function void f{at}() {{ {next}() }}").expect("a `String` takes it");
    }
    let mut db = LarosDb::new();
    db.set_file(fp(CHAIN), text);
    db.set_file(fp(LAST), "function void last() { }\n");
    db
}

/// Whether the first function of the chain waits, by its summary.
fn first_waits(db: &LarosDb) -> bool {
    let items = file_items(db, db.laros_file(&fp(CHAIN)).expect("a Laros file"));
    let first = items.all_items().next().expect("a function");
    let summary = summary(db, ItemId::new(db, first.key.clone()));
    print_summary(&first.key, &summary).contains("Waits")
}

fn on_a_stack_of(megabytes: usize, check: impl FnOnce() + Send + 'static) {
    let thread = thread::Builder::new().stack_size(megabytes << 20);
    let thread = thread.spawn(check).expect("a thread");
    thread.join().expect("no overflow and no panic");
}

#[test]
fn the_first_question_down_a_long_chain_fits_on_a_small_stack() {
    on_a_stack_of(1, || assert!(!first_waits(&chain(1_000))));
}

/// After an edit, salsa itself goes down the chain to see what's new, and there nothing makes the stack longer.
#[test]
fn an_edit_of_the_last_function_of_a_long_chain_reaches_the_first() {
    on_a_stack_of(64, || {
        let mut db = chain(5_000);
        assert!(!first_waits(&db));
        db.set_file(fp(LAST), "function void last() { sleep(1s) }\n");
        assert!(first_waits(&db));
        db.set_file(fp(LAST), "function void last() { }\n");
        assert!(!first_waits(&db));
    });
}
