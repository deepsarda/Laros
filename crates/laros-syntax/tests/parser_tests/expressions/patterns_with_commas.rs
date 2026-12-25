//! Several patterns of one arm with commas between them, as Java and Kotlin write them.
//! "`Pattern = SinglePattern { "|" SinglePattern }`" (Language specification → Patterns → Grammar), so
//! Laros has `A | B => "z"`. It's one error at the first comma, which writes the whole arm: whoever
//! follows it keeps every pattern.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::arms_of_other_languages::PLACES;
use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The patterns with `¦` before their first comma, and what Laros has for them.
#[rustfmt::skip]
const PATTERNS: [(&str, &str); 16] = [
    ("A¦, B", "A | B"),
    ("A¦, B, C", "A | B | C"),
    ("A¦, B, C, D, E", "A | B | C | D | E"),
    ("1¦, 2", "1 | 2"),
    ("1¦, 2, 3", "1 | 2 | 3"),
    ("-1¦, 1", "-1 | 1"),
    ("\"a\"¦, \"b\"", "\"a\" | \"b\""),
    ("\"a, b\"¦, \"c -> d\", \"e: f\"", "\"a, b\" | \"c -> d\" | \"e: f\""),
    ("true¦, null", "true | null"),
    ("A(x)¦, B(x)", "A(x) | B(x)"),
    ("A(x, y)¦, B(y, x)", "A(x, y) | B(y, x)"),
    ("Status.Paid¦, Status.Sent", "Status.Paid | Status.Sent"),
    ("User u¦, Admin u", "User u | Admin u"),
    ("A | B¦, C", "A | B | C"),
    ("A¦, B | C", "A | B | C"),
    ("A¦ , B", "A | B"),
];

/// What may stand between the patterns and the arm's value.
const SIGNS: [&str; 3] = ["=>", "->", ":"];

/// The values an arm may have, some with commas and signs of their own.
const VALUES: [&str; 6] = [
    "\"z\"",
    "\"a, b -> c\"",
    "save(a: 1, b)",
    "[a, b]",
    "{ save(a, b) }",
    "<p>a, b: c</p>",
];

/// The error at the comma at `start`.
fn no_comma(start: usize, arm: &str) -> Diag {
    diag(
        Code::S020,
        start..start + 1,
        ",",
        "expected `=>`, found `,`",
        &format!("Write `{arm}` instead."),
    )
}

/// The patterns that `marked` stands for, and where their first comma is in them. The blank before a
/// comma is no part of it.
fn unmarked(marked: &str) -> (String, usize) {
    let (before, after) = marked.split_once('¦').expect("the first comma's place");
    let comma = before.len() + after.find(',').expect("the first comma");
    (format!("{before}{after}"), comma)
}

