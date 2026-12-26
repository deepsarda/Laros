//! "**A `++` or a `--` whose value is used**, as in `g(i++)`, has the same message", and "`laros fix` writes
//! `count += 1` only where `count++` is a whole statement, or all of a lambda's body" (Language specification
//! → Lexical structure → Operators and punctuation). So wherever a value stands, a count is one error with
//! no edit, and what stands around it is read as if the value stood there alone.

use laros_diagnostics::messages::S059;
use laros_diagnostics::words::Place::Behind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

const VALUES: [&str; 3] = ["i", "todo.at", "counts[0]"];

/// Texts with `§` where a value is used, in a statement that the next one runs after.
const IN_A_STATEMENT: [&str; 12] = [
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
const IN_A_HEADER_OR_AT_THE_END: [&str; 12] = [
    "return §\n",
    "return g(§)\n",
    "raise Late(§)\n",
    "for (Todo todo of lists[§]) { close() }\n",
    "for (Todo todo of g(§)) {\n  close()\n}\nopen()\n",
    "if (ready) { return § }\n",
    "if (§ < 3) { close() }\n",
    "if (g(§)) { close() } else { open() }\n",
    "match (§) { 1 => close(); _ => open() }\n",
    // The block may read the variable too.
    "if (§ < 3) { close(i, todo.at, counts[0]) }\n",
    "while (§ < 3) { close() }\nopen()\n",
    "while (g(§) < 3) {\n  close(i, todo.at, counts[0])\n}\nopen()\n",
];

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
    "first = \"at @{if (open) § else 0}\"\nclose()\n",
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
    "g(§, ¤)\nclose()\n",
    "g(¤, §)\nclose()\n",
    "g(at: ¤, to: §)\nclose()\n",
    "g(§, () => ¤)\nclose()\n",
    "first = § + ¤\nclose()\n",
    "number first = ¤ * §\nclose()\n",
    "first = [¤, §]\nclose()\n",
    "first = \"@{§} of @{¤}\"\nclose()\n",
    "sizes[¤] = §\nclose()\n",
    "sizes[§] = ¤\nclose()\n",
    "¤ = §\nclose()\n",
    "¤ += §\nclose()\n",
    "return g(§, ¤)\n",
    "if (§ < 3 && ¤ > 0) { close() }\n",
];

/// Texts with `§` where a lambda's body stands.
const LAMBDAS: [(Entry, &str); 9] = [
    (Entry::Body, "g(() => §)\nclose()\n"),
    (Entry::Body, "g(open, (number n) => §)\nclose()\n"),
    (Entry::Body, "first = sizes.map((number n) => §)\nclose()\n"),
    (Entry::Body, "return sizes.map((number n) => §)\n"),
    (Entry::Body, "g(() => h((number n) => §))\nclose()\n"),
    (Entry::Body, "g((number n) => §).close()\n"),
    (Entry::Body, "g((number n) => { h(§) })\nclose()\n"),
    (
        Entry::Body,
        "g((number n) => {\n  h(§)\n  close()\n})\nclose()\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{() => §}>text</button>\n<i>below</i>\n",
    ),
];

/// What's wrong with each count of one of `values` in the `§` of each of `places`, where the right code
/// is what `right` gives for the value. Each `¤` stands for the value itself.
fn wrong_in<'a>(
    places: impl IntoIterator<Item = (Entry, &'a str)>,
    values: &[&str],
    right: impl Fn(&str) -> String,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for (entry, text) in places {
        for value in values {
            let text = text.replace('¤', value);
            for op in ["++", "--"] {
                for (written, before) in [
                    (format!("{value}{op}"), value.len()),
                    (format!("{op}{value}"), 0),
                ] {
                    wrong.extend(differs((entry, &text), &written, &right(value), |start| {
                        let sign = start + before;
                        of_word(op, Behind, sign..sign + 2)
                    }));
                }
            }
        }
    }
    wrong
}

#[test]
fn a_count_whose_value_is_used_is_one_error_with_no_edit() {
    let texts = [
        &IN_A_STATEMENT[..],
        &IN_A_HEADER_OR_AT_THE_END,
        &DECIDED,
        &READ_AGAIN,
    ]
    .concat();
    let places = texts.iter().map(|text| (Entry::Body, *text));
    let wrong = wrong_in(places, &VALUES, str::to_owned);
    assert_none(&wrong, texts.len() * VALUES.len() * 4);
}

