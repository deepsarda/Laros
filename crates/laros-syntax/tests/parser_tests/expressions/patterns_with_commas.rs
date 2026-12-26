//! Several patterns of one arm with commas between them, as Java and Kotlin write them.
//! "`Pattern = SinglePattern { "|" SinglePattern }`" (Language specification → Patterns → Grammar), so
//! Laros has `A | B => "z"`. It's one error at the first comma, whatever value stands behind the
//! patterns. The quick fix writes a `|` for each.

use laros_diagnostics::{messages::S071, words::Place};
use laros_syntax::SyntaxKind;

use super::arms_of_other_languages::{PLACES, places_on_lines};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

/// Several patterns with a `¦` right before each comma that stands between two.
const PATTERNS: [&str; 16] = [
    "A¦, B",
    "A¦, B¦, C",
    "A¦, B¦, C¦, D¦, E",
    "1¦, 2",
    "1¦, 2¦, 3",
    "-1¦, 1",
    "\"a\"¦, \"b\"",
    "\"a, b\"¦, \"c -> d\"¦, \"e: f\"",
    "true¦, null",
    "A(x)¦, B(x)",
    "A(x, y)¦, B(y, x)",
    "Status.Paid¦, Status.Sent",
    "User u¦, Admin u",
    "A | B¦, C",
    "A¦, B | C",
    "A ¦, B",
];

/// The values an arm may have, some with commas and signs of their own.
const VALUES: [&str; 6] = [
    "\"z\"",
    "\"a, b -> c\"",
    "save(a: 1, b)",
    "[a, b]",
    "{ save(a, b) }",
    "<p>a, b: c</p>",
];

/// The patterns that `marked` stands for, and what Laros has for them.
fn both(marked: &str) -> (String, String) {
    let right = marked.replace(" ¦,", "¦,").replace("¦,", " |");
    (marked.replace('¦', ""), right)
}

/// The error at the first comma of the patterns that `marked` stands for, which start at `start`. Its quick
/// fix writes what stands from the first comma to the last.
fn no_comma(start: usize, marked: &str) -> Diag {
    let (first, last) = marked
        .find('¦')
        .zip(marked.rfind('¦'))
        .expect("a comma's place");
    let from = start + first;
    let error = diag(S071::SeveralCases {}, from..from + 1, ",");
    let rest = &marked[first..];
    let end = last - first + "¦,".len();
    let end = end + usize::from(rest[end..].starts_with(' '));
    let written = rest[..end].replace("¦, ", " | ").replace("¦,", " | ");
    let commas = rest[..end].replace('¦', "").len();
    if commas == 1 {
        error.safe(&written)
    } else {
        error.safe_over(from..from + commas, &written)
    }
}

#[test]
fn patterns_with_commas_are_one_error_at_the_first_comma() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for marked in PATTERNS {
            let (patterns, right) = both(marked);
            for value in VALUES {
                let written = format!("{patterns} => {value}");
                let arm = format!("{right} => {value}");
                wrong.extend(differs(place, &written, &arm, |start| {
                    no_comma(start, marked)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * PATTERNS.len() * VALUES.len());
}

/// Swift's `case A, B:` is one arm of another language, so the error is the one at its `case`.
#[test]
fn patterns_with_commas_after_a_case_are_part_of_the_one_error_at_it() {
    let mut wrong = Vec::new();
    // `case -1` may also be a name less one, so what it says isn't settled.
    let after_a_case = PATTERNS
        .into_iter()
        .filter(|marked| !marked.starts_with('-'));
    for place in places_on_lines() {
        for marked in after_a_case.clone() {
            let (patterns, right) = both(marked);
            for value in VALUES {
                let written = format!("case {patterns}: {value}");
                let arm = format!("{right} => {value}");
                wrong.extend(differs(place, &written, &arm, |start| {
                    of_word("case", Place::Arm, start..start + "case".len())
                }));
            }
        }
    }
    let all = places_on_lines().count() * after_a_case.count() * VALUES.len();
    assert_none(&wrong, all);
}

/// The list may go on below its commas.
#[test]
fn patterns_with_commas_over_lines_are_one_error() {
    let mut wrong = Vec::new();
    let on_lines = PLACES
        .into_iter()
        .filter(|(_, text)| text.contains("\n  §"));
    // A comma inside a case or a string stays on its line.
    let lists = PATTERNS
        .into_iter()
        .filter(|marked| !marked.contains(['(', '"']));
    for place in on_lines.clone() {
        for marked in lists.clone() {
            let over_lines = marked.replace(", ", ",\n  ");
            let written = format!("{} => 1", both(&over_lines).0);
            let right = format!("{} => 1", both(marked).1);
            wrong.extend(differs(place, &written, &right, |start| {
                no_comma(start, &over_lines)
            }));
        }
    }
    assert_none(&wrong, on_lines.count() * lists.count());
}

#[test]
fn the_tree_of_patterns_with_commas_has_every_pattern_in_its_arm() {
    let input = concat!(
        "function string f(Status s) {\n",
        "  return match (s) {\n",
        "    Paid, Sent => \"a\"\n",
        "    1, 2, 3 => \"b\"\n",
        "    case Open: \"c\"\n",
        "    A(x), B(x) => x\n",
        "    _ => \"d\"\n",
        "  }\n",
        "}\n",
        "component C(Status s) {\n",
        "  <p>@match (s) {\n",
        "    \"a\", \"b\" => <b>a, b</b>\n",
        "    _ => <i>c</i>\n",
        "  }</p>\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |marked: &str| {
        let start = at(input, &format!("    {}", both(marked).0), 0).start + 4;
        no_comma(start, marked)
    };
    let checked = assert_parse(
        "patterns_with_commas",
        Entry::File,
        input,
        &[
            error("Paid¦, Sent"),
            error("1¦, 2¦, 3"),
            of_word("case", Place::Arm, at(input, "case", 0)),
            error("A(x)¦, B(x)"),
            error("\"a\"¦, \"b\""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
    assert_eq!(checked.count(SyntaxKind::OR_PAT), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// A comma in a case's fields, in a value or after a whole `match` is one that belongs there.
#[test]
fn commas_in_a_case_in_an_arms_value_and_after_a_match_have_no_error() {
    let input = concat!(
        "x = match (s) {\n",
        "  A(x, y) => g(x, y)\n",
        "  B | C => [1, 2]\n",
        "  D(_, z) | E(z, _) => { \"a\": z, \"b\": 1 }\n",
        "  _ => (number a, number b) => a\n",
        "}\n",
        "g(match (s) { A => 1; _ => 2 }, b)\n",
        "x = [match (s) { A => a; _ => b }, c]\n",
    );
    let checked = assert_parse("commas_beside_patterns", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 8);
    assert_eq!(checked.count(SyntaxKind::OR_PAT), 2);
}

/// "A comma between two match arms is a syntax error" (How to read this specification → Grammar
/// notation), and it has one pattern after it, with an arm's `=>`. What stands before it is the value of
/// the arm above, not a pattern.
#[test]
fn a_comma_between_two_arms_is_still_the_error_of_one() {
    for (arms, safe) in [
        ("A => 1, B => 2", ";"),
        ("A => b, C => 2", ";"),
        ("A => B, C(n) => n", ";"),
        ("\n  A => 1,\n  B => 2\n", ""),
        ("\n  A => b,\n  C(n) => n\n", ""),
    ] {
        let input = format!("x = match (s) {{ {arms} }}\ny = 2\n");
        let expected = diag(S071::BetweenCases {}, at(&input, ",", 0), ",").safe(safe);
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input:?}");
    }
}
