//! `if (a) then b else c` and `delete a.b`, two rows of the statements that other languages have
//! (Language specification → Statements → Statements of other languages): "it's one compile error,
//! and what the statement holds adds none". Neither word is a keyword, so each is a name of yours
//! wherever its statement doesn't follow it.

use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `word`, which starts at `start`.
fn has_no(start: usize, word: &str, fix: impl Into<Arg>) -> Diag {
    diag(S159 { word, fix }, start..start + word.len(), word)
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
        let fix = if text.contains("§{") {
            Arg::from(NoteId::NoThenBeforeABlock)
        } else {
            Arg::from(NoteId::NoThenBeforeAValue)
        };
        wrong.extend(differs((entry, text), "then ", "", |start| {
            has_no(start, "then", fix.clone())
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
                |start| has_no(start + then, "then", NoteId::ABlockForThen),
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
    let error = |nth, fix: Arg| has_no(at(input, "then", nth).start, "then", fix);
    assert_parse(
        "thens_in_a_chain",
        Entry::Body,
        input,
        &[
            error(0, Arg::from(NoteId::NoThenBeforeAValue)),
            error(1, Arg::from(NoteId::NoThenBeforeAValue)),
            error(2, Arg::from(NoteId::NoThenBeforeABlock)),
            error(3, Arg::from(NoteId::NoThenBeforeABlock)),
        ],
    );
}

#[test]
fn a_delete_is_one_error_whose_advice_fits_what_it_deletes() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (deleted, fix) in [
        ("a.b", NoteId::SetTheFieldToNull.with(["a.b"])),
        ("a.b.c", NoteId::SetTheFieldToNull.with(["a.b.c"])),
        ("a[0].b", NoteId::SetTheFieldToNull.with(["a[0].b"])),
        ("a[k]", NoteId::RemoveTheEntry.with(["a", "k"])),
        ("a.b[c.d]", NoteId::RemoveTheEntry.with(["a.b", "c.d"])),
        ("a[\"b\"]", NoteId::RemoveTheEntry.with(["a", "\"b\""])),
        // A number is an item's place in a list, and a map's key is its own to remove.
        ("todos[0]", NoteId::RemoveAtThePosition.with(["todos", "0"])),
        ("a.b[12]", NoteId::RemoveAtThePosition.with(["a.b", "12"])),
        ("a", Arg::from(NoteId::NoDeleteOfAVariable)),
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
                |start| has_no(start, "delete", fix.clone()),
            ));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_deletes() {
    let input = "delete a.b\nif (c) { delete a[k] }\ndelete d\nz = 1\n";
    let error = |nth, fix: Arg| has_no(at(input, "delete", nth).start, "delete", fix);
    assert_parse(
        "deletes",
        Entry::Body,
        input,
        &[
            error(0, NoteId::SetTheFieldToNull.with(["a.b"])),
            error(1, NoteId::RemoveTheEntry.with(["a", "k"])),
            error(2, Arg::from(NoteId::NoDeleteOfAVariable)),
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
