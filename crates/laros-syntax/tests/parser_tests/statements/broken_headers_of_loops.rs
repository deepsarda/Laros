//! How a loop is read whose header is wrong, once for each way: what's wrong is one node, a name that the
//! header most likely gives the item is declared, and the block is read. The texts of these errors have
//! their examples in `programs/mistakes`.

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{S020, S108, S195};

use crate::{Entry, assert_errors, assert_parse, at, diag};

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

/// As React and Vue write an attribute. The block is read from the `{` of `key={x}`, so the header ends there.
#[test]
fn a_loop_that_shows_tags_with_a_sign_behind_its_key_shows_how_one_is_written() {
    for (key, end) in [("key: x)", ""), ("key=x)", ""), ("key=", "{x})")] {
        for (entry, word, before, behind) in [
            (Entry::Content, "@for", "<ul>", " { <li>a</li> }</ul>\n"),
            (
                Entry::File,
                "for",
                "component C() {\n  ",
                " { <p>a</p> }\n}\n",
            ),
        ] {
            let header = format!("{word} (string x of xs; {key}");
            let input = format!("{before}{header}{end}{behind}");
            let error = diag(S195::InPageText { word }, at(&input, &header, 0), &header);
            assert_errors(entry, &input, &[error]);
        }
    }
}

/// It needs no `key`, so the `;` is what's left over.
#[test]
fn a_loop_in_a_function_with_a_sign_behind_its_key_is_one_error_at_the_semicolon() {
    for key in ["key: x", "key=x"] {
        let input = format!("for (string x of xs; {key}) {{ a() }}\nb()\n");
        let found = NoteId::Quoted.with([";"]);
        let error = diag(S020::Leftover { found }, at(&input, ";", 0), ";");
        assert_errors(Entry::Body, &input, &[error]);
    }
}
