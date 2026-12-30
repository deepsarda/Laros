//! `Weight { value: 5 }` for a newtype, a union and other types that aren't built with braces: the error says how a value
//! of that type is written. Braces build a record and an object of a package, and a class is in
//! `packages/braces_behind_the_name_of_their_type`.

use laros_diagnostics::messages::{F007, T010, T015};
use laros_diagnostics::{Message, NoteId};

use crate::programs::{Around, assert_rows};
use crate::rows_in_a_project::InProject;

const TYPES: &str = "\
newtype Weight(number)
record User { string name }
record Login { string name }
record Guest {}
union Size = Small | Large
union Shape = Circle(number radius) | Rect(number width)
union Account = type User | type Login
";

const SHOP: (&str, &str) = (
    "bindings/shop.ts",
    "\
export type Mode = \"light\" | \"dark\";
export class Price { constructor(public amount: number) {} }
",
);

fn is_called(name: &str) -> Message {
    T015::BracesForCall { name }.into()
}

fn is_a_case(name: &str, cases: [&str; 2]) -> Message {
    let cases = NoteId::Names.with(cases);
    T015::BracesForUnion { name, cases }.into()
}

/// Checks lines of a function, each with what's said at its mark, and the line that the help leads to.
#[track_caller]
fn assert_in_a_function(rows: Vec<(&str, Message, &str)>) {
    let before = format!(
        "import {{ Mode }} from \"~/bindings/shop.ts\"\nimport * as shop from \"~/bindings/shop.ts\"\n{TYPES}\
function Result<void, JsError> work(Instant now) {{"
    );
    let in_work = InProject {
        path: "lib/work.lr",
        item: "work",
        before: &before,
        after: "return Ok()\n}",
        beside: &[SHOP],
        without_a_type: &[],
    };
    let rows = rows.into_iter();
    in_work.assert_mistakes(
        rows.map(|(row, says, right)| (row, says.into(), right))
            .collect(),
    );
}

#[test]
fn a_newtype_is_called_with_what_it_holds() {
    assert_in_a_function(vec![
        (
            "Weight one = «Weight { value: 5 }»",
            is_called("Weight"),
            "Weight one = Weight(5)",
        ),
        (
            "Weight one = «Weight {}»",
            is_called("Weight"),
            "Weight one = Weight(5)",
        ),
        // Where nothing is expected.
        (
            "number one = «Weight { value: 5 }».value",
            is_called("Weight"),
            "number one = Weight(5).value",
        ),
    ]);
}

#[test]
fn a_union_is_one_of_its_cases() {
    let shape = || is_a_case("Shape", ["Circle", "Rect"]);
    assert_in_a_function(vec![
        (
            "Size size = «Size { small: true }»",
            is_a_case("Size", ["Small", "Large"]),
            "Size size = Small",
        ),
        (
            "Shape shape = «Shape { radius: 5 }»",
            shape(),
            "Shape shape = Circle(5)",
        ),
        (
            "List<Shape> all = [«Shape { radius: 5 }»]",
            shape(),
            "List<Shape> all = [Shape.Circle(5)]",
        ),
        // Of records.
        (
            "Account account = «Account { name: \"Asha\" }»",
            is_a_case("Account", ["User", "Login"]),
            "Account account = User { name: \"Asha\" }",
        ),
        // Of the texts of a binding file. `Unlisted` is there too, and nobody can write it.
        (
            "Mode mode = «Mode { name: \"light\" }»",
            is_a_case("Mode", ["Light", "Dark"]),
            "Mode mode = Light",
        ),
    ]);
}

#[test]
fn a_type_behind_the_name_of_its_file_has_the_same_error() {
    assert_in_a_function(vec![
        (
            "shop.Mode mode = «shop.Mode { name: \"light\" }»",
            is_a_case("shop.Mode", ["Light", "Dark"]),
            "shop.Mode mode = Light",
        ),
        (
            "shop.Price price = «shop.Price { amount: 5 }»",
            is_called("Price"),
            "shop.Price price = shop.Price(5)?",
        ),
    ]);
}

#[test]
fn any_other_type_of_the_library_is_no_value() {
    assert_in_a_function(vec![
        (
            "Instant start = «Instant { at: 5 }»",
            T010::TypeForAValue { name: "Instant" }.into(),
            "Instant start = now",
        ),
        // What's in the braces belongs to the same mistake.
        (
            "Duration long = «Duration { seconds: {} }»",
            T010::TypeForAValue { name: "Duration" }.into(),
            "Duration long = 5s",
        ),
    ]);
}

/// "`NotFound` means `NotFound {}`", so a record without fields may have the braces.
#[test]
fn a_record_is_built_with_braces_and_a_name_in_them_is_looked_up_all_the_same() {
    const WORK: Around = Around {
        path: "lib/work.lr",
        item: "work",
        before: "\
newtype Weight(number)
record User { string name }
record Guest {}
function void work(number given) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        WORK,
        &[
            ("Guest guest = Guest {}", &["Guest {}: Guest"]),
            (
                "User user = User { name: \"Asha\" }",
                &["\"Asha\": string", "User { name: \"Asha\" }: User"],
            ),
            (
                "Weight one = Weight(given)",
                &["given: number", "Weight(given): Weight"],
            ),
        ],
        vec![(
            "Weight one = «Weight { value: «giben» }»",
            vec![
                is_called("Weight").into(),
                F007::Near {
                    name: "giben",
                    near: "given",
                }
                .into(),
            ],
        )],
    );
}
