//! `if (a) then b else c` and `delete a.b`, two rows of the statements that other languages have
//! (Language specification → Statements → Statements of other languages): "it's one compile error,
//! and what the statement holds adds none". Neither word is a keyword, so each is a name of yours
//! wherever its statement doesn't follow it.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `word`, which starts at `start`.
fn has_no(start: usize, word: &str, fix: &str) -> Diag {
    diag(
        Code::S159,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        fix,
    )
}

const BEFORE_A_VALUE: &str = "Remove it: the value comes right after the condition.";
const BEFORE_A_BLOCK: &str = "Remove it: the block comes right after the condition.";
/// A statement needs its block, so removing the word alone would leave another mistake.
const WITH_NO_BLOCK: &str = "Write a block instead: `if (a) { … }`.";

/// `§` is where the `then` stands, and what's left without it is right.
#[test]
fn a_then_after_a_condition_is_one_error_at_it_and_both_branches_read_as_without_it() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in [
        (Entry::Body, "x = if (a) §b else c\nz = 1\n"),
        (Entry::Body, "x = if (a) §1 else 2\nz = 1\n"),
        (Entry::Body, "x = if (a) §\"b\" else \"c\"\nz = 1\n"),
        (Entry::Body, "x = if (a) §b.c(1) else d\nz = 1\n"),
        (Entry::Body, "x = if (a) §!b else c\nz = 1\n"),
        (Entry::Body, "x = if (a)\n  §b\nelse\n  c\nz = 1\n"),
        (Entry::Body, "x = if (a) §b else if (d) e else c\nz = 1\n"),
        (Entry::Body, "x = if (a) b else if (d) §e else c\nz = 1\n"),
        (Entry::Body, "number x = if (a && b(1)) §c else d\nz = 1\n"),
        (Entry::Body, "return if (a) §b else c\n"),
        (Entry::Body, "f(if (a) §b else c, 1)\nz = 1\n"),
        (Entry::Body, "x = [if (a) §b else c]\nz = 1\n"),
        (Entry::Body, "x = \"a @{if (a) §b else c}\"\nz = 1\n"),
        (Entry::Content, "<p>@{if (a) §b else c}</p>\n<i>z</i>\n"),
        (
            Entry::Content,
            "<p class=@{if (a) §\"b\" else \"c\"}>x</p>\n<i>z</i>\n",
        ),
        (
            Entry::Content,
            "<p>@{if (a) §<b>x</b> else <i>y</i>}</p>\n<i>z</i>\n",
        ),
        (
            Entry::File,
            "number x = if (a) §b else c\nrecord Below { string s }\n",
        ),
        (Entry::Body, "x = if (a) §{ b } else { c }\nz = 1\n"),
        (Entry::Body, "if (a) §{ b() }\nz = 1\n"),
        (Entry::Body, "if (a) §{\n  b()\n} else {\n  c()\n}\nz = 1\n"),
        (Entry::Body, "if (a) { b() } else if (c) §{ d() }\nz = 1\n"),
        (
            Entry::Content,
            "@if (a) §{ <p>x</p> } else { <p>y</p> }\n<i>z</i>\n",
        ),
        (
            Entry::Content,
            "@if (a) { <p>x</p> } else if (b) §{ <p>y</p> }\n<i>z</i>\n",
        ),
    ] {
        all += 1;
        let fix = if text.contains("§{") {
            BEFORE_A_BLOCK
        } else {
            BEFORE_A_VALUE
        };
        wrong.extend(differs((entry, text), "then ", "", |start| {
            has_no(start, "then", fix)
        }));
    }
    assert_none(&wrong, all);
}

