//! A bracket left open in a block that's all on one line: `if (a) { b( };`. "An unclosed `(` met by
//! an outer block's `}` closes there, with an error at the `(`" (Compiler → 10. The front end → The
//! parser → Recovery, rule 2). The `}` is the block's, whatever follows it on the line, so the block
//! and the lines below stay.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_parse, at, diag};

/// The error at the last `open` of `block`, which starts the input and never has its `close`.
fn never_closed(block: &str, open: &str, close: &str) -> crate::Diag {
    let nth = block.matches(open).count() - 1;
    diag(
        Code::S021,
        at(block, open, nth),
        open,
        &format!("this `{open}` is never closed"),
        &format!("Close it with `{close}`."),
    )
}

/// What may follow the block, on its line and below it.
const AFTER: [&str; 5] = ["", "\n", ";", ";\nc()\n", "\nc()\n"];

#[test]
fn the_brace_closes_the_block_and_the_bracket_is_the_one_error() {
    for (broken, open, close, meant) in [
        ("if (a) { b( }", "(", ")", "if (a) { b() }"),
        ("if (a) { b(1, }", "(", ")", "if (a) { b(1, ) }"),
        ("if (a) { x = [ }", "[", "]", "if (a) { x = [] }"),
        ("if (a) { x = [1 }", "[", "]", "if (a) { x = [1] }"),
        ("while (a) { b( }", "(", ")", "while (a) { b() }"),
        ("for (T t of l) { b( }", "(", ")", "for (T t of l) { b() }"),
        ("x = () => { b( }", "(", ")", "x = () => { b() }"),
    ] {
        for after in AFTER {
            let input = format!("{broken}{after}");
            assert_reads_as(
                Entry::Body,
                &input,
                &format!("{meant}{after}"),
                &[],
                &[never_closed(broken, open, close)],
            );
        }
    }
}

#[test]
fn the_tree_of_a_call_open_before_its_blocks_brace_and_a_semicolon() {
    let input = "if (a) { b( };\nc()\n";
    let expected = [never_closed("if (a) { b( }", "(", ")")];
    assert_parse(
        "call_open_before_a_brace_and_a_semicolon",
        Entry::Body,
        input,
        &expected,
    );
}
