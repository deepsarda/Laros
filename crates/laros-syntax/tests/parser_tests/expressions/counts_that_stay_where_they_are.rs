//! "**Where the value is used, and a condition decides or the statement reads or sets the variable once
//! more**, moving the count can change what the code does, as in `return i < n ? xs[i++] : null` and
//! `f(i++, i)`. So the advice doesn't say where it goes" (Language specification → Lexical structure →
//! Operators and punctuation).

use laros_diagnostics::Code;

use super::counts_whose_value_is_used::{VALUES, assignment, count_error, own_line};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// The advice that names no place, and no value to use instead.
fn no_place(op: &str, value: &str) -> String {
    let line = assignment(op, value);
    format!("Write {line} as a statement of its own: an assignment has no value.")
}

/// Texts with `§` where a condition decides whether the count runs.
const DECIDED: [&str; 21] = [
    "first = open && § > 0\nclose()\n",
    "first = open || § > 0\nclose()\n",
    "first = open && ready && § > 0\nclose()\n",
    "first = open && g(§)\nclose()\n",
    "first = other ?? §\nclose()\n",
    "first = todo?.move(§)\nclose()\n",
    "first = if (open) § else 0\nclose()\n",
    "first = if (open) 0 else g(§)\nclose()\n",
    "first = \"at ${if (open) § else 0}\"\nclose()\n",
    "g(open && § > 0)\nclose()\n",
    "return open && § > 0\n",
    "raise Late(if (open) § else 0)\n",
    "if (open && § < 3) { close() }\n",
    "if (open || § < 3) { close() }\n",
    "if (open) { close() } else if (§ < 3) { close() }\n",
    "while (open && § < 3) { close() }\n",
    "while (open || § < 3) { close() }\n",
    "for (Todo todo of if (open) lists[§] else rest) { close() }\n",
    "first = match (state) {\n  Open => §\n  _ => 0\n}\nclose()\n",
    "first = match (state) {\n  Open => g(§)\n  _ => 0\n}\nclose()\n",
    "match (state) {\n  Open => g(§)\n  _ => close()\n}\nclose()\n",
];

/// Texts that read or set the counted variable once more, where `¤` stands.
const READ_AGAIN: [&str; 14] = [
    // With `i` at 1, JavaScript calls `g(1, 2)`. With the line below it would be `g(1, 1)`.
    "g(§, ¤)\nclose()\n",
    "g(¤, §)\nclose()\n",
    "g(at: ¤, to: §)\nclose()\n",
    "g(§, () => ¤)\nclose()\n",
    "first = § + ¤\nclose()\n",
    "number first = ¤ * §\nclose()\n",
    "first = [¤, §]\nclose()\n",
    "first = \"${§} of ${¤}\"\nclose()\n",
    "sizes[¤] = §\nclose()\n",
    "sizes[§] = ¤\nclose()\n",
    // With `i` at 1 it stays 1 in JavaScript. With the line below it would be 2.
    "¤ = §\nclose()\n",
    "¤ += §\nclose()\n",
    "return g(§, ¤)\n",
    "if (§ < 3 && ¤ > 0) { close() }\n",
];

/// What's wrong with each count in the `§` of each of `texts`, whose advice names no place.
fn wrong_in(texts: &[&str]) -> Vec<String> {
    let mut wrong = Vec::new();
    for text in texts {
        for value in VALUES {
            let text = text.replace('¤', value);
            for op in ["++", "--"] {
                for (written, before) in [
                    (format!("{value}{op}"), value.len()),
                    (format!("{op}{value}"), 0),
                ] {
                    wrong.extend(differs((Entry::Body, &text), &written, value, |start| {
                        count_error(start + before, op, &no_place(op, value))
                    }));
                }
            }
        }
    }
    wrong
}

#[test]
fn a_used_count_that_a_condition_decides_on_is_told_no_place() {
    let wrong = wrong_in(&DECIDED);
    assert_none(&wrong, DECIDED.len() * VALUES.len() * 4);
}

#[test]
fn a_used_count_whose_variable_stands_there_once_more_is_told_no_place() {
    let wrong = wrong_in(&READ_AGAIN);
    assert_none(&wrong, READ_AGAIN.len() * VALUES.len() * 4);
}

