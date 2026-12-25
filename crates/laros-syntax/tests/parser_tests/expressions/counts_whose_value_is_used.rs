//! "**A `++` or a `--` whose value is used**, as in `g(i++)`, has to become two lines, since an assignment
//! has no value: "Write i += 1 on a line of its own, below this one, and use `i` here." For `++i` it's the
//! line above." And "**where nothing runs below the line, or not each time**, the advice says where it goes
//! instead" (Language specification → Lexical structure → Operators and punctuation).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `++` or `--` at `start`, with its `fix`.
pub(super) fn count_error(start: usize, op: &str, fix: &str) -> Diag {
    let name = if op == "++" { "increment" } else { "decrement" };
    diag(
        Code::S055,
        start..start + 2,
        op,
        &format!("`{op}` is JavaScript's, and Laros has no {name}"),
        fix,
    )
}

/// `+= 1` for `++`, and `-= 1` for `--`.
pub(super) fn assignment(op: &str, value: &str) -> String {
    format!("{value} {}= 1", &op[..1])
}

/// "Write i += 1 on a line of its own, below this one, and use `i` here."
pub(super) fn own_line(op: &str, value: &str, side: &str, used: &str) -> String {
    let line = assignment(op, value);
    format!("Write {line} on a line of its own, {side} this one, and use `{used}` here.")
}

/// What stands for `value++` once `value += 1` has run: `value - 1`.
fn before_the_count(op: &str, value: &str) -> String {
    let back = if op == "++" { "-" } else { "+" };
    format!("{value} {back} 1")
}

pub(super) const VALUES: [&str; 3] = ["i", "todo.at", "counts[0]"];

/// Texts with `§` where a value is used, in a statement that the next one runs after.
const GOES_ON: [&str; 12] = [
    "number first = §\nclose()\n",
    "first = §\nclose()\n",
    "first += §\nclose()\n",
    "first = 1 + §\nclose()\n",
    "g(§)\nclose()\n",
    "g(open, §, close)\nclose()\n",
    "g(at: §)\nclose()\n",
    "first = sizes[§]\nclose()\n",
    "sizes[§] = 1\nclose()\n",
    "first = [§, 2]\nclose()\n",
    "first = Todo { at: §, done: true }\nclose()\n",
    "first = \"at @{§}\"\nclose()\n",
];

/// The same where nothing runs below the line, or not each time.
const LEAVES: [&str; 10] = [
    "return §\n",
    "return g(§)\n",
    "raise Late(§)\n",
    "for (Todo todo of lists[§]) { close() }\n",
    "for (Todo todo of g(§)) {\n  close()\n}\nopen()\n",
    "if (ready) { return § }\n",
    "if (§ < 3) { close() }\n",
    "if (g(§)) { close() } else { open() }\n",
    "match (§) { 1 => close(); _ => open() }\n",
    // The block reads the variable once it has counted, with the line above as in JavaScript.
    "if (§ < 3) { close(i, todo.at, counts[0]) }\n",
];

/// What's wrong with each count in the `§` of each of `texts`, where `behind` is the advice for `i++`.
fn wrong_in(texts: &[&str], behind: impl Fn(&str, &str) -> String) -> Vec<String> {
    let mut wrong = Vec::new();
    for text in texts {
        for value in VALUES {
            for op in ["++", "--"] {
                let written = format!("{value}{op}");
                wrong.extend(differs((Entry::Body, text), &written, value, |start| {
                    count_error(start + value.len(), op, &behind(op, value))
                }));
                let written = format!("{op}{value}");
                wrong.extend(differs((Entry::Body, text), &written, value, |start| {
                    count_error(start, op, &own_line(op, value, "above", value))
                }));
            }
        }
    }
    wrong
}

#[test]
fn a_count_whose_value_is_used_is_told_the_two_lines_that_mean_the_same() {
    let wrong = wrong_in(&GOES_ON, |op, value| own_line(op, value, "below", value));
    assert_none(&wrong, GOES_ON.len() * VALUES.len() * 4);
}

#[test]
fn a_count_in_a_return_or_in_a_header_goes_above_with_its_old_value_used() {
    let wrong = wrong_in(&LEAVES, |op, value| {
        own_line(op, value, "above", &before_the_count(op, value))
    });
    assert_none(&wrong, LEAVES.len() * VALUES.len() * 4);
}