/// An `if` stands for the whole statement: what a condition decides on is no statement by itself. An arm
/// holds an assignment only in braces, so an edit would bring another error there.
#[test]
fn a_count_behind_a_condition_or_as_an_arm_is_one_error_with_no_edit() {
    let texts = [
        "open && §\nclose()\n",
        "close()\nopen || §;\nclose()\n",
        "if (ready) { check() || § }\nclose()\n",
        "listen(() => {\n  left > 1 && §\n})\nclose()\n",
        "(open || ready) && !done && §\nclose()\n",
        "match (state) {\n  Open => §\n  _ => close()\n}\nclose()\n",
        "match (state) { Open => open && §; _ => close() }\nclose()\n",
    ];
    let places = texts.map(|text| (Entry::Body, text));
    let wrong = wrong_in(places, &VALUES, str::to_owned);
    assert_none(&wrong, texts.len() * VALUES.len() * 4);
}

/// Markup only shows values, and an event's attribute wants a function.
#[test]
fn a_count_in_markup_is_one_error_with_no_edit() {
    let places = [
        "<p>@{§}</p>\n<i>below</i>\n",
        "<p>at @{g(§)}</p>\n<i>below</i>\n",
        "<p class=@{§}>text</p>\n<i>below</i>\n",
        "<p class=\"at-@{§}\">text</p>\n<i>below</i>\n",
        "<Card at=@{§} />\n<i>below</i>\n",
        "<button on:click=@{§}>text</button>\n<i>below</i>\n",
    ]
    .map(|text| (Entry::Content, text));
    let wrong = wrong_in(places, &VALUES, str::to_owned);
    assert_none(&wrong, places.len() * VALUES.len() * 4);
}

#[test]
fn a_used_count_in_a_lambda_is_one_error_with_no_edit() {
    let bodies = [
        "sizes[§]",
        "g(§)",
        "§ + 1",
        "[§, 2]",
        "Todo { at: § }",
        "open && §",
        "if (open) § else 0",
        "g(§, n)",
    ];
    let mut wrong = Vec::new();
    for body in bodies {
        for (entry, text) in LAMBDAS {
            let text = text.replace('§', body);
            wrong.extend(wrong_in([(entry, &text[..])], &["n"], str::to_owned));
        }
    }
    assert_none(&wrong, bodies.len() * LAMBDAS.len() * 4);
}

/// The second one shows on a line of its own.
#[test]
fn two_counts_of_one_variable_in_a_statement_are_an_error_each() {
    for (input, first, second) in [
        ("first = i++ + i++\nclose()\n", "++", "++"),
        ("first = i++ +\n  i++\nclose()\n", "++", "++"),
        ("g(i--, i++)\nclose()\n", "--", "++"),
        ("g(i--,\n  i++)\nclose()\n", "--", "++"),
        ("return g(i++, i--)\n", "++", "--"),
        ("return g(i++,\n  i--)\n", "++", "--"),
    ] {
        let nth = usize::from(first == second);
        let both = [
            of_word(first, Behind, at(input, first, 0)),
            of_word(second, Behind, at(input, second, nth)),
        ];
        let checked = check(Entry::Body, input);
        assert_eq!(checked.found, both, "{input:?}");
        let shown = if input.contains("\n  ") { 2 } else { 1 };
        assert_eq!(checked.diags, both[..shown], "{input:?}");
    }
}

/// The ternary's own advice shows `…` for the count, which keeps its own error on a line of its own.
#[test]
fn a_count_in_a_ternarys_value_is_left_out_of_its_advice() {
    let mut wrong = Vec::new();
    let rows = [
        (
            "return i < n ? §xs[i++] : null",
            "if (i < n) … else null",
            "++",
        ),
        ("first = open ? §count++ : 0", "if (open) … else 0", "++"),
        ("first = open ? §--count : 0", "if (open) … else 0", "--"),
        ("first = open ? 0 : §count--", "if (open) 0 else …", "--"),
        ("g(open ? §count++ : 0)", "if (open) … else 0", "++"),
        (
            "first = open ? 0 : ready ? §count++ : 1",
            "if (open) 0 else if (ready) … else 1",
            "++",
        ),
    ];
    for (statement, choice, op) in rows {
        for line_break in ["", "\n  "] {
            let input = format!("{}\nclose()\n", statement.replace('§', line_break));
            let ternary = diag(S059 { instead: choice }, at(&input, "?", 0), "?");
            let mut expected: Vec<Diag> = vec![ternary];
            if !line_break.is_empty() {
                expected.push(of_word(op, Behind, at(&input, op, 0)));
            }
            let found = check(Entry::Body, &input).diags;
            if found != expected {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, rows.len() * 2);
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
    let count = |op: &str, nth| of_word(op, Behind, at(input, op, nth));
    assert_parse(
        "counts_whose_value_is_used",
        Entry::Body,
        input,
        &[
            count("++", 0),
            count("--", 0),
            count("--", 1),
            count("++", 1).safe(" += 1"),
            count("++", 2),
        ],
    );
}