/// Each count is the other one's second reading. It has its error on a line of its own.
#[test]
fn two_counts_of_one_variable_in_a_statement_are_each_told_no_place() {
    for (input, first, second) in [
        ("first = i++ + i++\nclose()\n", "++", "++"),
        ("first = i++ +\n  i++\nclose()\n", "++", "++"),
        ("g(i--, i++)\nclose()\n", "--", "++"),
        ("g(i--,\n  i++)\nclose()\n", "--", "++"),
        ("return g(i++, i--)\n", "++", "--"),
        ("return g(i++,\n  i--)\n", "++", "--"),
    ] {
        let nth = usize::from(first == second);
        let mut expected = vec![
            count_error(at(input, first, 0).start, first, &no_place(first, "i")),
            count_error(at(input, second, nth).start, second, &no_place(second, "i")),
        ];
        if !input.contains("\n  ") {
            expected.truncate(1);
        }
        assert_eq!(check(Entry::Body, input).diags, expected, "{input:?}");
    }
}

/// A member of another value, a field, an argument's name and a text only look like the variable, so
/// there the two lines still mean the same.
#[test]
fn a_used_count_beside_another_thing_of_its_name_is_still_told_the_line_below() {
    let mut wrong = Vec::new();
    let texts = [
        "g(§, todo.count)\nclose()\n",
        "g(count: §)\nclose()\n",
        "g(§, \"count\")\nclose()\n",
        "g(§, counts)\nclose()\n",
        "first = Todo { count: §, done: true }\nclose()\n",
        "todo.count = §\nclose()\n",
        "first = todo.count(§)\nclose()\n",
        // The next statement is another one.
        "g(§)\nclose(count)\n",
        "close(count)\ng(§)\nclose()\n",
    ];
    for text in texts {
        for op in ["++", "--"] {
            wrong.extend(differs(
                (Entry::Body, text),
                &format!("count{op}"),
                "count",
                |start| {
                    let start = start + "count".len();
                    count_error(start, op, &own_line(op, "count", "below", "count"))
                },
            ));
        }
    }
    assert_none(&wrong, texts.len() * 2);
}

/// A value that holds the variable has it too.
#[test]
fn a_used_count_of_a_member_beside_what_it_is_a_member_of_is_told_no_place() {
    let input = "g(todo.at++, todo)\nclose()\n";
    assert_eq!(
        check(Entry::Body, input).diags,
        [count_error(
            at(input, "++", 0).start,
            "++",
            &no_place("++", "todo.at")
        )]
    );
}

/// The ternary's own advice shows `…` for the count, which keeps its own error on a line of its own, below
/// the `§`. With `i` at 1 and `n` at 2, `return i < n ? xs[i++] : null` gives `xs[1]`: with `i += 1` above
/// it, it would give `null`.
#[test]
fn a_count_in_a_ternarys_value_is_told_no_place() {
    let row_with = |line_break: &str, statement: &str, choice: &str, op: &str, value: &str| {
        let statement = statement.replace('§', line_break);
        let input = format!("{statement}\nclose()\n");
        let ternary = diag(
            Code::S059,
            at(&input, "?", 0),
            "?",
            "`? :` is JavaScript's, and Laros has no such operator",
            &format!("Write {choice}."),
        );
        let count = count_error(at(&input, op, 0).start, op, &no_place(op, value));
        let found = check(Entry::Body, &input).diags;
        let mut expected: Vec<Diag> = vec![ternary, count];
        if line_break.is_empty() {
            expected.truncate(1);
        }
        (found != expected).then(|| format!("{input:?}\n  {found:?}"))
    };
    let row = |statement: &str, choice: &str, op: &str, value: &str| {
        ["", "\n  "].map(|line_break| row_with(line_break, statement, choice, op, value))
    };
    let wrong: Vec<_> = [
        row(
            "return i < n ? §xs[i++] : null",
            "if (i < n) … else null",
            "++",
            "i",
        ),
        row(
            "first = i < n ? §xs[i++] : null",
            "if (i < n) … else null",
            "++",
            "i",
        ),
        row(
            "first = open ? §count++ : 0",
            "if (open) … else 0",
            "++",
            "count",
        ),
        row(
            "first = open ? §--count : 0",
            "if (open) … else 0",
            "--",
            "count",
        ),
        row(
            "first = open ? 0 : §count--",
            "if (open) 0 else …",
            "--",
            "count",
        ),
        row(
            "first = next() ? §count++ : 0",
            "if (next()) … else 0",
            "++",
            "count",
        ),
        row(
            "first = first > 0 ? §count++ : 0",
            "if (first > 0) … else 0",
            "++",
            "count",
        ),
        row(
            "g(open ? §count++ : 0)",
            "if (open) … else 0",
            "++",
            "count",
        ),
        row(
            "raise Late(open ? §count++ : 0)",
            "if (open) … else 0",
            "++",
            "count",
        ),
        row(
            "first = open ? 0 : ready ? §count++ : 1",
            "if (open) 0 else if (ready) … else 1",
            "++",
            "count",
        ),
    ]
    .into_iter()
    .flatten()
    .flatten()
    .collect();
    assert_none(&wrong, 20);
}
