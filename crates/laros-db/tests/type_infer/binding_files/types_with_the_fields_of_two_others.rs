//! "`A & B` of object types, interfaces or classes has the fields of both, and of two with one name the last counts"
//! (Compiler → 11. Type checking → At a package's and a binding file's boundary).

use laros_diagnostics::messages::{T010, T014, T015};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::{LIB, PEOPLE, STORE};

/// A row is a whole function `show` of an ordinary file.
const MEMBERS: InProject<'static> = InProject {
    path: "lib/members.lr",
    before: "\
import { aged, all, put, greet, User, Shape, Member, Placed, Tagged, Tree } from \"~/bindings/members.ts\"
import { Failed, Drawn, Boss, UserId, Known, Loose } from \"~/bindings/members.ts\"
record Mine { string name; number age }
record Unsure { string name; string age }",
    beside: &[
        ("bindings/members.ts", include_str!("members.ts")),
        PEOPLE,
        STORE,
    ],
    ..LIB
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

#[test]
fn it_has_the_fields_and_the_functions_of_both() {
    MEMBERS.assert_types(&[
        // `role` may be missing in a `User`, and never in a `Member`.
        (
            "function string show(Member it) { return \"@{it.name} @{it.role}\" }",
            &[
                "it: Member",
                "it.name: string",
                "it: Member",
                "it.role: string",
                "\"@{it.name} @{it.role}\": string",
            ],
        ),
        (
            "function Instant show(Member it) { return it.joined }",
            &["it: Member", "it.joined: Instant"],
        ),
        // One of the two is in another file.
        (
            "function string show(Placed it) { return it.city }",
            &["it: Placed", "it.city: string"],
        ),
        (
            "function number show(Tagged<number> it) { return it.value }",
            &["it: Tagged<number>", "it.value: number"],
        ),
        (
            "function List<Tree> show(Tree it) { return it.children }",
            &["it: Tree", "it.children: List<Tree>"],
        ),
        (
            "function string show(Failed it) { return \"@{it.code} @{it.message}\" }",
            &[
                "it: Failed",
                "it.code: string",
                "it: Failed",
                "it.message: string",
                "\"@{it.code} @{it.message}\": string",
            ],
        ),
        (
            "function Result<number, JsError> show(Drawn it) { return it.area() }",
            &["it: Drawn", "it.area(): Result<number, JsError>"],
        ),
        // An interface that extends one.
        (
            "function string show(Boss it) { return it.role }",
            &["it: Boss", "it.role: string"],
        ),
        // Without a name of its own, it goes by its text.
        (
            "function Result<number, JsError> show() { return Ok((aged()?).age) }",
            &[
                "aged(): Result<User & { age: number }, JsError>",
                "aged()?: User & { age: number }",
                "(aged()?): User & { age: number }",
                "(aged()?).age: number",
                "Ok((aged()?).age): Result<number, JsError>",
            ],
        ),
    ]);
}

#[test]
fn a_name_that_neither_of_the_two_has_is_an_error() {
    MEMBERS.assert_mistakes(vec![
        (
            "function string show(Member it) { return «it.phone» }",
            no_member("Member", "phone"),
            "function string show(Member it) { return it.name }",
        ),
        (
            "function string show(Placed it) { return «it.phone» }",
            no_member("Placed", "phone"),
            "function string show(Placed it) { return it.city }",
        ),
        (
            "function string show(Boss it) { return «it.phone» }",
            no_member("Boss", "phone"),
            "function number show(Boss it) { return it.reports }",
        ),
        (
            "function string show(Failed it) { return «it.phone» }",
            no_member("Failed", "phone"),
            "function string show(Failed it) { return it.message }",
        ),
        (
            "function Result<string, JsError> show() { return Ok(«(aged()?).phone») }",
            no_member("User & { age: number }", "phone"),
            "function Result<string, JsError> show() { return Ok((aged()?).name) }",
        ),
        // What's there has its type.
        (
            "function number show(Member it) { return «it.role» }",
            mismatch("string", "number"),
            "function string show(Member it) { return it.role }",
        ),
        (
            "function string show(User it) { return «it.role» }",
            mismatch("string?", "string"),
            "function string show(Member it) { return it.role }",
        ),
        (
            "function string show(Tagged<number> it) { return «it.value» }",
            mismatch("number", "string"),
            "function string show(Tagged<string> it) { return it.value }",
        ),
    ]);
}

#[test]
fn it_goes_where_one_of_the_two_is_expected() {
    MEMBERS.assert_right(&[
        "function Result<string, JsError> show(Member it) { return greet(it) }",
        "function User show(Placed it) { return it }",
        "function Shape show(Drawn it) { return it }",
        "function Member show(Boss it) { return it }",
        // A record of yours with the fields of both, there and back.
        "function Result<Mine, JsError> show() { return aged() }",
        "function Result<List<Mine>, JsError> show() { return all() }",
        "function Result<void, JsError> show(Mine it) { return put(it) }",
        "function Result<void, JsError> show() { return put({ name: \"Asha\", age: 30 }) }",
    ]);
    MEMBERS.assert_mistakes(vec![
        (
            "function Result<Unsure, JsError> show() { return Ok(«aged()?») }",
            T010::FieldDiffers {
                from: "User & { age: number }",
                field: "age",
                found: "number",
                to: "Unsure",
                expected: "string",
            }
            .into(),
            "function Result<Mine, JsError> show() { return Ok(aged()?) }",
        ),
        (
            "function Result<void, JsError> show(User it) { return put(«it») }",
            mismatch("User", "User & { age: number }"),
            "function Result<string, JsError> show(User it) { return greet(it) }",
        ),
        (
            "function Result<void, JsError> show() { return put(«{ name: \"Asha\" }») }",
            T015::MissingField {
                record: "User & { age: number }",
                field: "age",
            }
            .into(),
            "function Result<string, JsError> show() { return greet({ name: \"Asha\" }) }",
        ),
        (
            "function Result<void, JsError> show() { return put({ name: \"Asha\", age: «\"30\"» }) }",
            mismatch("string", "number"),
            "function Result<void, JsError> show() { return put({ name: \"Asha\", age: 30 }) }",
        ),
    ]);
}

/// A text with a brand, an object with any name, and a type parameter: these aren't read yet, and correct code with them
/// has no error.
#[test]
fn one_of_which_a_part_is_no_object_type_has_no_error() {
    MEMBERS.assert_right(&[
        "function string show(UserId id) { return id }",
        "function string show(Known it) { return it.name }",
        "function number show(Known it) { return it.visits }",
        "function number show(Loose<User> it) { return it.extra }",
    ]);
}
