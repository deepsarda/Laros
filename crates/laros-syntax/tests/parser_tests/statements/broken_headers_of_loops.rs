//! How a loop is read whose header is wrong, once for each way: what's wrong is one node, a name that the
//! header most likely gives the item is declared, and the block is read. The texts of these errors have
//! their examples in `programs/mistakes`.

use laros_diagnostics::messages::{S108, S195};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_loop_with_a_broken_header_declares_its_item_and_reads_its_block() {
    let input = concat!(
        "for (todo of todos) { open(todo) }\n",
        "for (const { id } of rows) { open(id) }\n",
        "for (string name in names) { open(name) }\n",
        "for (let i = 0; i < 3; i++) { open(i) }\n",
        "for x in xs { open(x) }\n",
        "close()\n",
    );
    let first = |text| at(input, text, 0);
    let (swapped, counter) = ("for (string name in names)", "for (let i = 0; i < 3; i++)");
    // The `in` alone, without the blank behind it.
    let sign = first("in ").start..first("in ").end - 1;
    assert_parse(
        "loops_with_a_broken_header",
        Entry::Body,
        input,
        &[
            diag(S195::ItemWithoutAType {}, first("todo"), "todo"),
            diag(S108::LoopWithBraces {}, first("{ id }"), "{ id }"),
            diag(S195::In {}, first(swapped), swapped).safe_over(sign, "of"),
            diag(S195::Counter {}, first(counter), counter),
            diag(S195::In {}, first("for x in xs"), "for x in xs"),
        ],
    );
}

#[test]
fn a_loop_between_tags_with_something_else_for_its_key_reads_its_block() {
    let header = "@for (Todo todo of todos; track todo.id)";
    let input = format!("{header} {{ <p>@{{todo.title}}</p> }}\n<i>below</i>\n");
    assert_parse(
        "loop_between_tags_with_something_else_for_its_key",
        Entry::Content,
        &input,
        &[diag(
            S195::InPageText { word: "@for" },
            0..header.len(),
            header,
        )],
    );
}
