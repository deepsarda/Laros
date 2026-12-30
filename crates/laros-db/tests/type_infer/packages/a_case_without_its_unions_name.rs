//! "A member of a tagged union is built by its case name, `System { content: "Answer briefly." }`, and the compiler writes
//! the tag" (API reference → 7.3 → Building a package's object). Only the expected type knows the name, so these rows
//! read what people are shown, where name lookup has its say too.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F007, F034, T012, T015};

use crate::rows_in_a_project::assert_shown;

/// Checks functions `work` of a file that imports the package's types.
#[track_caller]
fn assert_work(rows: Vec<(&str, Vec<Message>)>) {
    let file = |work| {
        format!("import {{ Message, Question, send }} from \"~/bindings/events.ts\"\n\n{work}\n")
    };
    let files: Vec<_> = rows
        .into_iter()
        .map(|(work, says)| (file(work), says))
        .collect();
    assert_shown(
        &[("bindings/events.ts", include_str!("events.ts"))],
        files
            .iter()
            .map(|(text, says)| ("lib/work.server.lr", text.as_str(), says.clone()))
            .collect(),
    );
}

#[test]
fn a_case_stands_alone_in_front_of_braces_where_its_union_is_expected() {
    let right = [
        "function Message work(string q) { return System { content: q } }",
        "function Message? work(string q) { Message? first = User { content: q, name: \"Asha\" }\n return first }",
        "function Result<void, JsError> work(string q) { return send([System { content: \"Be brief.\" }, User { content: q }]) }",
        "function List<Message> work(List<string> all, boolean asked) { return all.map((string it) => if (asked) User { content: it } else System { content: it }) }",
        "function Message work(Message first = System { content: \"Be brief.\" }) { return first }",
        // An item of a list, where a text could stand as well.
        "function Question work(string q) { return { by: \"Asha\", content: [Text { text: q }, ImageUrl { image_url: { url: q } }] } }",
        "function Question work(string q) { return { by: \"Asha\", content: [{ type: \"text\", text: q }] } }",
    ];
    assert_work(right.map(|work| (work, vec![])).into());
}

/// Its name means nothing where no union has such a case.
#[test]
fn a_case_that_no_expected_union_has_is_an_unknown_type() {
    let no_type = |name| vec![Message::from(F034::Unknown { name })];
    assert_work(vec![
        (
            "function number work(string q) { return «System» { content: q } }",
            no_type("System"),
        ),
        (
            "function Message work(string q) { return «Sytem» { content: q } }",
            no_type("Sytem"),
        ),
    ]);
}

#[test]
fn the_braces_behind_a_case_alone_are_checked_as_behind_its_unions_name() {
    assert_work(vec![
        (
            "function Message work(string q) { return System { «contnt»: q } }",
            vec![
                T015::NearField {
                    record: "SystemMessage",
                    field: "contnt",
                    near: "content",
                }
                .into(),
            ],
        ),
        (
            "function Message work() { return System { content: «nope» } }",
            vec![F007::UnknownOrAText { name: "nope" }.into()],
        ),
    ]);
}

/// "A package's case that has the name of a type of yours … is a compile error when it's written bare" (Language
/// specification → Types → What can be a member, rule 6), and a `User` of yours is never a `Message`.
#[test]
fn a_case_alone_with_the_name_of_a_record_of_yours_names_two_things() {
    assert_work(vec![
        (
            "record User { string name }\nfunction Message work(string q) { return «User { content: q }» }",
            vec![
                T012::NamesTwoThingsWithoutText {
                    case: "User",
                    found: "SystemMessage | UserMessage",
                }
                .into(),
            ],
        ),
        (
            "record User { string name }\nfunction Message work(string q) { return Message.User { content: q } }",
            vec![],
        ),
        (
            "record User { string name }\nfunction User work(string q) { return User { name: q } }",
            vec![],
        ),
    ]);
}
