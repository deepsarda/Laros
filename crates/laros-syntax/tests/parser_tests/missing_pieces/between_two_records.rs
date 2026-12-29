//! A comma that's missing between two records of a list or a call. The first one's `}` ends it, so what
//! follows is the next record, and "a run of broken text is one error, never one per token" (Compiler →
//! 10. The front end → The parser → Recovery, item 1). A list that never closes still ends at a `{`,
//! which opens the block behind its header.

use laros_syntax::SyntaxKind;

use super::said;
use super::said::Place::{After, Here};
use super::{Fix, assert_all_right, edited, wrong_errors, wrong_in};
use crate::around::around;
use crate::{Diag, Entry, assert_parse, behind, check, diag};

/// Where records stand beside each other.
const PLACES: [(Entry, &str); 6] = [
    (Entry::Body, "x = [§]\nend()\n"),
    (Entry::Body, "x = [\n  §\n]\nend()\n"),
    (
        Entry::File,
        "List<Todo> all = [\n  §\n]\nrecord Below { string s }\n",
    ),
    (Entry::Body, "save(§)\nend()\n"),
    (Entry::Body, "save(\n  §\n)\nend()\n"),
    (
        Entry::Content,
        "<div><Table columns=@{[ § ]} rows=@{b} /><p>c</p></div>",
    ),
];

/// Records, each an `R`, with a comma missing at each `«»`, and with every comma. The records behind a `«»`,
/// up to the next comma, are in its error, so there's none between them.
const ROWS: [(&str, &str); 5] = [
    ("R«» R", "R, R"),
    ("R«» R R", "R, R, R"),
    ("R, R«» R", "R, R, R"),
    ("R«» R, R", "R, R, R"),
    ("R«» R, R«» R", "R, R, R, R"),
];

/// Each error stands behind the record before it, and the code around the records stays. `laros fix` writes
/// one comma after the other, until none is missing. A line shows one error, so a row with two is only tried
/// over lines.
#[test]
fn a_comma_missing_between_two_records_is_one_error_behind_the_first() {
    let mut tried = Vec::new();
    for place in PLACES {
        for record in ["{ id: 1, title: \"a\" }", "Todo { id: 1, title: \"a\" }"] {
            for (marked, whole) in ROWS {
                for between in [" ", "\n  "] {
                    if between == " " && marked.matches("«»").count() > 1 {
                        continue;
                    }
                    let write = |row: &str| row.replace(' ', between).replace('R', record);
                    tried.push(wrong_commas(place, &write(marked), &write(whole)));
                }
            }
        }
    }
    assert_all_right(tried);
}

/// What's wrong with the records `marked` in the `§` of `place`, if anything. `whole` has every comma.
fn wrong_commas((entry, place): (Entry, &str), marked: &str, whole: &str) -> Option<String> {
    let start = place.find('§').expect("a place for the records");
    let mark = "«»".len();
    let commas = marked
        .match_indices("«»")
        .enumerate()
        .map(|(nth, (at, _))| {
            let end = start + at - nth * mark;
            diag(said::a_comma(Here), end..end, "").safe(",")
        });
    let expected: Vec<Diag> = commas.collect();
    let records = marked.replace("«»", "");
    let input = place.replace('§', &records);
    let checked = check(entry, &input);
    let right = place.replace('§', whole);
    let meant = check(entry, &right);
    assert_eq!(meant.diags, [], "{right:?}");
    let same_around = around(&checked.root(), &(start..start + records.len()))
        == around(&meant.root(), &(start..start + whole.len()));
    if checked.diags != expected || !same_around {
        return Some(format!("{input:?}\n  {:?}", checked.diags));
    }
    let mut fixed = input.clone();
    for _ in 0..whole.matches("},").count() {
        if let Some(error) = check(entry, &fixed).diags.first() {
            fixed = edited(&fixed, error).expect("a comma to write");
        }
    }
    (fixed != right).then(|| format!("{input:?}: `laros fix` makes {fixed:?} of it"))
}

/// The records up to the next comma are one error node, and the ones around it are whole.
#[test]
fn tree_of_records_with_no_comma_between_them() {
    let input = "x = [\n  { a: 1 }\n  { a: 2 }\n  Todo { a: 3 },\n  { a: 4 }\n]\ny = 1\n";
    let end = behind(input, "}", 0);
    let checked = assert_parse(
        "records_of_a_list_with_no_comma",
        Entry::Body,
        input,
        &[diag(said::a_comma(Here), end, "").safe(",")],
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 2);
}

/// Braces that start with a statement may be the body of a lambda without its `=>`, so no quick fix writes a
/// `,` in front of them.
#[test]
fn a_comma_missing_before_a_body_has_no_quick_fix() {
    let cases = [
        ("items.map((t)«» { return t })\nend()\n", Here),
        ("f(a«» {\n  b()\n})\nend()\n", After("a")),
        ("every(5s«» { a() })\nend()\n", After("5s")),
    ];
    assert_all_right(
        cases.map(|(text, place)| wrong_errors(Entry::Body, text, &said::a_comma(place), Fix::No)),
    );
}

/// Brackets that never close end at the `{` of the block behind them, and at the line below the records.
#[test]
fn brackets_left_open_above_a_block_or_a_line_are_still_what_the_error_marks() {
    let open = said::never_closed;
    assert_all_right(
        [
            (
                (Entry::Body, "§ {\n  h(n)\n}\nend()\n"),
                ("if «(»ok(n)", "if (ok(n))"),
                open("("),
                Fix::To("if (ok(n))"),
            ),
            (
                (Entry::File, "§ {\n  h(a)\n}\nrecord Below { string s }\n"),
                ("function void f«(»number a", "function void f(number a)"),
                open("("),
                Fix::To("function void f(number a)"),
            ),
            (
                (Entry::Body, "x = §\nh()\nend()\n"),
                ("«[»\n{ a: 1 }", "[\n{ a: 1 }]"),
                open("["),
                Fix::Any,
            ),
            (
                (Entry::Body, "x = §\nh()\nend()\n"),
                (
                    "«[»\n  { a: 1 },\n  { a: 2 }",
                    "[\n  { a: 1 },\n  { a: 2 }]",
                ),
                said::never_closed_above("[", 4),
                Fix::No,
            ),
        ]
        .map(|(place, texts, says, fix)| wrong_in(place, texts, &says, fix)),
    );
}
