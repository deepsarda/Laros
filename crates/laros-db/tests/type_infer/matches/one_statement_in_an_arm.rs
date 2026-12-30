//! `Ok(post) => return post` and `Err(e) => failed = e`, in a `match` that's "a statement of its own, or all of a
//! lambda's body" (Language specification → Patterns → Arms, rule 3). What the statement returns or assigns has to
//! fit, as it has to anywhere else.

use crate::programs::{Around, assert_rows, does_not_fit};

/// Each row is a whole function `f`.
const FILE: Around = Around {
    path: "lib/a.lr",
    item: "f",
    before: "\
record Post { string title }
function Result<Post, string> load(string id) { return if (id == \"\") Err(\"no id\") else Ok(Post { title: id }) }
",
    after: "",
};

#[test]
fn an_arm_that_returns_or_assigns_gives_what_the_function_and_the_variable_take() {
    let rows: &[(&str, &[&str])] = &[
        (
            "\
function Post f(string id) {
  mut string failed = \"\"
  match (load(id)) {
    Ok(post) => return post
    Err(e) => failed = e
  }
  return Post { title: failed }
}",
            &[
                "\"\": string",
                "id: string",
                "load(id): Result<Post, string>",
                "post: Post",
                "failed: string",
                "e: string",
                "match (load(id)) { Ok(post) => return post Err(e) => failed = e }: void",
                "failed: string",
                "Post { title: failed }: Post",
            ],
        ),
        (
            "function string f(number n) {\n  match (n) {\n    1 => return \"one\"\n    _ => return \"many\"\n  }\n}",
            &[
                "n: number",
                "\"one\": string",
                "\"many\": string",
                "match (n) { 1 => return \"one\" _ => return \"many\" }: never",
            ],
        ),
        (
            "function List<string> f(List<number> all) {\n  return all.map((number n) => match (n) { 1 => return \"one\"; _ => \"many\" })\n}",
            &[
                "all: List<number>",
                "n: number",
                "\"one\": string",
                "\"many\": string",
                "match (n) { 1 => return \"one\"; _ => \"many\" }: string",
                "(number n) => match (n) { 1 => return \"one\"; _ => \"many\" }: (number) => string",
                "all.map((number n) => match (n) { 1 => return \"one\"; _ => \"many\" }): List<string>",
            ],
        ),
    ];
    let wrong = vec![
        (
            "function string f(number n) {\n  match (n) {\n    1 => return «1»\n    _ => return \"many\"\n  }\n}",
            vec![does_not_fit("number", "string").into()],
        ),
        (
            "function string f(number n) {\n  mut string shown = \"\"\n  match (n) { 1 => shown = «1»; _ => {} }\n  return shown\n}",
            vec![does_not_fit("number", "string").into()],
        ),
        // The function gives what its last statement does, and an assignment gives nothing.
        (
            "function string f(number n) {\n  mut string shown = \"\"\n  «match (n) { 1 => shown = \"one\"; _ => return \"many\" }»\n}",
            vec![does_not_fit("void", "string").into()],
        ),
    ];
    assert_rows(FILE, rows, wrong);
}
