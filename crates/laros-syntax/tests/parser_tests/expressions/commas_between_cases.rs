//! Commas in a `match`. "Arms are items on lines" (Language specification → How to read this
//! specification → Grammar notation), so there's none between two cases, and one error for all of them in
//! the whole `match`, as in ten lines that each end in one. A `|` stands between several cases in front of
//! one arrow (Patterns → Grammar), and a comma there is another mistake, with a message of its own.

use laros_diagnostics::{Message, messages::S071};

use crate::{Diag, Entry, check, diag};

/// `marked` without its `«»`, and where each of what it marks starts.
fn unmarked(marked: &str) -> (String, Vec<usize>) {
    let mut text = String::with_capacity(marked.len());
    let mut starts = Vec::new();
    for c in marked.chars() {
        match c {
            '«' => starts.push(text.len()),
            '»' => {}
            c => text.push(c),
        }
    }
    (text, starts)
}

/// The error `says` at the comma at `start`.
fn at_comma(says: impl Into<Message>, start: usize) -> Diag {
    diag(says, start..start + 1, ",")
}

/// `input` as the safe quick fix of `error` leaves it.
#[track_caller]
fn mended(input: &str, error: &Diag) -> String {
    let written = error.safe.as_deref().expect("a safe quick fix");
    let mut text = input.to_owned();
    text.replace_range(error.over.clone().unwrap_or(error.at.clone()), written);
    text
}

/// The same error without its quick fix.
fn without_fix(error: &Diag) -> Diag {
    Diag {
        safe: None,
        over: None,
        ..error.clone()
    }
}

/// Asserts that `input` has only the error `says`, at the comma at `start`, and that its safe quick fix
/// leaves `right`, which has none.
#[track_caller]
fn assert_mended(entry: Entry, input: &str, says: impl Into<Message>, start: usize, right: &str) {
    let checked = check(entry, input);
    let shown: Vec<Diag> = checked.diags.iter().map(without_fix).collect();
    assert_eq!(shown, [at_comma(says, start)], "{input:?}");
    assert_eq!(checked.found, checked.diags, "{input:?}");
    assert_eq!(mended(input, &checked.diags[0]), right, "{input:?}");
    assert_eq!(check(entry, right).found, [], "{right:?}");
}

/// A `match` with commas between its cases, the first one marked, and as the quick fix leaves it.
const BETWEEN_CASES: [(&str, &str); 14] = [
    (
        "match (a) {\n  1 => \"b\"«,»\n  2 => \"c\",\n  _ => \"d\",\n}",
        "match (a) {\n  1 => \"b\"\n  2 => \"c\"\n  _ => \"d\"\n}",
    ),
    (
        "match (a) {\n  1 => \"b\"«,»\n  _ => \"d\"\n}",
        "match (a) {\n  1 => \"b\"\n  _ => \"d\"\n}",
    ),
    (
        "match (a) { 1 => \"b\"«,» 2 => \"c\", _ => \"d\" }",
        "match (a) { 1 => \"b\"; 2 => \"c\"; _ => \"d\" }",
    ),
    (
        "match (a) { 1 => 2«,» _ => 3, }",
        "match (a) { 1 => 2; _ => 3 }",
    ),
    (
        "match (a) { 1 => 2«,»_ => 3 }",
        "match (a) { 1 => 2;_ => 3 }",
    ),
    // Only one of them has a comma.
    (
        "match (a) {\n  1 => 2\n  2 => 3«,»\n  _ => 4\n}",
        "match (a) {\n  1 => 2\n  2 => 3\n  _ => 4\n}",
    ),
    ("match (a) { _ => 4«,» }", "match (a) { _ => 4 }"),
    // Two on a line, and the next ones below.
    (
        "match (a) {\n  1 => 2«,» 2 => 3,\n  3 => 4, _ => 5\n}",
        "match (a) {\n  1 => 2; 2 => 3\n  3 => 4; _ => 5\n}",
    ),
    // Values and patterns with commas of their own.
    (
        "match (a) {\n  A(b, c) => f(b, c)«,»\n  B => [1, 2],\n  _ => { \"a\": 1, \"b\": 2 },\n}",
        "match (a) {\n  A(b, c) => f(b, c)\n  B => [1, 2]\n  _ => { \"a\": 1, \"b\": 2 }\n}",
    ),
    (
        "match (a) {\n  A => (number b, number c) => b«,»\n  _ => \"d, e\",\n}",
        "match (a) {\n  A => (number b, number c) => b\n  _ => \"d, e\"\n}",
    ),
    // Behind a block, where Rust needs none either.
    (
        "match (a) {\n  1 => {\n    f()\n    2\n  }«,»\n  _ => { 3 },\n}",
        "match (a) {\n  1 => {\n    f()\n    2\n  }\n  _ => { 3 }\n}",
    ),
    // With a comment behind the comma, and empty lines below.
    (
        "match (a) {\n  1 => 2«,» <!-- one, two -->\n\n  _ => 3,\n}",
        "match (a) {\n  1 => 2 <!-- one, two -->\n\n  _ => 3\n}",
    ),
    (
        "match (a) {\n  1 => <p>b, c</p>«,»\n  _ => <p>d</p>,\n}",
        "match (a) {\n  1 => <p>b, c</p>\n  _ => <p>d</p>\n}",
    ),
    (
        "match (a) {\n  1 | 2 => if (b) 1 else 2«,»\n  _ => 3,\n}",
        "match (a) {\n  1 | 2 => if (b) 1 else 2\n  _ => 3\n}",
    ),
];

