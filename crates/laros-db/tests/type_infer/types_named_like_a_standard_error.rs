//! "The four standard errors are the exception: a type of yours can't be called `NotFound`, `Conflict`, `Gone` or
//! `Unprocessable`, since its errors would quietly lose their status" (Language specification → Declarations → Scope,
//! rule 3). The error stands where the name is made. Behind it the name means the project's type, so nothing that uses
//! it has an error of its own.

use laros_diagnostics::{Message, messages::F005};

use crate::rows_in_a_project::assert_files;

const THINGS: (&str, &str) = ("lib/things.lr", "record Thing { string id }\n");
const POSTS: (&str, &str) = (
    "bindings/posts.ts",
    "export type NotFound = { id: string };\n",
);
const HTTP_KIT: (&str, &str) = (
    ".laros/npm/http-kit.json",
    r#"{
  "exports": { ".": { "NotFound": { "type": { "named": { "name": "NotFound" } } } } },
  "types": { "NotFound": { "fields": [{ "name": "id", "type": "string" }] } }
}"#,
);

fn taken(name: &str) -> Vec<Message> {
    vec![F005::StandardErrorType { name }.into()]
}

#[test]
fn a_type_with_the_name_of_a_standard_error_is_one_error_at_its_declaration() {
    let rows = [
        (
            "record «NotFound» { string id }
union GetError = NotFound | Locked
function Result<string, NotFound> find() { return Err(NotFound { id: \"a\" }) }
",
            "NotFound",
        ),
        (
            "record «Gone» {}\nfunction Result<string, Gone> find() { return Err(Gone) }\n",
            "Gone",
        ),
        (
            "newtype «Conflict»(string)\nfunction Conflict of(string text) { return Conflict(text) }\n",
            "Conflict",
        ),
        (
            "union «Unprocessable» = Empty | Long(number by)
function boolean isEmpty(Unprocessable it) { return it is Empty }
",
            "Unprocessable",
        ),
    ];
    let rows = rows.map(|(text, name)| ("lib/a.lr", text, taken(name)));
    assert_files(&[], rows.into());
}

#[test]
fn a_file_that_imports_a_type_with_the_name_of_a_standard_error_has_none_of_its_own() {
    let importing = "\
import { NotFound } from \"./errors\"
function string idOf(NotFound it) { return it.id }
";
    assert_files(
        &[("lib/a.lr", importing)],
        vec![(
            "lib/errors.lr",
            "record «NotFound» { string id }\n",
            taken("NotFound"),
        )],
    );
}

#[test]
fn an_import_that_makes_the_name_of_a_standard_error_has_the_error() {
    let rows = [
        ("«Thing as Gone»", "./things", "Gone"),
        ("«NotFound»", "http-kit", "NotFound"),
        ("«NotFound»", "~/bindings/posts.ts", "NotFound"),
    ];
    let texts = rows.map(|(import, from, name)| {
        let uses = format!("function string idOf({name} it) {{ return it.id }}");
        format!("import {{ {import} }} from \"{from}\"\n{uses}\n")
    });
    let rows = texts.iter().zip(rows);
    let rows = rows.map(|(text, (.., name))| ("lib/a.lr", text.as_str(), taken(name)));
    assert_files(&[THINGS, HTTP_KIT, POSTS], rows.collect());
}

#[test]
fn a_longer_name_another_name_for_an_import_and_a_page_have_no_error() {
    let own = "\
import { NotFound as Missing } from \"http-kit\"
record PostNotFound { string slug }
union GetError = NotFound | type PostNotFound
function string idOf(Missing it) { return it.id }
function Result<string, GetError> find() { return Err(NotFound) }
";
    let page = "page NotFound() { <h1>Nothing here</h1> }\n";
    assert_files(
        &[HTTP_KIT],
        vec![
            ("lib/a.lr", own, vec![]),
            ("routes/not-found.lr", page, vec![]),
        ],
    );
}
