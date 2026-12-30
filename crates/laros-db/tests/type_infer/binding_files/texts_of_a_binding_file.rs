//! A union of texts, like `"small" | "2d"`, is a union of cases (API reference → 7.3 → Naming a package's union members):
//! "a string is named from its text", "two strings that give one name, or a name that would start with a digit, are …
//! written as strings", and "a literal that isn't a member is an error that lists the members".

use laros_diagnostics::messages::{T010, T011, T012, T015, T025};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::DRAWING;

const SIZE: &str = "\"small\" | \"extra-large\" | \"extra_large\" | \"2d\"";

fn no_size(found: &'static str) -> Says {
    does_not_fit(found, SIZE).into()
}

fn left_out(cases: &'static str, example: &'static str) -> Says {
    T025::LeftOut { cases, example }.into()
}

/// "Split at anything that isn't a letter or a digit; make the first letter of each word a capital and change no other
/// letter; join."
#[test]
fn a_text_is_a_case_with_a_name_or_goes_by_itself() {
    DRAWING.assert_right(&[
        "function string sketch(Step step) { return match (step) { PenDown => \"a\"
           LineTo => \"b\"
           PenUp => \"c\"
           USD => \"d\"
           \"+1\" => \"e\"
           \"unlisted\" => \"f\"
           \"\" => \"g\"
           Unlisted(string tag, JsValue value) => tag } }",
        "function string sketch(Step step) { return match (step) { \"pen.down\" => \"a\"
           \"line_to\" => \"b\"
           \"penUp\" => \"c\"
           \"USD\" => \"d\"
           \"+1\" | \"unlisted\" | \"\" => \"e\"
           Unlisted(tag, _) => tag } }",
    ]);
}

/// "A `match` on a package's union names every case the package lists, and `Unlisted`."
#[test]
fn a_match_names_each_text_and_unlisted() {
    let right = "function string sketch(Size size) { return match (size) { Small => \"a\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\"
           Unlisted(tag, _) => tag } }";
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Size size) { return «match (size) { Small => \"a\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\" }» }",
            left_out("`Unlisted`", "Unlisted(tag, value)"),
            right,
        ),
        (
            "function string sketch(Size size) { return «match (size) { Small => \"a\"
           Unlisted(tag, _) => tag }» }",
            left_out(
                "`\"extra-large\"`, `\"extra_large\"` and `\"2d\"`",
                "\"extra-large\"",
            ),
            right,
        ),
        (
            "function string sketch(Size size) { return match (size) { \"small\" => \"a\"
           «_» => \"b\" } }",
            T025::AlsoCatches {
                cases: "`\"extra-large\"`, `\"extra_large\"`, `\"2d\"` and `Unlisted`",
                example: "\"extra-large\"",
            }
            .into(),
            right,
        ),
        (
            "function string sketch(Size size) { return match (size) { Small => \"a\"
           «\"small\"» => \"again\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\"
           Unlisted(tag, _) => tag } }",
            T025::NeverMatches {}.into(),
            right,
        ),
        (
            "function string sketch(Size size) { return match (size) { «\"big\"» => \"a\"
           Small => \"a\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\"
           Unlisted(tag, _) => tag } }",
            no_size("string"),
            right,
        ),
        // Two texts have this name, so it's the name of neither.
        (
            "function string sketch(Size size) { return match (size) { Small => \"a\"
           \"2d\" => \"b\"
           «ExtraLarge» => \"c\"
           \"extra-large\" | \"extra_large\" => \"c\"
           Unlisted(tag, _) => tag } }",
            T012::NotMember {
                target: "ExtraLarge",
                found: SIZE,
            }
            .into(),
            right,
        ),
        (
            "function string sketch(Size size) { return match (size) { Small => \"a\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\"
           «Unlisted(tag)» => tag } }",
            T015::WrongValueCount {
                case: "Unlisted",
                holds: "2 values",
                found: "1",
                example: "Unlisted(tag, value)",
            }
            .into(),
            "function string sketch(Size size) { return match (size) { Small => \"a\"
           \"2d\" => \"b\"
           \"extra-large\" | \"extra_large\" => \"c\"
           Unlisted => \"d\" } }",
        ),
    ]);
}