/// Where a `match` stands.
const PLACES: [(Entry, &str); 7] = [
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "g(1, §, 2)\ny = 2\n"),
    (Entry::Body, "l.map((number n) => §)\ny = 2\n"),
    (Entry::Body, "§\ny = 2\n"),
    (
        Entry::File,
        "function string f(number a) {\n  return §\n}\nrecord R { string s }\n",
    ),
    (Entry::Content, "<p>@{§}, b</p>\n<i>c</i>"),
];

#[test]
fn all_commas_between_the_cases_of_a_match_are_one_error() {
    for (entry, place) in PLACES {
        for (wrong, right) in BETWEEN_CASES {
            let (input, starts) = unmarked(&place.replace('§', wrong));
            let right = place.replace('§', right);
            assert_mended(entry, &input, S071::BetweenCases {}, starts[0], &right);
        }
    }
}

/// The same with a statement as a case, which goes on until its line's end or the comma.
const BEHIND_STATEMENTS: [(&str, &str); 6] = [
    (
        "match (a) {\n  1 => return«,»\n  2 => t = 1,\n  _ => {},\n}",
        "match (a) {\n  1 => return\n  2 => t = 1\n  _ => {}\n}",
    ),
    (
        "match (a) {\n  1 => t += f(b, c)«,»\n  2 => return [b, c],\n  _ => return t\n}",
        "match (a) {\n  1 => t += f(b, c)\n  2 => return [b, c]\n  _ => return t\n}",
    ),
    (
        "match (a) {\n  1 => continue«,»\n  2 => break,\n  _ => while (b) { c() },\n}",
        "match (a) {\n  1 => continue\n  2 => break\n  _ => while (b) { c() }\n}",
    ),
    (
        "match (a) { 1 => return«,» 2 => return b, _ => t = 1 }",
        "match (a) { 1 => return; 2 => return b; _ => t = 1 }",
    ),
    (
        "match (a) { 1 => t = 1«,» 2 => t.b = 2, _ => {} }",
        "match (a) { 1 => t = 1; 2 => t.b = 2; _ => {} }",
    ),
    (
        "match (a) { 1 => break«,» _ => continue }",
        "match (a) { 1 => break; _ => continue }",
    ),
];

#[test]
fn all_commas_behind_the_statements_of_cases_are_one_error() {
    for (entry, place) in [PLACES[3], PLACES[4]] {
        for (wrong, right) in BEHIND_STATEMENTS {
            let (input, starts) = unmarked(&place.replace('§', wrong));
            let right = place.replace('§', right);
            assert_mended(entry, &input, S071::BetweenCases {}, starts[0], &right);
        }
    }
}

#[test]
fn ten_cases_with_commas_are_one_error() {
    let cases = |end: &str| -> String {
        (0..10)
            .map(|n| format!("  {n} => \"{n}\"{end}\n"))
            .collect()
    };
    let wrong = format!("x = match (a) {{\n{}  _ => \"b\"\n}}\ny = 2\n", cases(","));
    let right = format!("x = match (a) {{\n{}  _ => \"b\"\n}}\ny = 2\n", cases(""));
    let start = wrong.find(',').expect("a comma");
    assert_mended(Entry::Body, &wrong, S071::BetweenCases {}, start, &right);
}

/// Each `match` has an error of its own, also where one stands in another.
#[test]
fn a_match_in_a_match_has_its_own_error_for_its_commas() {
    let marked = "x = match (a) {\n  1 => match (b) {\n    2 => 3«,»\n    _ => 4,\n  }«,»\n  _ => 5,\n}\ny = match (c) {\n  1 => 2«,»\n  _ => 3\n}\n";
    let (input, starts) = unmarked(marked);
    let checked = check(Entry::Body, &input);
    let expected: Vec<Diag> = starts
        .into_iter()
        .map(|start| at_comma(S071::BetweenCases {}, start))
        .collect();
    let shown: Vec<Diag> = checked.diags.iter().map(without_fix).collect();
    assert_eq!(shown, expected);
    assert_eq!(checked.found.len(), 3);
}

