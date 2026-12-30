//! A `match`'s arm that isn't whole yet, or that has a bracket, a quote or an arrow too many or too
//! few. Its error is its own, and the arms around it stay: the parser stops at the `}` and at the
//! `=>` that ends the next arm's pattern (Compiler → 10. The front end → The parser → Recovery,
//! rule 1).

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S061, S065, S147, S180},
};
use laros_syntax::SyntaxKind;

use crate::{
    Diag, Entry, assert_errors, assert_parse, assert_tree, at, behind, diag, place_behind,
};

/// The error right after the first `=>` of `input`, with no value on its line.
fn no_value_after_the_arrow(input: &str) -> Diag {
    let end = at(input, "=>", 0).end;
    diag(
        S065::Value {
            sign: "=>",
            what: NoteId::MissingValue,
        },
        end..end,
        "",
    )
}

/// Asserts that `input` has the errors `expected`, and `arms` arms in one `match`.
fn assert_arms(name: &str, entry: Entry, input: &str, arms: usize, expected: &[Diag]) {
    let checked = assert_parse(name, entry, input, expected);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), arms, "{input:?}");
}

/// "A value missing at a line's end is one error there" (Recovery, rule 3), and the pattern of the
/// next arm is no value of this one.
#[test]
fn an_arm_with_no_value_above_another_arm_is_one_error_at_its_arrow() {
    let input = "x = match (s) {\n  1 =>\n  _ => 2\n}\ny = 2\n";
    let expected = [no_value_after_the_arrow(input)];
    assert_arms("arm_with_no_value", Entry::Body, input, 2, &expected);
    let input = "<p>@match (s) {\n  1 =>\n  _ => \"b\"\n}</p>\n";
    let expected = [no_value_after_the_arrow(input)];
    let name = "arm_with_no_value_in_markup";
    assert_arms(name, Entry::Content, input, 2, &expected);
}

