//! A case on its own, as in `Circle(2)` or `Blank`, where the type that's expected says whose case it is (Language
//! specification → Types → Unions). A wrong one says the same as it does behind its union's name.

use laros_diagnostics::messages::{T010, T011, T012, T014, T015, T022};

use crate::programs::{Around, Says, assert_rows};
use crate::rows_in_a_project::InProject;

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
function void show(Shape shape, Shape? maybe, Pii<Shape> hidden, number n, boolean flag) {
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
        ],
    );
}

/// "To look inside a case, use `match`. To compare with a whole value, use `==`" (Expressions → `is`, rule 1). By its
/// name alone it's neither, and `is` asks for it.
#[test]
fn a_case_with_fields_is_asked_for_with_is_and_not_with_an_equals_sign() {
    let in_show = InProject {
        path: IN_SHOW.path,
        item: IN_SHOW.item,
        before: IN_SHOW.before,
        after: IN_SHOW.after,
        beside: &[],
        without_a_type: &[],
    };
    for (compared, op, value, case) in [
        ("shape == Square", "==", "shape", "Square"),
        ("shape == Shape.Square", "==", "shape", "Shape.Square"),
        ("Circle == shape", "==", "shape", "Circle"),
        ("shape != Circle", "!=", "shape", "Circle"),
        ("maybe == Shape.Square", "==", "maybe", "Shape.Square"),
        ("hidden == Circle", "==", "hidden", "Circle"),
    ] {
        let (before, after) = if op == "!=" { ("!(", ")") } else { ("", "") };
        let says = T011::EqualsCase {
            op,
            case,
            value,
            before,
            after,
        };
        in_show.assert_mistakes(vec![(
            &format!("if («{compared}») {{ log.info(\"seen\") }}"),
            says.into(),
            &format!("if ({before}{value} is {case}{after}) {{ log.info(\"seen\") }}"),
        )]);
    }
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

/// "Any other capitalized member is a new case … That holds when a built-in type has the same name."
#[test]
fn a_case_can_have_the_name_of_a_type_of_the_library() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
union PostState = Draft | Published
union Place = Location(string city) | Upload | Nowhere
union When = type PlainDate | Never
function void show(PostState state, boolean flag) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        IN_SHOW,
        &[
            ("PostState first = Draft", &["Draft: PostState"]),
            (
                "PostState first = if (flag) Draft else Published",
                &[
                    "flag: boolean",
                    "Draft: PostState",
                    "Published: PostState",
                    "if (flag) Draft else Published: PostState",
                ],
            ),
            (
                "boolean isDraft = state == Draft",
                &[
                    "state: PostState",
                    "Draft: PostState",
                    "state == Draft: boolean",
                ],
            ),
            // The first item says what the second one is.
            (
                "log.info(\"seen\", count: [state, Draft].length)",
                &[
                    "log: no type",
                    "\"seen\": string",
                    "state: PostState",
                    "Draft: PostState",
                    "[state, Draft]: List<PostState>",
                    "[state, Draft].length: number",
                    "log.info(\"seen\", count: [state, Draft].length): void",
                ],
            ),
            (
                "Place here = Location(\"Pune\")",
                &["\"Pune\": string", "Location(\"Pune\"): Place"],
            ),
            (
                "Place here = Location(city: \"Pune\")",
                &["\"Pune\": string", "Location(city: \"Pune\"): Place"],
            ),
            ("Place here = Upload", &["Upload: Place"]),
            // The type itself, which this union holds.
            (
                "When due = PlainDate(\"2026-10-03\")",
                &[
                    "\"2026-10-03\": PlainDate",
                    "PlainDate(\"2026-10-03\"): PlainDate",
                ],
            ),
        ],
        vec![
            (
                "Place here = Location(«5»)",
                vec![T010::NumberForText {}.into()],
            ),
            (
                "PostState first = «Draft()»",
                vec![T015::FieldlessCaseCall { case: "Draft" }.into()],
            ),
        ],
    );
}