#[test]
fn a_match_on_a_size_that_may_be_null_names_null_too() {
    let right = "function string sketch(Size? size) { return match (size) { null => \"none\"
           Small => \"a\"
           \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
           Unlisted(tag, _) => tag } }";
    DRAWING.assert_mistakes(vec![(
        "function string sketch(Size? size) { return «match (size) { Small => \"a\"
           \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
           Unlisted(tag, _) => tag }» }",
        left_out("`null`", "null"),
        right,
    )]);
}

/// `"thin" | "auto" | number`: the texts are cases, and the number is one of its type.
#[test]
fn texts_beside_another_type_are_cases_of_one_union() {
    let right = "function number sketch(Width width) { return match (width) { Thin => 1
           Auto => 2
           number own => own
           Unlisted(_, _) => 0 } }";
    DRAWING.assert_mistakes(vec![(
        "function number sketch(Width width) { return «match (width) { Thin => 1
           Auto => 2
           Unlisted(_, _) => 0 }» }",
        left_out("`number`", "number value"),
        right,
    )]);
    DRAWING.assert_right(&[
        "function number sketch(Width width) { return if (width is number) width else 0 }",
        "function void sketch() { Width a = 3\n Width b = \"auto\"\n Width c = Thin }",
    ]);
}

/// "Where a package's union of strings is expected, a string literal that is one of its members is that member."
#[test]
fn a_text_that_is_written_right_there_is_its_case() {
    DRAWING.assert_types(&[(
        "function Result<void, JsError> sketch() { return draw(\"2d\") }",
        &[
            "\"2d\": \"small\" | \"extra-large\" | \"extra_large\" | \"2d\"",
            "draw(\"2d\"): Result<void, JsError>",
        ],
    )]);
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return draw(Small) }",
        "function Result<void, JsError> sketch() { return draw(Size.Small) }",
        "function Result<void, JsError> sketch() { return drawAll([\"small\", Small, \"extra-large\"]) }",
        "function Result<void, JsError> sketch() { Size size = \"extra_large\"\n return draw(size) }",
        "function Result<void, JsError> sketch(Size? size) { return draw(size ?? \"small\") }",
        "function Result<void, JsError> sketch() { return frame({ size: Small }) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return draw(«\"big\"») }",
            no_size("string"),
            "function Result<void, JsError> sketch() { return draw(\"small\") }",
        ),
        (
            "function Result<void, JsError> sketch(boolean flat) { return draw(if (flat) \"2d\" else «\"3d\"») }",
            no_size("string"),
            "function Result<void, JsError> sketch(boolean flat) { return draw(if (flat) \"2d\" else \"small\") }",
        ),
        (
            "function Result<void, JsError> sketch() { return drawAll([\"small\", «\"big\"»]) }",
            no_size("string"),
            "function Result<void, JsError> sketch() { return drawAll([\"small\", \"2d\"]) }",
        ),
        (
            "function Result<void, JsError> sketch() { return frame({ size: «\"big\"» }) }",
            no_size("string"),
            "function Result<void, JsError> sketch() { return frame({ size: \"2d\" }) }",
        ),
        // "Only a literal: a `string` variable doesn't fit."
        (
            "function Result<void, JsError> sketch(string size) { return draw(«size») }",
            no_size("string"),
            "function Result<void, JsError> sketch(Size size) { return draw(size) }",
        ),
        (
            "function Result<void, JsError> sketch(string size) { return draw(«\"@{size}\"») }",
            no_size("string"),
            "function Result<void, JsError> sketch(Size size) { return draw(size) }",
        ),
    ]);
}

/// "A package's case that has the name of a type in scope": it's written "with its union …, or … the string itself".
#[test]
fn a_type_of_yours_with_the_name_of_a_case_leaves_the_text_and_the_union() {
    InProject {
        before: "import { draw, Size } from \"~/bindings/drawing.ts\"\nrecord Small { string of }",
        ..DRAWING
    }
    .assert_right(&[
        "function Result<void, JsError> sketch() { return draw(\"small\") }",
        "function Result<void, JsError> sketch() { return draw(Size.Small) }",
        "function string sketch(Size size) { return match (size) { Size.Small => \"a\"
           \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
           Unlisted(tag, _) => tag } }",
    ]);
}

