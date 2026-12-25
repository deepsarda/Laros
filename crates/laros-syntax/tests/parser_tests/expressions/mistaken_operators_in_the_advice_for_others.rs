//! A mistake around an operator of another language has advice that repeats the operator's two sides.
//! "Where one stands as the operator, it's one compile error there" (Language specification → Lexical
//! structure → Operators and punctuation), and what an advice writes "has to compile" (Declarations → The
//! order of parts), so the advice around it has Laros's operator. That's so for a call that stands for a
//! statement, a spread's argument, a test for `null`, a list made with a `Set`, an arm's condition and
//! Python's `a if b else c`.

use laros_diagnostics::{
    Code, Message, NoSource, NoteId,
    messages::{S020, S068, S149, S155, S159},
};

use crate::around::assert_none;
use crate::{Diag, Entry, at, check, diag};

/// What another language writes, and the same in Laros.
const WRITTEN: [(&str, &str); 13] = [
    ("open and ready", "open && ready"),
    ("open or ready", "open || ready"),
    ("not open", "!open"),
    ("todo in todos", "todos.has(todo)"),
    ("todo not in todos", "!todos.has(todo)"),
    ("todo is null", "todo == null"),
    ("todo is not null", "todo != null"),
    ("todo is not Done", "!(todo is Done)"),
    ("todo instanceof Done", "todo is Done"),
    ("count <> 3", "count != 3"),
    ("name ?: \"\"", "name ?? \"\""),
    ("count === 3", "count == 3"),
    ("count !== 3", "count != 3"),
];

/// A statement with a `§` in it, the error that isn't the operator's own, and what stands in its place
/// once that's followed.
struct Around {
    text: &'static str,
    says: fn() -> Message,
    followed: &'static str,
}

const AROUND: [Around; 6] = [
    Around {
        text: "delete todos[pick(§)]",
        says: || {
            let fix = NoteId::RemoveTheEntry.with(["todos", "pick(§)"]);
            S159 {
                word: "delete",
                fix,
            }
            .into()
        },
        followed: "todos.remove(pick(§))",
    },
    Around {
        text: "save(...pick(§))",
        says: || {
            let fix = NoteId::SpreadInCall.with(["pick(§)"]);
            S068 { fix }.into()
        },
        followed: "save(pick(§))",
    },
    Around {
        text: "pick(§)?.done = true",
        says: || {
            let (found, before) = ("pick(§)?.done", "pick(§)");
            S155 {
                found,
                before,
                tested: before,
            }
            .into()
        },
        followed: "if (pick(§) != null) { close() }",
    },
    Around {
        text: "shown = [...new Set(pick(§))]",
        says: || {
            let fix = NoteId::WriteInstead.with(["pick(§).distinct()"]);
            S149 {
                word: "[...new Set(pick(§))]",
                fix,
            }
            .into()
        },
        followed: "shown = pick(§).distinct()",
    },
    Around {
        text: "match (plan) { Pro p if pick(§) => save(); _ => close() }",
        says: || {
            let quoted = |sign| NoteId::Quoted.with([sign]);
            S020 {
                expected: quoted("=>"),
                found: quoted("if"),
                fix: NoteId::WriteTheIfAfterTheArrow.with(["Pro p => if (pick(§)) …"]),
            }
            .into()
        },
        followed: "match (plan) { Pro p => if (pick(§)) { save() }; _ => close() }",
    },
    Around {
        text: "shown = § if pick(§) else §",
        says: || {
            let fix = NoteId::WriteInstead.with(["if (pick(§)) § else §"]);
            S159 {
                word: "a if b else c",
                fix,
            }
            .into()
        },
        followed: "shown = if (pick(§)) § else §",
    },
];

/// Whether `error` is about the operator that `written` has, alone.
fn is_its_own(error: &Diag, written: &str) -> bool {
    written.contains(error.text.as_str())
}

#[test]
fn the_advice_around_an_operator_of_another_language_has_the_one_of_laros() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for around in &AROUND {
        let says = (around.says)();
        let (code, help) = (says.code(), says.help(&NoSource));
        for (written, meant) in WRITTEN {
            // A word of another language is made into no operator of the tree, so what holds it isn't
            // tested for the rest: that error comes once the word is gone.
            let is_a_word = ["in", "not in", "is not null"]
                .iter()
                .any(|word| written.contains(&format!(" {word}")));
            if code == Code::S155 && is_a_word {
                continue;
            }
            all += 1;
            let input = format!("{}\nend()\n", around.text.replace('§', written));
            // All that were found: where the operator stands before the other mistake, its own error is the
            // one shown.
            let found = check(Entry::Body, &input).found;
            let others: Vec<(Code, &str)> = found
                .iter()
                .filter(|error| !is_its_own(error, written))
                .map(|error| (error.code, error.fix.as_str()))
                .collect();
            let fix = help.replace('§', meant);
            if others != [(code, fix.as_str())] {
                wrong.push(format!("{input:?}\n  meant {fix:?}\n  {found:?}"));
            }
            let followed = format!("{}\nend()\n", around.followed.replace('§', meant));
            assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");
        }
    }
    assert_none(&wrong, all);
}

/// "`x not in tags`" is `!tags.has(x)`, whatever other word of Python's stands before the `in`.
#[test]
fn an_is_before_a_not_in_is_no_test_for_a_type() {
    let input = "shown = todo is not in todos\nend()\n";
    let found = check(Entry::Body, input).diags;
    let word = "is not in";
    let fix = NoteId::TestThatNoneHas.with(["todos", "todo"]);
    assert_eq!(found, [diag(S149 { word, fix }, at(input, word, 0), word)]);
}