/// `number` is a whole pattern, so only its arrow is missing (Patterns → Pattern forms, rule 5). What stands below it is
/// the next arm's, and never meant as its name, though a `1` or a `_` right behind it would be.
#[test]
fn an_arm_that_is_only_a_type_yet_is_one_error_there_and_the_next_arm_stays() {
    let no_arrow = |input: &str| {
        let end = at(input, "number", 0).end;
        let place = place_behind(input, end);
        diag(S020::Arrow { place }, end..end, "")
    };
    let input = "x = match (n) {\n  0 => \"a\"\n  number\n  1 => \"b\"\n  _ => \"c\"\n}\ny = 2\n";
    let name = "arm_that_is_only_a_type_yet";
    assert_arms(name, Entry::Body, input, 4, &[no_arrow(input)]);

    let input = "x = match (n) {\n  0 => \"a\"\n  number\n  _ => \"c\"\n}\ny = 2\n";
    let checked = assert_errors(Entry::Body, input, &[no_arrow(input)]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);

    // As the last arm, and as the only one.
    let input = "x = match (n) {\n  0 => \"a\"\n  number\n}\ny = 2\n";
    let checked = assert_errors(Entry::Body, input, &[no_arrow(input)]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
    let input = "x = match (n) { number }\ny = 2\n";
    let checked = assert_errors(Entry::Body, input, &[no_arrow(input)]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 1);

    // As the last word of the file, where the `match` is still open too.
    let input = "x = match (n) {\n  number";
    let open = diag(S021::Brace {}, at(input, "{", 0), "{");
    assert_errors(Entry::Body, input, &[open, no_arrow(input)]);
}

#[test]
fn an_arms_if_with_no_value_above_another_arm_is_one_error_and_the_next_arm_stays() {
    let input = "x = match (s) {\n  1 => if (a)\n  _ => 2\n}\ny = 2\n";
    let condition = at(input, "(a)", 0).end;
    let expected = [diag(S065::ValueOfAnIf {}, condition..condition, "")];
    assert_arms("arms_if_with_no_value", Entry::Body, input, 2, &expected);
}

#[test]
fn a_map_still_open_in_an_arms_if_is_an_error_at_it_and_at_the_match() {
    let input = "x = match (s) {\n  1 => if (b) { \"a\": 1\n";
    let expected = [
        diag(S021::Brace {}, at(input, "{", 0), "{"),
        diag(
            S021::Bracket {
                open: "{",
                close: "}",
            },
            at(input, "{", 1),
            "{",
        ),
    ];
    assert_arms("arms_if_with_an_open_map", Entry::Body, input, 1, &expected);
}

/// The comma isn't an error of its own: with no `=>` after it, what follows is no arm.
#[test]
fn a_comma_and_an_arm_with_no_arrow_are_one_error_over_what_is_left() {
    let input = "x = match (s) {\n  1 => \"a\", 2 \"b\"\n}\ny = 2\n";
    let expected = [diag(
        S147::SeveralThings {},
        at(input, ", 2 \"b\"", 0),
        ", 2 \"b\"",
    )];
    let name = "comma_and_an_arm_with_no_arrow";
    assert_arms(name, Entry::Body, input, 1, &expected);
}

/// An arm in markup holds one markup statement or a block, so any other statement goes in braces.
#[test]
fn a_statement_as_an_arms_value_in_markup_is_one_error_over_it() {
    let input = concat!(
        "component C(Status s) {\n",
        "  <div>@match (s) { A => while (a) { b() }; _ => <p>a</p> }</div>\n",
        "}\n",
    );
    let expected = [diag(
        S147::SeveralThings {},
        at(input, "while (a) { b() }", 0),
        "while (a) { b() }",
    )];
    let name = "statement_as_an_arms_value_in_markup";
    assert_arms(name, Entry::File, input, 2, &expected);
}

/// "A body has no `return`", in "a `match` arm there" too, so braces around it wouldn't help.
#[test]
fn a_return_as_an_arms_value_in_markup_is_the_error_of_one_in_a_body() {
    let input = concat!(
        "component C(Status s) {\n",
        "  <div>@match (s) { A => return 1; _ => <p>a</p> }</div>\n",
        "}\n",
    );
    let expected = [diag(
        S180::Last { kind: "component" },
        at(input, "return", 0),
        "return",
    )
    .with_its_edit(Entry::File, input)];
    let name = "return_as_an_arms_value_in_markup";
    assert_arms(name, Entry::File, input, 2, &expected);
}

#[test]
fn a_tag_that_lost_its_opening_bracket_in_an_arm_is_one_error() {
    let input = "x = match (s) {\n  1 => p>a</p>\n  _ => 1\n}\ny = 2\n";
    let expected = [diag(S061::Named { name: "p" }, at(input, "</p>", 0), "</p>").not_safe("")];
    let name = "arms_tag_without_its_opening_bracket";
    assert_arms(name, Entry::Body, input, 2, &expected);

    // An arm's `if` with no `else` is a statement, whose block is what's missing.
    let input = "x = match (s) {\n  1 => if (b) p>a</p>\n  _ => 1\n}\ny = 2\n";
    let expected = [diag(
        S020::Bracket {
            missing: "{",
            place: NoteId::Here,
        },
        behind(input, ")", 1),
        "",
    )];
    let name = "arms_ifs_tag_without_its_opening_bracket";
    assert_arms(name, Entry::Body, input, 2, &expected);
}

/// The fields end at the `=>`, or at their line where there's none.
#[test]
fn a_cases_fields_left_open_end_with_their_pattern_and_the_next_arm_stays() {
    for (name, input) in [
        (
            "cases_fields_open_before_the_arrow",
            "x = match (s) {\n  Circle(r => r\n  _ => 2\n}\ny = 2\n",
        ),
        (
            "case_with_no_field_open_before_the_arrow",
            "x = match (s) {\n  Circle( => 1\n  _ => 2\n}\ny = 2\n",
        ),
    ] {
        let message = S021::Bracket {
            open: "(",
            close: ")",
        };
        let arrow = at(input, " =>", 0).start;
        let expected = [diag(message, at(input, "(", 1), "(").safe_over(arrow..arrow, ")")];
        assert_arms(name, Entry::Body, input, 2, &expected);
    }
    for (name, input) in [
        (
            "case_that_ends_with_its_opening_paren",
            "x = match (s) {\n  Circle(\n  _ => 2\n}\ny = 2\n",
        ),
        (
            "case_that_ends_after_its_first_field",
            "x = match (s) {\n  Circle(r\n  _ => 2\n}\ny = 2\n",
        ),
    ] {
        let expected = [diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 1),
            "(",
        )];
        assert_arms(name, Entry::Body, input, 2, &expected);
    }
}