#[test]
fn a_union_of_texts_is_compared_with_its_own_texts() {
    DRAWING.assert_mistakes(vec![
        (
            "function boolean sketch(Size size) { return «size == \"smal\"» }",
            T011::Comparison {
                op: "==",
                left: SIZE,
                right: "string",
            }
            .into(),
            "function boolean sketch(Size size) { return size == \"small\" }",
        ),
        (
            "function boolean sketch(Size size) { return «\"3d\" != size» }",
            T011::Comparison {
                op: "!=",
                left: "string",
                right: SIZE,
            }
            .into(),
            "function boolean sketch(Size size) { return \"2d\" != size }",
        ),
        (
            "function boolean sketch(Size size, string other) { return «size == other» }",
            T011::Comparison {
                op: "==",
                left: SIZE,
                right: "string",
            }
            .into(),
            "function boolean sketch(Size size, Size other) { return size == other }",
        ),
        (
            "function boolean sketch(Size size) { return «size is Big» }",
            T012::NotMember {
                target: "Big",
                found: SIZE,
            }
            .into(),
            "function boolean sketch(Size size) { return size is Small }",
        ),
    ]);
}

/// "`plan == Free` says as much as `plan is Free`: a case without fields has only one value" (Language specification →
/// Expressions → is, rule 3). No `is` can ask for a text that gives no name, like `"2d"`.
#[test]
fn a_comparison_with_a_text_rules_out_its_case() {
    DRAWING.assert_right(&[
        "function string sketch(Size size) {
           if (size == \"small\") { return \"a\" }
           return match (size) { \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
             Unlisted(tag, _) => tag } }",
        "function string sketch(Size size) {
           if (\"2d\" == size || size is Small) { return \"a\" }
           return match (size) { \"extra-large\" | \"extra_large\" => \"b\"
             Unlisted(tag, _) => tag } }",
        "function string sketch(Size size) {
           if (size != \"2d\") { return \"a\" }
           return match (size) { \"2d\" => \"b\" } }",
        // An arm for a text rules it out too.
        "function string sketch(Size size) {
           match (size) { \"small\" => { return \"a\" }
             \"2d\" | \"extra-large\" | \"extra_large\" | Unlisted => {} }
           return match (size) { \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
             Unlisted(tag, _) => tag } }",
    ]);
    // Of the texts that the package doesn't list, nobody knows which one it is.
    DRAWING.assert_mistakes(vec![(
        "function string sketch(Size size) {
           if (size == \"small\") { return \"a\" }
           return «match (size) { \"2d\" | \"extra-large\" | \"extra_large\" => \"b\" }» }",
        left_out("`Unlisted`", "Unlisted(tag, value)"),
        "function string sketch(Size size) {
           if (size == \"small\") { return \"a\" }
           return match (size) { \"2d\" | \"extra-large\" | \"extra_large\" => \"b\"
             Unlisted(_, _) => \"c\" } }",
    )]);
}

/// Each of them is a text, also the one that isn't listed.
#[test]
fn a_union_of_texts_goes_where_a_string_is_expected() {
    DRAWING.assert_mistakes(vec![
        (
            "function Result<number, JsError> sketch() { number text = «lastSize()?»\n return Ok(text) }",
            does_not_fit(SIZE, "number").into(),
            "function Result<string, JsError> sketch() { string text = lastSize()?\n return Ok(text) }",
        ),
        (
            "function number sketch(Label label) { return «label.value» }",
            does_not_fit("\"a\" | \"b\"", "number").into(),
            "function string sketch(Label label) { return label.value }",
        ),
        (
            "function Sum sketch(Label label) { return «label» }",
            T010::FieldDiffers {
                from: "Label",
                field: "value",
                found: "\"a\" | \"b\"",
                to: "Sum",
                expected: "number",
            }
            .into(),
            "function Note sketch(Label label) { return label }",
        ),
    ]);
}
