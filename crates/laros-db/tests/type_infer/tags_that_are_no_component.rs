//! A tag with a capital letter is a component, a store or one of the library's, like `Boundary`: a record, a union or a
//! newtype shows nothing by itself (Language specification → Markup → Tags).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T029;

use crate::clauses::assert_errors_beside;

const PAGE: &str = "routes/people/page.lr";

const FILES: &[(&str, &str)] = &[
    (
        "lib/people.lr",
        "\
record User { string name }
union Plan = Free | Pro
newtype Email(string)
",
    ),
    (
        "ui/user-card.component.lr",
        "\
import { User } from \"~/lib/people\"

component UserCard(User user, Markup? children) { <p>@{user.name} @{children ?? nothing}</p> }
",
    ),
    (
        "ui/theme.store.lr",
        "store Theme { mut string mode = \"light\" }\n",
    ),
];

fn imports_for(source: &str) -> String {
    let files = [
        ("User", "~/lib/people"),
        ("Plan", "~/lib/people"),
        ("Email", "~/lib/people"),
        ("UserCard", "~/ui/user-card.component"),
        ("Theme", "~/ui/theme.store"),
    ];
    let uses = |name: &str| {
        let mut words = source.split(|c: char| !c.is_alphanumeric());
        words.any(|word| word == name)
    };
    let used = files.iter().filter(|(name, _)| uses(name));
    used.map(|(name, file)| format!("import {{ {name} }} from \"{file}\"\n"))
        .collect()
}

#[track_caller]
fn assert_errors(rows: Vec<(&'static str, Vec<Message>)>) {
    let rows = rows
        .into_iter()
        .map(|(program, says)| (PAGE, program, says));
    assert_errors_beside(FILES, imports_for, rows.collect());
}

fn no_component(name: &str, kind: &str) -> Vec<Message> {
    vec![T029::NotAComponent { name, kind }.into()]
}

#[test]
fn a_type_written_as_a_tag_is_an_error() {
    assert_errors(vec![
        (
            "page People() { <«User» name=\"Asha\" /> }",
            no_component("User", "a record"),
        ),
        (
            "page People() { <«User»>Asha</User> }",
            no_component("User", "a record"),
        ),
        (
            "page People() { <main><h1>Plans</h1><«Plan» /></main> }",
            no_component("Plan", "a union"),
        ),
        (
            "page People() { <«Email» value=\"asha@shop.example\" /> }",
            no_component("Email", "a newtype"),
        ),
        // In a branch and in a row.
        (
            "\
page People() {
  <ul>@for (string name of [\"Asha\"]; key name) { <li>@if (name.length > 2) { <«User» name=@{name} /> }</li> }</ul>
}",
            no_component("User", "a record"),
        ),
        // Of the file itself.
        (
            "record Person { string name }\npage People() { <«Person» name=\"Asha\" /> }",
            no_component("Person", "a record"),
        ),
    ]);
}

#[test]
fn a_component_a_store_and_a_boundary_are_right_as_tags() {
    assert_errors(vec![
        (
            "page People() { <UserCard user=@{User { name: \"Asha\" }} /> }",
            vec![],
        ),
        (
            "page People() { <UserCard user=@{User { name: \"Asha\" }}>Hello</UserCard> }",
            vec![],
        ),
        (
            "page People() { <Theme mode=\"dark\"><p>Night</p></Theme> }",
            vec![],
        ),
        (
            "page People() { <Boundary><p>Night</p> @catch (err, ctx) { <p>Something went wrong.</p> }</Boundary> }",
            vec![],
        ),
        (
            "component Person(string name) { <p>@{name}</p> }\npage People() { <Person name=\"Asha\" /> }",
            vec![],
        ),
        // It's a value there, and its field shows.
        (
            "page People() {\n  User user = User { name: \"Asha\" }\n  <p>@{user.name}</p>\n}",
            vec![],
        ),
    ]);
}
