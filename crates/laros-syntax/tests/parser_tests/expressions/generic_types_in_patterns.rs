//! A generic type in a pattern. "A typed binding names a type case", and "a case's name alone takes the case, whatever it
//! holds" (Language specification → Patterns → Pattern forms, rules 4 and 2). So it's `List<string> items`, or just
//! `List`. The type with no name behind it is neither.

use laros_diagnostics::messages::{S020, S021, S065};
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, assert_errors, assert_parse, at, diag, place_behind};

/// The error behind the type `ty` of `input`, which has no name. `case` takes the same values.
fn no_name(input: &str, ty: &str, case: &str) -> Diag {
    let end = at(input, ty, 0).end;
    diag(S065::NameBehindAType { ty, case }, end..end, "")
}

/// The error behind the case `name` of `input`, which has no arrow.
fn no_arrow(input: &str, name: &str) -> Diag {
    let end = at(input, name, 0).end;
    let place = place_behind(input, end);
    diag(S020::Arrow { place }, end..end, "")
}

/// A `match` with `arm` above another one, and a line below it.
fn above_another_arm(arm: &str) -> String {
    format!("x = match (a) {{\n  {arm}\n  string => 1\n}}\ny = 2\n")
}

/// Asserts that `input` has the errors `expected`, and that both arms and the line below the `match` are there.
#[track_caller]
fn assert_all_stay(input: &str, expected: &[Diag]) {
    assert_both_arms(&assert_errors(Entry::Body, input, expected));
}

#[track_caller]
fn assert_both_arms(checked: &Checked) {
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

#[test]
fn a_type_with_arguments_and_no_name_is_one_error_and_its_arm_goes_on() {
    let input = above_another_arm("List<string> => 2");
    let expected = [no_name(&input, "List<string>", "List")];
    let name = "generic_type_without_a_name";
    assert_both_arms(&assert_parse(name, Entry::Body, &input, &expected));
    // The case is written with what's in front of it.
    let input = above_another_arm("Shelf.Page<string> => 2");
    let expected = [no_name(&input, "Shelf.Page<string>", "Shelf.Page")];
    assert_all_stay(&input, &expected);
}

/// The patterns that a `List<string>` can be a part of.
const AROUND: [&str; 4] = [
    "List<string>",
    "Pair(List<string>, _)",
    "List<string> | null",
    "null | List<string>",
];

#[test]
fn it_is_the_same_error_inside_a_case_and_beside_another_pattern() {
    for pattern in AROUND {
        let input = above_another_arm(&format!("{pattern} => 2"));
        assert_all_stay(&input, &[no_name(&input, "List<string>", "List")]);
    }
}

#[test]
fn with_a_name_behind_it_or_without_its_arguments_it_is_right() {
    for pattern in AROUND {
        for right in ["List<string> items", "List"] {
            let pattern = pattern.replace("List<string>", right);
            assert_all_stay(&above_another_arm(&format!("{pattern} => 2")), &[]);
        }
    }
}

/// Until its `>` is there, nobody knows that it's a type, so it's a case without its arrow.
#[test]
fn an_arm_that_is_only_a_generic_type_yet_is_one_error_there() {
    for (half, is_whole) in [
        ("List<string>", true),
        ("List<string", false),
        ("List<", false),
    ] {
        let error = |input: &str| {
            if is_whole {
                no_name(input, half, "List")
            } else {
                no_arrow(input, "List")
            }
        };
        let input = above_another_arm(half);
        assert_all_stay(&input, &[error(&input)]);

        let last = format!("x = match (a) {{\n  string => 1\n  {half}\n}}\ny = 2\n");
        assert_all_stay(&last, &[error(&last)]);

        // At the end of the file, the `match` is still open too.
        let end = format!("x = match (a) {{\n  {half}");
        let open = diag(S021::Brace {}, at(&end, "{", 0), "{");
        assert_errors(Entry::Body, &end, &[open, error(&end)]);
    }
}

/// With a blank in front of the `<`, it's the tag that the arm gives back.
#[test]
fn a_tag_behind_a_case_without_its_arrow_is_no_type_of_it() {
    let input = above_another_arm("Empty <p>Saved it</p>");
    assert_all_stay(&input, &[no_arrow(&input, "Empty")]);
}
