//! "A kind is valid only in its folder" (Language specification → Modules → File kinds). What a file
//! there was meant to be can't be told: "it has to move or to change its name, and either may change what
//! it's to hold and what it shares". So the error of its folder is the one error, whatever declarations the
//! file has, and whatever word stands before them.

use laros_diagnostics::Code;

use crate::{assert_errors_and_misnamed, error};

const IN_DB: &str = "db/ holds only database files and their tests, and";
const IN_STATIC: &str = "static/ serves its files as they are, so";

/// Texts that each would be an error in a file of the kind that the name says, or in an ordinary one: one
/// that lacks what the file is there for (`F059`), one with what it doesn't take (`F057`), ones with a
/// second page, layout or block (`F058`), and ones with an `export` or an `expose` where none is taken, or
/// before what takes none anywhere (`F060`).
const TEXTS: [&str; 8] = [
    "",
    "store Cart { mut number count = 0 }\n",
    "page Home() { <h1>Home</h1> }\npage About() { <h1>About</h1> }\n",
    "layout Main(Markup children) { <p>a</p> }\nlayout Wide(Markup children) { <p>a</p> }\n",
    "tag Todos\ncollection Post from \"content/blog/*.md\" { string title }\n",
    "export function number one() { return 1 }\nexport record Todo { string title }\n",
    "expose function number one() { return 1 }\n",
    "expose record Todo { string title }\nexport theme Dark { }\n",
];

#[test]
fn a_file_in_the_wrong_folder_has_the_error_of_its_folder_alone() {
    let routes = |path: &str, name: &str, of: &str, many: &str| {
        (
            String::from(path),
            error(
                Code::F014,
                &format!("{name} is the file of {of}, and {many} live under routes/"),
                &format!("Move {path} under routes/, or rename it."),
            ),
        )
    };
    let root = |path: &str, name: &str, of: &str| {
        (
            String::from(path),
            error(
                Code::F015,
                &format!("{name} is the file of {of}, and it lives at the project root"),
                &format!("Move {path} to the project root, or rename it."),
            ),
        )
    };
    for (path, folder) in [
        routes("lib/page.lr", "page.lr", "a page", "pages"),
        routes("lib/layout.lr", "layout.lr", "a layout", "layouts"),
        routes(
            "lib/not-found.lr",
            "not-found.lr",
            "a not-found page",
            "not-found pages",
        ),
        routes(
            "lib/forbidden.lr",
            "forbidden.lr",
            "a forbidden page",
            "forbidden pages",
        ),
        routes(
            "lib/route.server.lr",
            "route.server.lr",
            "a server route",
            "server routes",
        ),
        root("lib/tokens.lr", "tokens.lr", "the design tokens"),
        root("lib/app.config.lr", "app.config.lr", "the project's config"),
        (
            String::from("db/todos.server.lr"),
            error(
                Code::F018,
                &format!("{IN_DB} db/todos.server.lr ends like a server file"),
                "Rename it to db/todos.lr, or move it out of db/.",
            ),
        ),
        (
            String::from("db/old/todos.lr"),
            error(
                Code::F016,
                &format!("{IN_DB} db/old/todos.lr is in a folder inside it"),
                "Move it directly into db/, or out of db/.",
            ),
        ),
        (
            String::from("static/seed.server.lr"),
            error(
                Code::F019,
                &format!("{IN_STATIC} static/seed.server.lr would publish its code"),
                "Move it out of static/, or give it an ending like .txt if it's meant to be served as text.",
            ),
        ),
        (
            String::from("static/seed.lr"),
            error(
                Code::F019,
                &format!("{IN_STATIC} static/seed.lr would publish its code"),
                "Move it out of static/, or give it an ending like .txt if it's meant to be served as text.",
            ),
        ),
    ] {
        for text in TEXTS {
            // What stands beside its block is an error of how `app.config.lr` is written, in any folder.
            if path.ends_with("app.config.lr") && !text.is_empty() {
                continue;
            }
            println!("{path}:\n{text}");
            assert_errors_and_misnamed(&[(&path, text)], (&path, &folder), &[]);
        }
    }
}
