//! What stands behind a `return` where none can stand "is still read, so it adds none" (Language
//! specification → Declarations → Components, pages and layouts, rule 8): its names are looked up as ever, in
//! a body, in a loop, in a block that something takes the value of, and in an `after response` block.

use laros_diagnostics::messages::S180;

use crate::{Expected, assert_errors, error, unknown, unknown_or_text};

const COMPONENT: &str = "components/a.component.lr";
const SERVER: &str = "lib/a.server.lr";

fn last(kind: &'static str) -> Expected {
    error(S180::Last { kind })
}

#[test]
fn the_names_behind_a_refused_return_are_looked_up() {
    for (path, file, refused, name) in [
        (
            COMPONENT,
            "component A(string s) {\n  number n = 1\n  «return» <p title=@{s}>@{n} @{«wrong1»}</p>\n}\n",
            last("component").rewritten_with(" ", ""),
            unknown("wrong1", None),
        ),
        (
            "routes/page.lr",
            "page Home() {\n  number n = 1\n  «return» <p>@{n} @{«wrong1»}</p>\n}\n",
            last("page").rewritten_with(" ", ""),
            unknown("wrong1", None),
        ),
        (
            "routes/layout.lr",
            "layout Frame(Markup children) { «return» <main>@{children} @{«wrong1»}</main> }\n",
            last("layout").rewritten_with(" ", ""),
            unknown("wrong1", None),
        ),
        // The word left the loop, so it has no quick fix.
        (
            COMPONENT,
            "component A(List<string> l) {\n  for (string s of l; key s) {\n    string t = s\n    «return» (\n      <p>@{t} @{«wrong1»}</p>\n    )\n  }\n}\n",
            last("component"),
            unknown("wrong1", None),
        ),
        (
            COMPONENT,
            "component A(string s) {\n  <p>@{match (s) { \"a\" => { «return» «wrong1» }; _ => s }}</p>\n}\n",
            last("component").rewritten_with(" ", ""),
            unknown("wrong1", None),
        ),
        (
            SERVER,
            "function void save(string a) {\n  after response { «return» [a, «wrong1»] }\n}\n",
            error(S180::AfterResponse {}).rewritten_with(" ", ""),
            // It stands beside a text.
            unknown_or_text("wrong1"),
        ),
    ] {
        println!("{file}");
        assert_errors(&[(path, file)], &[refused, name]);
    }
}
