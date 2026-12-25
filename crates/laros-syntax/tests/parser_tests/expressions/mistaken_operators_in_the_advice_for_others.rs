//! A mistake around an operator of another language has advice that repeats the operator's two sides.
//! "Where one stands as the operator, it's one compile error there" (Language specification → Lexical
//! structure → Operators and punctuation), and what an advice writes "has to compile" (Declarations → The
//! order of parts), so the advice around it has Laros's operator. That's so for a call that stands for a
//! statement, a spread's argument, a test for `null`, a list made with a `Set`, an arm's condition and
//! Python's `a if b else c`.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, check};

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
    code: Code,
    fix: &'static str,
    followed: &'static str,
}

const AROUND: [Around; 6] = [
    Around {
        text: "delete todos[pick(§)]",
        code: Code::S159,
        fix: "Write todos.remove(pick(§)).",
        followed: "todos.remove(pick(§))",
    },
    Around {
        text: "save(...pick(§))",
        code: Code::S068,
        fix: "Write each argument, or let the function take a list and pass pick(§).",
        followed: "save(pick(§))",
    },
    Around {
        text: "pick(§)?.done = true",
        code: Code::S155,
        fix: "Test the value first, like `if (pick(§) != null)`, and write `.` there.",
        followed: "if (pick(§) != null) { close() }",
    },
    Around {
        text: "shown = [...new Set(pick(§))]",
        code: Code::S149,
        fix: "Write `pick(§).distinct()` instead.",
        followed: "shown = pick(§).distinct()",
    },
    Around {
        text: "match (plan) { Pro p if pick(§) => save(); _ => close() }",
        code: Code::S020,
        fix: "Write the `if` after the `=>`, like `Pro p => if (pick(§)) …`.",
        followed: "match (plan) { Pro p => if (pick(§)) { save() }; _ => close() }",
    },
    Around {
        text: "shown = § if pick(§) else §",
        code: Code::S159,
        fix: "Write `if (pick(§)) § else §` instead.",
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
        for (written, meant) in WRITTEN {
            // A word of another language is made into no operator of the tree, so what holds it isn't
            // tested for the rest: that error comes once the word is gone.
            let is_a_word = ["in", "not in", "is not null"]
                .iter()
                .any(|word| written.contains(&format!(" {word}")));
            if around.code == Code::S155 && is_a_word {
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
            let fix = around.fix.replace('§', meant);
            if others != [(around.code, fix.as_str())] {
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
    let fixes: Vec<&str> = found.iter().map(|error| error.fix.as_str()).collect();
    assert_eq!(
        fixes,
        ["Write !todos.has(todo). In a text, write !todos.includes(todo)."],
        "{found:?}"
    );
}