/// The quote that's left opens a string to the end of the line, all part of the one mistake.
#[test]
fn a_string_pattern_that_lost_its_opening_quote_is_one_error_and_the_next_arm_stays() {
    let input = "x = match (s) {\n  a\" => 1\n  _ => 2\n}\ny = 2\n";
    let expected = [diag(
        S020::Leftover {
            found: NoteId::Quoted.with(["a"]),
        },
        at(input, "a\"", 0).start..at(input, "a\"", 0).start + 1,
        "a",
    )];
    let name = "string_pattern_without_its_opening_quote";
    assert_arms(name, Entry::Body, input, 1, &expected);
}

/// The arm ends at its `=>`, and what's behind that is skipped in one piece. The statement read there takes
/// nothing, so it leaves no node.
#[test]
fn an_arm_with_no_pattern_and_half_a_declaration_leaves_no_empty_node() {
    let input = "@match(){=>void a:U";
    let checked = assert_tree(
        "arm_with_no_pattern_and_half_a_declaration",
        Entry::Content,
        input,
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 1);

    // With all that was missing there: a value, a pattern, and braces around a whole declaration.
    let input = "@match(s){_=>{string a=\"b\";<p>@{a}</p>}}";
    let name = "arm_with_a_declaration_in_braces";
    assert_arms(name, Entry::Content, input, 1, &[]);
}

/// What starts like a statement and like no pattern is the arm's on the line below its `=>` too. A declaration needs
/// braces in any arm, and the others where the `match` is a value.
#[test]
fn a_statement_on_the_line_below_an_arms_arrow_is_one_error() {
    let text = |before, statement| {
        format!("{before}match (s) {{\n  A =>\n    {statement}\n  _ => c()\n}}\ny = 2\n")
    };
    for (name, before, statement) in [
        ("while_below_an_arms_arrow", "x = ", "while (a) { b() }"),
        ("mut_below_an_arms_arrow", "", "mut number x = 1"),
    ] {
        let input = text(before, statement);
        let at = at(&input, statement, 0);
        let expected = [diag(S147::SeveralThings {}, at, statement)];
        assert_arms(name, Entry::Body, &input, 2, &expected);
    }
    let input = text("x = ", "return 1");
    let returned = at(&input, "return 1", 0);
    let word = returned.start..returned.start + "return".len();
    let expected = [diag(S147::Return {}, word, "return").not_safe_over(returned, "{ return 1 }")];
    let name = "return_below_an_arms_arrow";
    assert_arms(name, Entry::Body, &input, 2, &expected);
}

/// An assignment that isn't whole yet is the arm's, and the next arm stays.
#[test]
fn an_arms_assignment_with_no_value_above_another_arm_is_one_error_at_its_sign() {
    for (name, sign) in [
        ("arms_assignment_with_no_value", "="),
        ("arms_addition_with_no_value", "+="),
    ] {
        let input = format!("match (s) {{\n  1 => n {sign}\n  _ => c()\n}}\ny = 2\n");
        let end = at(&input, &format!("n {sign}"), 0).end;
        let says = S065::Value {
            sign,
            what: NoteId::MissingValue,
        };
        assert_arms(name, Entry::Body, &input, 2, &[diag(says, end..end, "")]);
    }
}
