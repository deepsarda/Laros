//! What a test for `null` says about a component's own state, which can change while the page is open, and about a
//! constant of the file, which can't (Language specification → Expressions → How long a narrowing lasts, rules 1 and 3).

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const CARD: InProject<'static> = InProject {
    path: "components/user-card.component.lr",
    item: "UserCard",
    before: "\
record User { string name }
User? admin = User { name: \"Asha\" }

component UserCard(void greet(string name), void welcome(User who)) {
  mut User? user = null",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// The state's first value comes before each row.
const FIRST: &str = "null: User?";

fn ended(name: &'static str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

#[test]
fn a_test_narrows_a_components_state_in_markup_and_in_initializers() {
    let tested = [
        FIRST,
        "user: User?",
        "null: User?",
        "user != null: boolean",
        "user: User",
        "user.name: string",
    ];
    let value = [
        &tested[..],
        &[
            "\"\": string",
            "if (user != null) user.name else \"\": string",
        ],
    ]
    .concat();
    CARD.assert_types(&[
        ("if (user != null) { <p>@{user.name}</p> }", &tested),
        (
            "<div>@if (user != null) { <p>@{user.name}</p> }</div>",
            &tested,
        ),
        (
            "derived string name = if (user != null) user.name else \"\"",
            &value,
        ),
        (
            "<p title=@{if (user != null) user.name else \"\"}>Hello</p>",
            &value,
        ),
    ]);
}

#[test]
fn a_test_says_nothing_about_a_components_state_in_code_that_runs_once() {
    let copied = "User? now = user\n  if (now != null) { greet(now.name) }";
    CARD.assert_mistakes(vec![
        (
            "if (user != null) { <button on:click=@{() => greet(«user.name»)}>Hi</button> }",
            ended("user"),
            "match (user) {\n  null => <p>Nobody</p>\n  User u => <button on:click=@{() => greet(u.name)}>Hi</button>\n}",
        ),
        (
            "function void hello() {\n  if (user != null) { greet(«user.name») }\n}",
            ended("user"),
            &format!("function void hello() {{\n  {copied}\n}}"),
        ),
        // What's derived from it changes with it.
        (
            "derived string? first = user?.name\n  if (first != null) { <button on:click=@{() => greet(«first»)}>Hi</button> }",
            ended("first"),
            "derived string? first = user?.name\n  if (first != null) { <button on:click=@{() => greet(first ?? \"\")}>Hi</button> }",
        ),
        // The value itself, passed on.
        (
            "function void hello() {\n  if (user != null) { welcome(«user») }\n}",
            ended("user"),
            "function void hello() {\n  User? now = user\n  if (now != null) { welcome(now) }\n}",
        ),
        (
            "effect {\n  if (user != null) { log.info(\"hello\", name: «user.name») }\n}",
            ended("user"),
            "effect {\n  User? now = user\n  if (now != null) { log.info(\"hello\", name: now.name) }\n}",
        ),
    ]);
}

/// The correct row has the constant where the mistake has the state.
#[test]
fn a_test_narrows_a_constant_of_the_file_where_it_does_not_narrow_state() {
    CARD.assert_mistakes(vec![
        (
            "function void hello() {\n  if (user != null) { greet(«user.name») }\n}",
            ended("user"),
            "function void hello() {\n  if (admin != null) { greet(admin.name) }\n}",
        ),
        (
            "if (user != null) { <button on:click=@{() => greet(«user.name»)}>Hi</button> }",
            ended("user"),
            "if (admin != null) { <button on:click=@{() => greet(admin.name)}>Hi</button> }",
        ),
    ]);
}

#[test]
fn a_test_narrows_a_constant_of_the_file_in_a_function_and_in_a_lambda() {
    let function = InProject {
        path: "lib/greetings.lr",
        item: "greetings",
        before: "\
record User { string name }
User? admin = User { name: \"Asha\" }

function List<string> greetings(List<string> words) {",
        after: "  return words\n}\n",
        beside: &[],
        without_a_type: &[],
    };
    let tested = ["admin: User?", "null: User?", "admin != null: boolean"];
    let in_the_function = [&tested[..], &["admin: User", "admin.name: string"]].concat();
    let in_a_lambda = [
        &tested[..],
        &[
            "words: List<string>",
            "w: string",
            "admin: User",
            "admin.name: string",
            "\"@{w} @{admin.name}\": string",
            "(string w) => \"@{w} @{admin.name}\": (string) => string",
            "words.map((string w) => \"@{w} @{admin.name}\"): List<string>",
        ],
    ]
    .concat();
    let last = ["words: List<string>"];
    function.assert_types(&[
        (
            "if (admin != null) { return [admin.name] }",
            &[&in_the_function[..], &["[admin.name]: List<string>"], &last].concat(),
        ),
        (
            "if (admin != null) { return words.map((string w) => \"@{w} @{admin.name}\") }",
            &[&in_a_lambda[..], &last].concat(),
        ),
    ]);
    // A `mut` of the function: the lambda might run once it's assigned again.
    function.assert_mistakes(vec![(
        "mut User? user = admin\nif (user != null) { return words.map((string w) => \"@{w} @{«user.name»}\") }",
        ended("user"),
        "if (admin != null) { return words.map((string w) => \"@{w} @{admin.name}\") }",
    )]);
}
