//! Comparing two parses of one deep text is a walk over the tree too, and a tree 100,000
//! levels deep is walked with no overflow (Compiler → 10. The front end → The parser → Recovery,
//! "That limit bounds nesting, not the tree's depth"). `Parse` is
//! `PartialEq`, so `==` must hold on such a tree on a 1 MiB stack.
//!
//! This is its own test binary: a stack overflow aborts the process, which would hide the
//! results of every other test in the binary.

use std::thread;

use laros_base::FilePath;
use laros_syntax::{Parse, parse_file};

const N: usize = 100_000;

fn parse(src: &str) -> Parse {
    parse_file(&FilePath::new("lib/deep.lr").unwrap(), src)
}

fn on_small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .expect("spawn a 1 MiB thread")
        .join()
        .expect("comparing deep parses failed")
}

#[test]
fn two_parses_of_a_100000_term_sum_compare_equal() {
    let src = format!("number n = 1{}\n", " + 1".repeat(N - 1));
    assert!(on_small_stack(move || parse(&src) == parse(&src)));
}

#[test]
fn two_parses_of_100000_negations_compare_equal() {
    let src = format!("boolean b = {}true\n", "!".repeat(N));
    assert!(on_small_stack(move || parse(&src) == parse(&src)));
}
