//! "A kind is valid only in its folder" (Language specification → Modules → File kinds). What a file
//! there was meant to be can't be told: "it has to move or to change its name, and either may change what
//! it's to hold and what it shares". So the error of its folder is the one error, whatever declarations the
//! file has, and whatever word stands before them.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F014, F015, F016, F018, F019},
};

use crate::{assert_errors_and_misnamed, error};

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
    let routes = |path: &str, name: &str, of: Arg, many: Arg| {
        (
            String::from(path),
            error(F014 {
                file: name,
                kind: of,
                kinds: many,
                name: path,
            }),
        )
    };
    let root = |path: &str, name: &str, of: Arg| {
        (
            String::from(path),
            error(F015 {
                file: name,
                kind: of,
                name: path,
            }),
        )
    };
    for (path, folder) in [
        routes(
            "lib/page.lr",
            "page.lr",
            Arg::from(NoteId::PageFile),
            Arg::from(NoteId::PageFiles),
        ),
        routes(
            "lib/layout.lr",
            "layout.lr",
            Arg::from(NoteId::LayoutFile),
            Arg::from(NoteId::LayoutFiles),
        ),
        routes(
            "lib/not-found.lr",
            "not-found.lr",
            Arg::from(NoteId::NotFoundFile),
            Arg::from(NoteId::NotFoundFiles),
        ),
        routes(
            "lib/forbidden.lr",
            "forbidden.lr",
            Arg::from(NoteId::ForbiddenFile),
            Arg::from(NoteId::ForbiddenFiles),
        ),
        routes(
            "lib/route.server.lr",
            "route.server.lr",
            Arg::from(NoteId::RouteFile),
            Arg::from(NoteId::RouteFiles),
        ),
        root("lib/tokens.lr", "tokens.lr", Arg::from(NoteId::TokensFile)),
        root(
            "lib/app.config.lr",
            "app.config.lr",
            Arg::from(NoteId::ConfigFile),
        ),
        (
            String::from("db/todos.server.lr"),
            error(F018 {
                file: "db/todos.server.lr",
                kind: NoteId::ServerFile,
                right: "db/todos.lr",
            }),
        ),
        (
            String::from("db/old/todos.lr"),
            error(F016 {
                file: "db/old/todos.lr",
            }),
        ),
        (
            String::from("static/seed.server.lr"),
            error(F019 {
                file: "static/seed.server.lr",
            }),
        ),
        (
            String::from("static/seed.lr"),
            error(F019 {
                file: "static/seed.lr",
            }),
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