/// The patterns in front of one arrow, their first comma marked, and what Laros writes.
const SEVERAL_CASES: [(&str, &str); 14] = [
    ("A«,» B", "A | B"),
    ("A«,» B, C", "A | B | C"),
    ("A«,»B", "A | B"),
    ("1«,» 2, 3", "1 | 2 | 3"),
    ("-1«,» 1", "-1 | 1"),
    ("\"a, b\"«,» \"c => d\"", "\"a, b\" | \"c => d\""),
    ("true«,» null", "true | null"),
    ("Plan.Free«,» Plan.Pro", "Plan.Free | Plan.Pro"),
    ("A | B«,» C", "A | B | C"),
    ("A(1, 2)«,» A(2, 1)", "A(1, 2) | A(2, 1)"),
    ("A(_)«,» B(_, _)", "A(_) | B(_, _)"),
    ("A(x)«,» B(x)", "A(x) | B(x)"),
    ("User u«,» Admin u", "User u | Admin u"),
    ("A«,»\n  B", "A |\n  B"),
];

/// Cases with § for the patterns, among others.
const AMONG_OTHERS: [&str; 5] = [
    "match (a) {\n  § => \"z\"\n  _ => \"y\"\n}",
    "match (a) {\n  0 => \"y\"\n  § => f(1, 2)\n}",
    "match (a) { § => \"z\"; _ => \"y\" }",
    "match (a) {\n  § => { f(1, 2) }\n}",
    "match (a) {\n  § => [1, 2]\n  Z(y, z) => [y, z]\n}",
];

#[test]
fn commas_between_several_cases_in_front_of_one_arrow_are_one_error_that_writes_the_bars() {
    for (wrong, right) in SEVERAL_CASES {
        for arms in AMONG_OTHERS {
            for (entry, place) in PLACES {
                let place = place.replace('§', arms);
                let (input, starts) = unmarked(&place.replace('§', wrong));
                let right = place.replace('§', right);
                let checked = check(entry, &input);
                let shown: Vec<Diag> = checked.diags.iter().map(without_fix).collect();
                assert_eq!(
                    shown,
                    [at_comma(S071::SeveralCases {}, starts[0])],
                    "{input:?}"
                );
                assert_eq!(checked.found, checked.diags, "{input:?}");
                // The blanks around a `|` are the reader's own.
                let mended = mended(&input, &checked.diags[0]);
                let blanks = |text: &str| text.replace([' ', '\n'], "");
                assert_eq!(blanks(&mended), blanks(&right), "{input:?}");
                assert_eq!(check(entry, &mended).found, [], "{mended:?}");
            }
        }
    }
}

/// The commas of the one kind have one error for the whole `match`, and those of the other one for each
/// arrow. A line shows its first.
#[test]
fn both_kinds_of_commas_in_one_match_have_an_error_each() {
    let marked =
        "x = match (a) {\n  A => 1«,»\n  B«,» C => 2,\n  D«,» E, F => 3,\n  _ => 4,\n}\ny = 2\n";
    let (input, starts) = unmarked(marked);
    let checked = check(Entry::Body, &input);
    let shown: Vec<Diag> = checked.diags.iter().map(without_fix).collect();
    let expected = [
        at_comma(S071::BetweenCases {}, starts[0]),
        at_comma(S071::SeveralCases {}, starts[1]),
        at_comma(S071::SeveralCases {}, starts[2]),
    ];
    assert_eq!(shown, expected);
    assert_eq!(checked.found.len(), 3);

    let (input, starts) = unmarked("x = match (a) { A => 1«,» B«,» C => 2, _ => 3 }\ny = 2\n");
    let checked = check(Entry::Body, &input);
    let shown: Vec<Diag> = checked.diags.iter().map(without_fix).collect();
    assert_eq!(shown, [at_comma(S071::BetweenCases {}, starts[0])]);
    let found: Vec<Diag> = checked.found.iter().map(without_fix).collect();
    let second = at_comma(S071::SeveralCases {}, starts[1]);
    assert_eq!(found, [shown[0].clone(), second]);
}

/// Commas that belong to a value, a pattern or to what the `match` stands in.
#[test]
fn a_comma_beside_a_match_or_inside_a_case_is_correct() {
    for input in [
        "f(match (a) { 1 => 2; _ => 3 }, 4)\n",
        "f(b: match (a) { 1 => 2; _ => 3 }, c: match (a) { 1 => 2; _ => 3 })\n",
        "x = [match (a) { 1 => 2; _ => 3 }, 4]\n",
        "x = { \"a\": match (a) { 1 => 2; _ => 3 }, \"b\": 4 }\n",
        "x = match (f(a, b)) {\n  A(c, d) => f(c, d)\n  B(_, c) | C(c, _) => [c, 1]\n  _ => { \"a\": 1, \"b\": 2 }\n}\n",
        "x = match (a) {\n  \"b, c\" => \"d, e\"\n  _ => (number b, number c) => b\n}\n",
        "x = match (a) {\n  1 => {\n    f(b, c)\n    f(\n      b,\n      c,\n    )\n  }\n  _ => R { b: 1, c: 2 }\n}\n",
    ] {
        assert_eq!(check(Entry::Body, input).found, [], "{input:?}");
    }
}