#[test]
fn patterns_with_commas_are_one_error_that_writes_the_arm_with_all_of_them() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (marked, right) in PATTERNS {
            let (patterns, comma) = unmarked(marked);
            for sign in SIGNS {
                for value in VALUES {
                    let written = if sign == ":" {
                        format!("{patterns}: {value}")
                    } else {
                        format!("{patterns} {sign} {value}")
                    };
                    let arm = format!("{right} => {value}");
                    wrong.extend(misleads(place, Slip::whole(&written, &arm), |start| {
                        no_comma(start + comma, &arm)
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * PATTERNS.len() * SIGNS.len() * VALUES.len();
    assert_none(&wrong, all);
}

/// Swift's `case A, B:` is one arm of another language, so the error is the one at its `case`, and it
/// writes every pattern.
#[test]
fn patterns_with_commas_after_a_case_are_part_of_the_one_error_at_it() {
    let mut wrong = Vec::new();
    // `case -1` may also be a name less one, so what it says isn't settled.
    let after_a_case = PATTERNS
        .into_iter()
        .filter(|(marked, _)| !marked.starts_with('-'));
    for place in PLACES {
        for (marked, right) in after_a_case.clone() {
            let (patterns, _) = unmarked(marked);
            for sign in [" =>", " ->", ":"] {
                for value in VALUES {
                    let written = format!("case {patterns}{sign} {value}");
                    let arm = format!("{right} => {value}");
                    wrong.extend(misleads(place, Slip::whole(&written, &arm), |start| {
                        diag(
                            Code::S159,
                            start..start + "case".len(),
                            "case",
                            "Laros has no `case`",
                            &format!("Write `{arm}` instead."),
                        )
                    }));
                }
            }
        }
    }
    let all = PLACES.len() * after_a_case.count() * 3 * VALUES.len();
    assert_none(&wrong, all);
}

/// The list may go on below its commas, and with a condition behind it. The `if` goes behind the
/// `=>`, as in any arm, and what it gives where the condition fails is the reader's to write.
#[test]
fn patterns_with_commas_over_lines_or_with_a_condition_are_one_error() {
    let mut wrong = Vec::new();
    let on_lines = PLACES
        .into_iter()
        .filter(|(_, text)| text.contains("\n  §"));
    for place in on_lines.clone() {
        for (marked, right) in PATTERNS {
            let (patterns, comma) = unmarked(marked);
            let written = format!("{} => 1", patterns.replace(", ", ",\n  "));
            let arm = format!("{right} => 1");
            // A comma inside a case or a string stays on its line.
            if !patterns.contains(['(', '"']) {
                wrong.extend(misleads(place, Slip::whole(&written, &arm), |start| {
                    no_comma(start + comma, &arm)
                }));
            }
            let written = format!("{patterns} if (n > 1) => 1");
            let slip = Slip {
                written: &written,
                shown: &format!("{right} => if (n > 1) …"),
                followed: &format!("{right} => if (n > 1) 1 else 2"),
            };
            wrong.extend(misleads(place, slip, |start| {
                no_comma(start + comma, slip.shown)
            }));
        }
    }
    assert_none(&wrong, on_lines.count() * PATTERNS.len() * 2);
}

/// The first token of another language's arm that no arm of Laros has, and its advice.
fn no_such_arm(input: &str, written: &str, wrong: &str, right: &str) -> Diag {
    let start = at(input, written, 0).start;
    let start = start + written.find(wrong).expect("the wrong token");
    let (code, message) = match wrong {
        "case" => (Code::S159, "Laros has no `case`".to_owned()),
        _ => (Code::S020, format!("expected `=>`, found `{wrong}`")),
    };
    diag(
        code,
        start..start + wrong.len(),
        wrong,
        &message,
        &format!("Write `{right}` instead."),
    )
}

/// The arm above ends at its line, so no pattern below it is a part of its value or gets lost.
#[test]
fn patterns_with_commas_below_an_arm_of_another_language_are_an_error_of_their_own() {
    let mut wrong = Vec::new();
    let above = [
        ("case D: 1", "case", "D => 1"),
        ("case D -> save(a, b)", "case", "D => save(a, b)"),
        ("case D(n): \"x\"", "case", "D(n) => \"x\""),
        ("D -> 1", "->", "D => 1"),
        ("D: a", ":", "D => a"),
        ("D -> { save() }", "->", "D => { save() }"),
    ];
    for (first, word, first_right) in above {
        for (marked, right) in PATTERNS {
            let (patterns, comma) = unmarked(marked);
            for sign in ["=>", "->"] {
                let second = format!("{patterns} {sign} \"z\"");
                let input =
                    format!("x = match (s) {{\n  {first}\n  {second}\n  _ => 2\n}}\ny = 2\n");
                let start = at(&input, &format!("  {second}\n"), 0).start + 2;
                let expected = [
                    no_such_arm(&input, first, word, first_right),
                    no_comma(start + comma, &format!("{right} => \"z\"")),
                ];
                let checked = check(Entry::Body, &input);
                let arms = checked.count(SyntaxKind::MATCH_ARM);
                if checked.diags != expected || arms != 3 {
                    wrong.push(format!("{input:?}\n  {arms} arms\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, above.len() * PATTERNS.len() * 2);
}

#[test]
fn the_tree_of_patterns_with_commas_has_every_pattern_in_its_arm() {
    let input = concat!(
        "function string f(Status s) {\n",
        "  return match (s) {\n",
        "    Paid, Sent => \"a\"\n",
        "    1, 2, 3 -> \"b\"\n",
        "    case Open: \"c\"\n",
        "    A(x), B(x) -> x\n",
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
    let error = |before: &str, arm: &str| no_comma(at(input, before, 0).end, arm);
    let checked = assert_parse(
        "patterns_with_commas",
        Entry::File,
        input,
        &[
            error("    Paid", "Paid | Sent => \"a\""),
            error("    1", "1 | 2 | 3 => \"b\""),
            no_such_arm(input, "case Open: \"c\"", "case", "Open => \"c\""),
            error("    A(x)", "A(x) | B(x) => x"),
            error("    \"a\"", "\"a\" | \"b\" => <b>a, b</b>"),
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
        let expected = diag(
            Code::S071,
            at(&input, ",", 0),
            ",",
            "a comma can't stand between `match` arms: arms are items on lines",
            "Remove the `,` and put the next arm on a line of its own, or write `;` in its place.",
        )
        .safe(safe);
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input:?}");
    }
}

/// With a comma after the arm above too, on lines or on one, each comma has the error of what it stands
/// between. On one line, the first one's shows until it's mended.
#[test]
fn patterns_with_commas_below_an_arm_that_ends_with_one_are_an_error_beside_it() {
    for (arms, safe) in [
        ("\n  D => 1,\n  A, B => 2\n", ""),
        ("\n  D => 1,\n  A, B => 2,\n", ""),
        (" D => 1, A, B => 2 ", ";"),
        (" D => a, A, B => 2 ", ";"),
    ] {
        let input = format!("x = match (s) {{{arms}}}\ny = 2\n");
        let between_arms = diag(
            Code::S071,
            at(&input, ",", 0),
            ",",
            "a comma can't stand between `match` arms: arms are items on lines",
            "Remove the `,` and put the next arm on a line of its own, or write `;` in its place.",
        )
        .safe(safe);
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input:?}");
        let between_patterns = |input: &str, nth| no_comma(at(input, ",", nth).start, "A | B => 2");
        if arms.contains('\n') {
            let expected = [between_arms, between_patterns(&input, 1)];
            assert_eq!(checked.diags, expected, "{input:?}");
        } else {
            assert_eq!(checked.diags, [between_arms], "{input:?}");
            let mended = input.replacen(',', safe, 1);
            let expected = [between_patterns(&mended, 0)];
            assert_eq!(check(Entry::Body, &mended).diags, expected, "{mended:?}");
        }
    }
}
