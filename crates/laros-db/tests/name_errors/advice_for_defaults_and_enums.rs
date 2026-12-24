//! What the advice says to write for a parameter, a field or a variable that may hold nothing, and for an
//! `enum`, written there, leaves a program with no error: "its advice is what works in Laros" (Language
//! specification → Declarations → Scope). The programs use what's declared, so a parameter or a case
//! that's lost would leave an unknown name.

use crate::advice_put_into_the_program::{Advised, assert_advice_works};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The rows of one `place`: what's written, the code of the advice, and what's written then.
#[track_caller]
fn assert_works(place: (&str, &str), rows: &[[&str; 3]]) {
    let rows: Vec<_> = rows
        .iter()
        .map(|&[written, advice, followed]| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect();
    assert_advice_works(&rows);
}

/// A caller that leaves the parameter out nowhere, and passes `null`.
const CALLED: &str =
    "record User { string name }\n§\nfunction void g() { log.info(f(null), f(\"b\")) }\n";

#[test]
fn a_function_whose_parameter_holds_nothing_unless_it_is_given() {
    let right = "function string? f(string? a = null)";
    let whole = "function string? f(string? a = null) { return a }";
    let mut rows = Vec::new();
    for written in [
        "const f = (a: string = null) => { return a }",
        "const f = (a: string | undefined = undefined) => a",
        "const f = async (a?: string = null) => a",
        "func f(a: String? = nil) -> String? { return a }",
        "fun f(a: String? = null) { return a }",
        "def f(a: str = None) { return a }",
        "async def f(a: Optional[str] = None) { return a }",
        "def f(a: str | None = None) -> Optional[str] { return a }",
    ] {
        rows.push([written, right, whole]);
    }
    // One error over the parameter, whose header is Laros's else.
    for written in [
        "function string? f(a: string = null) { return a }",
        "function string? f(a: string | null = null) { return a }",
    ] {
        rows.push([written, "string? a", whole]);
    }
    for written in [
        "function string? f(a: str = None) { return a }",
        "function string? f(a: Optional[str] = None) { return a }",
        "function string? f(a: str | None = None) { return a }",
    ] {
        rows.push([written, "string? a = null", whole]);
    }
    assert_works((LR, CALLED), &rows);
}

/// Python's block has a `:` and no braces, and is read as the function's body.
#[test]
fn a_function_with_a_block_of_python() {
    let whole = "function string? f(string? a = null) {\n  return a\n}";
    assert_works(
        (LR, CALLED),
        &[
            [
                "def f(a: str = None) -> Optional[str]:\n    return a",
                "function string? f(string? a = null)",
                whole,
            ],
            [
                "async def f(a: Optional[str] = None) -> str | None:\n    return a",
                "function string? f(string? a = null)",
                whole,
            ],
            [
                "def f(a: str | None = None):\n    return a",
                "function … f(string? a = null)",
                whole,
            ],
        ],
    );
}

#[test]
fn a_field_and_a_constant_that_hold_nothing() {
    let place = (
        LR,
        "record User { string name }\nrecord A {\n  number n\n  §\n}\nfunction void f(A a) { log.info(a.b) }\n",
    );
    assert_works(
        place,
        &[
            ["b: str = None", "string? b = null", "string? b = null"],
            [
                "b: Optional[str] = None",
                "string? b = null",
                "string? b = null",
            ],
            ["b: User | None = None", "User? b = null", "User? b = null"],
            ["b: string = null", "string? b", "string? b = null"],
            ["b?: User = null", "User? b", "User? b = null"],
        ],
    );
    let file = "record User { string name }\n§\nfunction void f() { log.info(b) }\n";
    assert_works(
        (LR, file),
        &[
            ["b: str = None", "string? b = null", "string? b = null"],
            [
                "b: Optional[User] = None",
                "User? b = null",
                "User? b = null",
            ],
            ["b: string = null", "string? b", "string? b = null"],
            [
                "const b: string = null",
                "string? b = null",
                "string? b = null",
            ],
            [
                "const b: User | undefined = undefined",
                "User? b = null",
                "User? b = null",
            ],
        ],
    );
}

#[test]
fn a_prop_and_a_state_that_hold_nothing() {
    let place = (
        COMPONENT,
        "component A(§) { <p>@{b ?? \"c\"}</p> }\ncomponent B() { <A /> }\n",
    );
    assert_works(
        place,
        &[
            ["b: str = None", "string? b = null", "string? b = null"],
            [
                "b: Optional[str] = None",
                "string? b = null",
                "string? b = null",
            ],
            ["b: string = null", "string? b", "string? b = null"],
            ["b?: string = null", "string? b", "string? b = null"],
        ],
    );
    let place = (
        COMPONENT,
        "component A() {\n  §\n  <p>@{b ?? \"c\"}</p>\n}\n",
    );
    let state = "mut string? b = null";
    assert_works(
        place,
        &[
            ["let b: string = null", state, state],
            ["let b: Optional[str] = None", state, state],
            ["mut b: str | None = None", state, state],
            ["const [b, setB] = useState<string>(null)", state, state],
            ["b: str = None", "string? b = null", "string? b = null"],
        ],
    );
}

/// The cases are used by their names below, so one that the advice left out would be unknown.
#[test]
fn an_enum_whose_cases_are_matched() {
    let place = (
        LR,
        "§\nfunction number f(Shape s) {\n  return match (s) {\n    Circle => 1\n    Square => 2\n  }\n}\n",
    );
    let union = "union Shape = Circle | Square";
    let rows = [
        "enum Shape { Circle, Square }",
        "enum Shape {\n  Circle,\n  Square,\n}",
        "enum Shape { case circle, square }",
        "enum Shape: String {\n  case circle = \"c\"\n  case square = \"s\"\n}",
        "enum Shape: string { case Circle = 'c'; case Square = 's'; }",
        "public enum Shape : byte { Circle, Square }",
        "enum class Shape(val n: Int) { Circle(1), Square(2) }",
        "const enum Shape { Circle = 1, Square = 2 }",
    ]
    .map(|written| [written, union, union]);
    assert_works((LR, place.1), &rows);
    // The types that the bounds name are no types here either.
    let generic = "union Shape<T> = Circle | Square";
    let place = (
        LR,
        "§\nfunction number f(Shape<string> s) {\n  return match (s) {\n    Circle => 1\n    Square => 2\n  }\n}\n",
    );
    let rows = [
        "enum Shape<T> where T: Fn(Red) -> Blue { Circle, Square }",
        "enum Shape<T>\nwhere\n    T: Iterator<Item = Red>,\n{\n    Circle,\n    Square,\n}",
        "enum Shape<T>\nwhere T: Named {\n  case circle, square\n}",
    ]
    .map(|written| [written, generic, generic]);
    assert_works(place, &rows);
}

/// An `enum` with no braces, above a record whose field isn't its case.
#[test]
fn an_enum_with_no_cases_above_a_record() {
    let place = (
        LR,
        "§\nrecord User { string id }\nfunction void f(Color c, User u) { log.info(c, u.id) }\n",
    );
    let union = "union Color = First | Second";
    assert_works(
        place,
        &[
            ["enum Color", union, union],
            ["enum Color : byte", union, union],
        ],
    );
}
