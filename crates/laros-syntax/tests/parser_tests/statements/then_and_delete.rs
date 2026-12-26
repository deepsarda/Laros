//! `if (a) then b else c` and `delete a.b`, two rows of the statements that other languages have
//! (Language specification → Statements → Statements of other languages): "it's one compile error,
//! and what the statement holds adds none". Neither word is a keyword, so each is a name of yours
//! wherever its statement doesn't follow it.

use laros_diagnostics::words::Place::Statement;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, of_word};

/// The error at the `then` that starts at `start`.
fn no_then(start: usize) -> Diag {
    of_word("then", Statement, start..start + "then".len())
}

/// The error at the `delete` that starts at `start`.
fn no_delete(start: usize) -> Diag {
    of_word("delete", Statement, start..start + "delete".len())
}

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
        wrong.extend(differs((entry, text), "then ", "", |start| {
            no_then(start).safe_over(start..start + "then ".len(), "")
        }));
    }
    assert_none(&wrong, all);
}

/// "At the start of a statement, an `if` is an `IfStmt`", whose branches are blocks. So without the word
/// it would lack its braces. `§` is where the whole statement stands.
#[test]
fn a_then_with_no_block_after_it_in_a_statement_is_one_error_without_a_quick_fix() {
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
                |start| no_then(start + then),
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
    let error = |nth| {
        let word = at(input, "then", nth);
        no_then(word.start).safe_over(word.start..word.end + 1, "")
    };
    assert_parse(
        "thens_in_a_chain",
        Entry::Body,
        input,
        &[error(0), error(1), error(2), error(3)],
    );
}

#[test]
fn a_delete_is_one_error_at_its_word_whatever_it_deletes() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for deleted in [
        "a.b", "a.b.c", "a[0].b", "a[k]", "a.b[c.d]", "a[\"b\"]", "todos[0]", "a.b[12]", "a",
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
                no_delete,
            ));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_deletes() {
    let input = "delete a.b\nif (c) { delete a[k] }\ndelete d\nz = 1\n";
    let error = |nth| no_delete(at(input, "delete", nth).start);
    assert_parse(
        "deletes",
        Entry::Body,
        input,
        &[error(0), error(1), error(2)],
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