/// "At the start of a statement, an `if` is an `IfStmt`", whose branches are blocks. `§` is where the
/// whole statement stands.
#[test]
fn a_then_with_no_block_after_it_in_a_statement_is_one_error_that_writes_the_block() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for statement in [
        "if (a) then b()",
        "if (a) then x = 1",
        "if (a) then return",
        "if (a) then return b",
        "if (a) then\n    b()",
        "if (a)\n    then b()",
        "if (a) then b() else c()",
        "if (a) then b() else { c() }",
        "if (a) then\n    b()\n  else\n    c()",
    ] {
        let then = statement.find("then").expect("a `then`");
        for (entry, text) in [
            (Entry::Body, "§\nz = 1\n"),
            (Entry::Body, "d()\n§\n\nz = 1\n"),
            (Entry::Body, "while (d) {\n  §\n}\nz = 1\n"),
            (
                Entry::File,
                "function void g() {\n  §\n  d()\n}\nrecord Below { string s }\n",
            ),
        ] {
            all += 1;
            wrong.extend(differs(
                (entry, text),
                statement,
                "if (a) { b() }",
                |start| has_no(start + then, "then", WITH_NO_BLOCK),
            ));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_then_in_each_link_of_a_chain_is_an_error_each() {
    let input = concat!(
        "x = if (a) then b\n",
        "  else if (c) then d else e\n",
        "if (a) then { b() }\n",
        "else if (c) then { d() } else { e() }\n",
        "z = 1\n",
    );
    let error = |nth, fix| has_no(at(input, "then", nth).start, "then", fix);
    assert_parse(
        "thens_in_a_chain",
        Entry::Body,
        input,
        &[
            error(0, BEFORE_A_VALUE),
            error(1, BEFORE_A_VALUE),
            error(2, BEFORE_A_BLOCK),
            error(3, BEFORE_A_BLOCK),
        ],
    );
}

#[test]
fn a_delete_is_one_error_whose_advice_fits_what_it_deletes() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (deleted, fix) in [
        ("a.b", "Write a.b = null, if the field can be null."),
        ("a.b.c", "Write a.b.c = null, if the field can be null."),
        ("a[0].b", "Write a[0].b = null, if the field can be null."),
        ("a[k]", "Write a.remove(k)."),
        ("a.b[c.d]", "Write a.b.remove(c.d)."),
        ("a[\"b\"]", "Write a.remove(\"b\")."),
        // A number is an item's place in a list, and a map's key is its own to remove.
        ("todos[0]", "Write todos.removeAt(0)."),
        ("a.b[12]", "Write a.b.removeAt(12)."),
        (
            "a",
            "Remove the line: a variable lasts as long as its block.",
        ),
    ] {
        for (entry, text) in [
            (Entry::Body, "¶\nz = 1\n"),
            (Entry::Body, "c()\n¶\n\nz = 1\n"),
            (Entry::Body, "if (c) { ¶ }\nz = 1\n"),
            (Entry::Body, "f(() => {\n  c()\n  ¶\n}, 1)\nz = 1\n"),
            (
                Entry::File,
                "function void g() {\n  ¶\n}\nrecord Below { string s }\n",
            ),
            (
                Entry::Content,
                "<button on:click=@{() => { ¶ }}>x</button>\n<i>z</i>\n",
            ),
        ] {
            all += 1;
            let text = text.replace('¶', "§");
            // What's deleted may be read or skipped, and the lines around it are as below a call.
            wrong.extend(differs(
                (entry, &text),
                &format!("delete {deleted}"),
                "f()",
                |start| has_no(start, "delete", fix),
            ));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_deletes() {
    let input = "delete a.b\nif (c) { delete a[k] }\ndelete d\nz = 1\n";
    let error = |nth, fix| has_no(at(input, "delete", nth).start, "delete", fix);
    assert_parse(
        "deletes",
        Entry::Body,
        input,
        &[
            error(0, "Write a.b = null, if the field can be null."),
            error(1, "Write a.remove(k)."),
            error(2, "Remove the line: a variable lasts as long as its block."),
        ],
    );
}

#[test]
fn then_and_delete_are_names_everywhere_else() {
    assert_parse(
        "then_and_delete_as_names",
        Entry::Body,
        concat!(
            "x = if (a) then else b\n",
            "x = if (a) then(b) else c\n",
            "x = if (a) then.b else c\n",
            "x = if (a) then + 1 else c\n",
            "x = if (a) then[0] else then\n",
            "then = 1\n",
            "a.then(b)\n",
            "delete(a)\n",
            "delete (a.b)\n",
            "delete = 1\n",
            "a.delete(b)\n",
            "delete.a()\n",
            "delete[0] = 1\n",
            "delete\n",
            "Delete a = f(delete: 1)\n",
        ),
        &[],
    );
}
