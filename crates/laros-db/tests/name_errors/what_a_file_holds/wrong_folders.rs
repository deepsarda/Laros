//! "A kind is valid only in its folder" (Language specification → Modules → File kinds). What a file
//! there was meant to be can't be told: "it has to move or to change its name, and either may change what
//! it's to hold and what it shares". So the error of its folder is the one error, whatever declarations the
//! file has, and whatever word stands before them.

use laros_diagnostics::messages::{F014, F015, F016, F019, F052};

use crate::{assert_errors_and_misnamed, error};

/// Texts that each would be an error in a file of the kind that the name says, or in an ordinary one: one
/// that lacks what the file is there for (`F059`), one with what it doesn't take (`F057`), ones with a
/// second page, layout or block (`F058`), and ones with an `export` or an `expose` where none is taken, or
/// before what takes none anywhere (`F060`).
const TEXTS: [&str; 8] = [
    "",
    "store Cart { mut number count = 0 }\n",
    "page Home() { <h1>Home</h1> }\npage About() { <h1>About</h1> }\n",
    "layout Main(Markup children) { <p>@{children}</p> }\nlayout Wide(Markup children) { <p>@{children}</p> }\n",
    "tag Todos\ncollection Post from \"content/blog/*.md\" { string title }\n",
    "export function number one() { return 1 }\nexport record Todo { string title }\n",
    "@public expose function number one() { return 1 }\n",
    "expose record Todo { string title }\nexport theme Dark { }\n",
];

#[test]
fn a_file_in_the_wrong_folder_has_the_error_of_its_folder_alone() {
    let [page, layout, not_found] = ["page.lr", "layout.lr", "not-found.lr"];
    let (forbidden, route) = ("forbidden.lr", "route.server.lr");
    let for_the_database = F052::Ending {
        file: "todos.server.lr",
        right: "todos.lr",
    };
    for (path, folder) in [
        ("lib/page.lr", error(F014::Page { file: page })),
        ("lib/layout.lr", error(F014::Layout { file: layout })),
        (
            "lib/not-found.lr",
            error(F014::NotFound { file: not_found }),
        ),
        (
            "lib/forbidden.lr",
            error(F014::Forbidden { file: forbidden }),
        ),
        ("lib/route.server.lr", error(F014::Route { file: route })),
        ("lib/tokens.lr", error(F015::Tokens { file: "tokens.lr" })),
        (
            "lib/app.config.lr",
            error(F015::Config {
                file: "app.config.lr",
            }),
        ),
        (
            "db/todos.server.lr",
            error(for_the_database)
                .renamed_to("db/todos.lr")
                .that_some_mean(),
        ),
        ("db/page.lr", error(F052::WholeName { file: page })),
        ("db/old/todos.lr", error(F016 {})),
        ("static/seed.server.lr", error(F019 {})),
        ("static/seed.lr", error(F019 {})),
    ] {
        for text in TEXTS {
            // What stands beside its block is an error of how `app.config.lr` is written, in any folder.
            if path.ends_with("app.config.lr") && !text.is_empty() {
                continue;
            }
            println!("{path}:\n{text}");
            assert_errors_and_misnamed(&[(path, text)], (path, &folder), &[]);
        }
    }
}