/// With `i` at 2, `5 - i++` is 3. With `i += 1` above it that's `5 - (i - 1)`, and `5 - i - 1` is 1.
#[test]
fn the_old_value_of_a_count_stands_in_parentheses_beside_an_operator_that_would_split_it() {
    let texts = [
        "return 5 - §\n",
        "return § * 2\n",
        "return 10 / §\n",
        "if (5 - § > 2) { close() }\n",
    ];
    let wrong = wrong_in(&texts, |op, value| {
        let used = format!("({})", before_the_count(op, value));
        own_line(op, value, "above", &used)
    });
    assert_none(&wrong, texts.len() * VALUES.len() * 4);
    let texts = ["return § + 5\n", "return § - 5\n", "return § > 5\n"];
    let wrong = wrong_in(&texts, |op, value| {
        own_line(op, value, "above", &before_the_count(op, value))
    });
    assert_none(&wrong, texts.len() * VALUES.len() * 4);
}

/// "In a `while`'s header it goes into the loop", whose test then has the value that JavaScript's has:
/// the one before the first line of the block for `i++`, and the one after it for `++i`.
#[test]
fn a_count_in_a_whiles_header_goes_into_the_loop() {
    let mut wrong = Vec::new();
    let texts = [
        "while (§ < 3) { close() }\nopen()\n",
        // The block may read the variable: it does after the line, as after JavaScript's test.
        "while (g(§) < 3) {\n  close(i, todo.at, counts[0])\n}\nopen()\n",
    ];
    for text in texts {
        for value in VALUES {
            for op in ["++", "--"] {
                let line = assignment(op, value);
                let fix = |used: &str| {
                    format!(
                        "Write {line} as the first line of the loop's block, and use `{used}` here."
                    )
                };
                let written = format!("{value}{op}");
                wrong.extend(differs((Entry::Body, text), &written, value, |start| {
                    count_error(start + value.len(), op, &fix(value))
                }));
                let counted = format!("{value} {} 1", &op[..1]);
                let written = format!("{op}{value}");
                wrong.extend(differs((Entry::Body, text), &written, value, |start| {
                    count_error(start, op, &fix(&counted))
                }));
            }
        }
    }
    assert_none(&wrong, texts.len() * VALUES.len() * 4);
}

/// "**Where a condition decides whether it runs, a statement keeps the condition**: `open && count++` is
/// `if (open) { count += 1 }`, and `open || count++` the same with `!open`."
#[test]
fn a_count_behind_a_condition_as_a_statement_is_told_the_if() {
    let mut wrong = Vec::new();
    let places = [
        "§\nclose()\n",
        "close()\n§;\nclose()\n",
        "if (ready) { § }\nclose()\n",
        "listen(() => {\n  §\n})\nclose()\n",
    ];
    let rows = [
        ("open && ", "open"),
        ("open || ", "!open"),
        ("todo.open && ", "todo.open"),
        ("check() || ", "!check()"),
        ("!open && ", "!open"),
        ("left > 1 && ", "left > 1"),
        ("left > 1 || ", "!(left > 1)"),
        ("open && ready && ", "open && ready"),
        ("open || ready || ", "!(open || ready)"),
        ("(open || ready) && ", "open || ready"),
        ("open && !ready && ", "open && !ready"),
        // Two times "not" is none.
        ("!open || ", "open"),
        ("!check() || ", "check()"),
    ];
    for text in places {
        for (before, test) in rows {
            for op in ["++", "--"] {
                let right = format!("if ({test}) {{ {} }}", assignment(op, "count"));
                for (written, behind) in [
                    (format!("{before}count{op}"), "count".len()),
                    (format!("{before}{op}count"), 0),
                ] {
                    wrong.extend(differs((Entry::Body, text), &written, &right, |start| {
                        let start = start + before.len() + behind;
                        count_error(start, op, &format!("Write {right}."))
                    }));
                }
            }
        }
    }
    assert_none(&wrong, places.len() * rows.len() * 4);
}

/// An arm holds an assignment only in braces.
#[test]
fn a_count_as_an_arm_is_told_the_assignment_in_braces() {
    let mut wrong = Vec::new();
    let text = "match (state) {\n  Open => §\n  _ => close()\n}\nclose()\n";
    for op in ["++", "--"] {
        let right = format!("{{ {} }}", assignment(op, "count"));
        wrong.extend(differs(
            (Entry::Body, text),
            &format!("count{op}"),
            &right,
            |start| count_error(start + "count".len(), op, &format!("Write {right}.")),
        ));
    }
    assert_none(&wrong, 2);
}

