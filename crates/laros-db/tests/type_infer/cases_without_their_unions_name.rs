//! A case on its own, as in `Circle(2)` or `Blank`, where the type that's expected says whose case it is (Language
//! specification → Types → Unions). A wrong one says the same as it does behind its union's name.

use laros_diagnostics::messages::{T010, T011, T012, T014, T015, T022};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Shape = Circle(number radius) | Square(number side) | Blank
union TitleError = Empty | TooLong(number max)
union AddError = type TitleError | Full
union Tri = True | False | Maybe
union Found = Some(number at) | Nowhere
record Drawing { Shape shape }
function void show(Shape shape, number n, boolean flag) {
  ",
    after: "\n}\n",
};

fn mismatch(found: &'static str, expected: &'static str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

fn near(target: &'static str, near: &'static str) -> Vec<Says> {
    let found = "Shape";
    vec![
        T012::NotMemberNear {
            target,
            found,
            near,
        }
        .into(),
    ]
}

fn of_a_member(case: &'static str, right: &'static str) -> Vec<Says> {
    let (member, found) = ("TitleError", "AddError");
    vec![
        T012::CaseOfAMember {
            case,
            member,
            found,
            right,
        }
        .into(),
    ]
}

#[test]
fn a_case_that_its_union_does_not_have_says_what_was_probably_meant() {
    assert_rows(
        IN_SHOW,
        &[
            ("Shape a = Circle(2)", &["2: number", "Circle(2): Shape"]),
            ("Shape a = Blank", &["Blank: Shape"]),
            ("AddError e = Full", &["Full: AddError"]),
            (
                "AddError e = TitleError.TooLong(3)",
                &[
                    "TitleError: no type",
                    "3: number",
                    "TitleError.TooLong(3): TitleError",
                ],
            ),
            (
                "AddError e = TitleError.Empty",
                &["TitleError: no type", "TitleError.Empty: TitleError"],
            ),
        ],
        vec![
            ("Shape a = «Circel»(2)", near("Circel", "Circle")),
            ("Shape a = «Blnk»", near("Blnk", "Blank")),
            (
                "AddError e = «TooLong»(3)",
                of_a_member("TooLong", "TitleError.TooLong(max)"),
            ),
            (
                "AddError e = «Empty»",
                of_a_member("Empty", "TitleError.Empty"),
            ),
            // A type that has no cases.
            ("number a = «Circle(2)»", mismatch("Circle", "number")),
            (
                "Shape a = «Blank()»",
                vec![T015::FieldlessCaseCall { case: "Blank" }.into()],
            ),
        ],
    );
}

/// `Some`, `None` and `True` are the names of other languages, and any union can have a case that's called so.
#[test]
fn a_word_of_another_language_is_a_case_only_where_the_union_has_it() {
    let some = || vec![T014::UseSomeNull {}.into()];
    let capitalized = || vec![T022::TrueCapitalized {}.into()];
    assert_rows(
        IN_SHOW,
        &[
            ("number? a = 5", &["5: number"]),
            ("Found a = Some(5)", &["5: number", "Some(5): Found"]),
            ("boolean a = true", &["true: boolean"]),
            ("Tri a = True", &["True: Tri"]),
            (
                "match (n) {\n  2 => { log.info(\"two\") }\n  _ => {}\n}",
                &[
                    "n: number",
                    "log: no type",
                    "\"two\": string",
                    "log.info(\"two\"): void",
                    "{}: void",
                    "match (n) { 2 => { log.info(\"two\") } _ => {} }: void",
                ],
            ),
        ],
        vec![
            ("number? a = «Some»(5)", some()),
            (
                "match («Some»(2)) {\n  2 => { log.info(\"two\") }\n  _ => {}\n}",
                some(),
            ),
            ("boolean a = «True»", capitalized()),
            ("Shape a = «True»", capitalized()),
        ],
    );
}

/// It's the function that makes the value, as `Shape.Circle` is.
#[test]
fn a_case_with_fields_is_no_value_before_its_called() {
    let not_called = |makes| mismatch(makes, "Shape");
    let compared = || {
        let (op, left, right) = ("==", "Shape", "(number) => Shape");
        vec![T011::Comparison { op, left, right }.into()]
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<Shape> all = [Blank, Circle(1), Square(2)]",
                &[
                    "Blank: Shape",
                    "1: number",
                    "Circle(1): Shape",
                    "2: number",
                    "Square(2): Shape",
                    "[Blank, Circle(1), Square(2)]: List<Shape>",
                ],
            ),
            (
                "Drawing d = Drawing { shape: Circle(1) }",
                &[
                    "1: number",
                    "Circle(1): Shape",
                    "Drawing { shape: Circle(1) }: Drawing",
                ],
            ),
            (
                "boolean same = shape == Square(2)",
                &[
                    "shape: Shape",
                    "2: number",
                    "Square(2): Shape",
                    "shape == Square(2): boolean",
                ],
            ),
            (
                "boolean same = shape == Blank",
                &["shape: Shape", "Blank: Shape", "shape == Blank: boolean"],
            ),
            // Which case it is, whatever it holds.
            (
                "boolean square = shape is Square",
                &["shape: Shape", "shape is Square: boolean"],
            ),
        ],
        vec![
            ("Shape a = «Circle»", not_called("(number) => Shape")),
            ("Shape a = «Shape.Circle»", not_called("(number) => Shape")),
            (
                "List<Shape> all = [Blank, Circle(1), «Square»]",
                not_called("(number) => Shape"),
            ),
            (
                "Drawing d = Drawing { shape: «Circle» }",
                not_called("(number) => Shape"),
            ),
            ("boolean same = «shape == Square»", compared()),
            ("boolean same = «shape == Shape.Square»", compared()),
        ],
    );
}

/// A value without a label goes where a labeled one is expected, and a case does too.
#[test]
fn a_case_stands_where_its_union_is_expected_with_a_label() {
    assert_rows(
        IN_SHOW,
        &[
            ("Pii<Shape> a = Blank", &["Blank: Shape"]),
            (
                "Pii<Shape> a = Circle(2)",
                &["2: number", "Circle(2): Shape"],
            ),
            (
                "Pii<Shape>? a = Circle(2)",
                &["2: number", "Circle(2): Shape"],
            ),
            (
                "Pii<Shape> a = Shape.Circle(2)",
                &["Shape: no type", "2: number", "Shape.Circle(2): Shape"],
            ),
        ],
        vec![
            ("Pii<Shape> a = «Circel»(2)", near("Circel", "Circle")),
            (
                "Pii<Shape> a = «Circle»",
                mismatch("(number) => Shape", "Shape"),
            ),
        ],
    );
}