/// A line beside an element would be text on the page, so in markup the advice names another place, and
/// where a function is wanted it writes one.
#[test]
fn a_count_in_markup_goes_where_the_value_changes() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (text, is_handler) in [
        ("<p>@{§}</p>\n<i>below</i>\n", false),
        ("<p>at @{g(§)}</p>\n<i>below</i>\n", false),
        ("<p class=@{§}>text</p>\n<i>below</i>\n", false),
        ("<p class=\"at-@{§}\">text</p>\n<i>below</i>\n", false),
        ("<Card at=@{§} />\n<i>below</i>\n", false),
        ("<button on:click=@{§}>text</button>\n<i>below</i>\n", true),
    ] {
        for value in VALUES {
            for op in ["++", "--"] {
                let line = assignment(op, value);
                let (fix, right) = if is_handler {
                    (format!("Write () => {line}."), format!("() => {line}"))
                } else {
                    let fix = format!(
                        "Use `{value}` here, and write {line} where it changes, like in an `on:` \
                         handler."
                    );
                    (fix, value.to_owned())
                };
                for (written, before) in [
                    (format!("{value}{op}"), value.len()),
                    (format!("{op}{value}"), 0),
                ] {
                    all += 1;
                    wrong.extend(differs((Entry::Content, text), &written, &right, |start| {
                        count_error(start + before, op, &fix)
                    }));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// Each advice, followed: the lines have no error where it puts them.
#[test]
fn the_lines_that_a_count_is_told_are_correct_code() {
    let mut followed = Vec::new();
    for text in GOES_ON {
        let line = text.replace('§', "i");
        let (first, below) = line.split_once('\n').expect("a line below");
        followed.push(format!("{first}\ni += 1\n{below}"));
        followed.push(format!("i += 1\n{first}\n{below}"));
    }
    for text in LEAVES {
        followed.push(format!("i += 1\n{}", text.replace('§', "i - 1")));
        followed.push(format!("i += 1\n{}", text.replace('§', "i")));
    }
    followed.push("while (i < 3) {\n  i += 1\n  close()\n}\n".to_owned());
    followed.push("while (i + 1 < 3) {\n  i += 1\n  close()\n}\n".to_owned());
    followed.push("while (i > 0) {\n  i -= 1\n  close()\n}\n".to_owned());
    for input in followed {
        assert_eq!(check(Entry::Body, &input).diags, [], "{input:?}");
    }
}

/// Programs worked out by hand, with `i` at 1 and `xs` holding 10, 20 and 30. Each advice gives what
/// JavaScript gives.
#[test]
fn a_followed_advice_gives_what_javascript_gives() {
    for (input, fix, followed) in [
        // `first` is `xs[1]`, so 20, and `i` is 2 below it.
        (
            "first = xs[i++]\nclose(i)\n",
            own_line("++", "i", "below", "i"),
            "first = xs[i]\ni += 1\nclose(i)\n",
        ),
        // `first` is `xs[2]`, so 30, and `i` is 2.
        (
            "first = xs[++i]\nclose(i)\n",
            own_line("++", "i", "above", "i"),
            "i += 1\nfirst = xs[i]\nclose(i)\n",
        ),
        // It gives `xs[1]`, so 20, and leaves `i` at 2.
        (
            "return xs[i++]\n",
            own_line("++", "i", "above", "i - 1"),
            "i += 1\nreturn xs[i - 1]\n",
        ),
        // 1 is below 2, so it calls `close(2)`.
        (
            "if (i++ < 2) { close(i) }\n",
            own_line("++", "i", "above", "i - 1"),
            "i += 1\nif (i - 1 < 2) { close(i) }\n",
        ),
        // It calls `close(2)` and `close(3)`.
        (
            "while (i++ < 3) { close(i) }\n",
            "Write i += 1 as the first line of the loop's block, and use `i` here.".to_owned(),
            "while (i < 3) { i += 1; close(i) }\n",
        ),
    ] {
        let error = count_error(at(input, "++", 0).start, "++", &fix);
        assert_eq!(check(Entry::Body, input).diags, [error], "{input:?}");
        assert_eq!(check(Entry::Body, followed).diags, [], "{followed:?}");
    }
}

#[test]
fn the_tree_of_counts_whose_value_is_used() {
    let input = concat!(
        "g(i++)\n",
        "first = sizes[--todo.at]\n",
        "while (left-- > 0) { close() }\n",
        "count++\n",
        "return next++\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "counts_whose_value_is_used",
        Entry::Body,
        input,
        &[
            count_error(start("++)"), "++", &own_line("++", "i", "below", "i")),
            count_error(
                start("--todo"),
                "--",
                &own_line("--", "todo.at", "above", "todo.at"),
            ),
            count_error(
                start("-- > 0"),
                "--",
                "Write left -= 1 as the first line of the loop's block, and use `left` here.",
            ),
            count_error(start("++\nreturn"), "++", "Write count += 1."),
            count_error(
                at(input, "next++", 0).end - 2,
                "++",
                &own_line("++", "next", "above", "next - 1"),
            ),
        ],
    );
}
