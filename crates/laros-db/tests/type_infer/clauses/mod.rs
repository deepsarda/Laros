//! `requires` and `uses` (Language specification → Clauses): which values each may name on which declaration, and
//! a value that's read where no clause names it. Who may call an exposed function. And the function that all of them
//! ask who the visitor is, and `Location`, which Laros provides itself.

mod a_union_that_is_provided;
mod the_address_of_the_page;
mod the_function_that_knows_the_visitor;
mod values_read_without_one;
mod what_a_provider_takes_and_gives;
mod what_each_may_name;
mod where_a_clause_goes;
mod who_may_call;

use laros_diagnostics::Message;

use crate::rows_in_a_project::assert_files;

const PAGE: &str = "routes/cart/page.lr";
const LAYOUT: &str = "routes/layout.lr";
const COMPONENT: &str = "ui/badge.component.lr";
const SERVER: &str = "routes/orders.server.lr";
const DATABASE: &str = "db/orders.lr";
const LIBRARY: &str = "lib/names.lr";

/// Values of each kind: `Viewer` is who's signed in, the provider of `Admin` can turn a caller away, `Cart` may be
/// missing and turns nobody away, `Rollout` is always there, and so is the store `Theme`.
const FILES: &[(&str, &str)] = &[
    (
        "identity.server.lr",
        r#"newtype UserId(string)
newtype SessionId(string)
record SessionData { UserId userId; SessionId id }
record Viewer { UserId userId; string name }
record Admin { UserId userId; number level }

@maxAge(30d)
session SessionData

@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId, name: "Asha" } }

@provides
function Result<Admin, Denial> admin() requires Viewer {
  if (Viewer.name != "Asha") { return Err(Forbidden) }
  return Ok(Admin { userId: Viewer.userId, level: 1 })
}

@public
expose function Viewer? getMe() uses Viewer? { return Viewer }
"#,
    ),
    (
        "shop.server.lr",
        r#"import { Viewer } from "./identity.server"

record Cart { number count }
record Rollout { boolean newCheckout }

@provides
function Cart? cart() uses Viewer? {
  if (Viewer == null) { return null }
  return Cart { count: Viewer.name.length }
}

@provides
function Rollout rollout() { return Rollout { newCheckout: true } }
"#,
    ),
    (
        "ui/theme.store.lr",
        "store Theme { mut boolean dark = false; function void toggle() { dark = !dark } }\n",
    ),
];

/// Where each name comes from that a program can use.
const IMPORTS: &[(&str, &str)] = &[
    ("Viewer", "~/identity.server"),
    ("UserId", "~/identity.server"),
    ("Admin", "~/identity.server"),
    ("getMe", "~/identity.server"),
    ("Cart", "~/shop.server"),
    ("Rollout", "~/shop.server"),
    ("Theme", "~/ui/theme.store"),
];

/// A file with its path, and what's said at each `«…»` in it. A right one has no mark.
type Row = (&'static str, &'static str, Vec<Message>);

fn imports_for(source: &str) -> String {
    let uses = |name: &str| {
        let mut words = source.split(|c: char| !c.is_alphanumeric());
        words.any(|word| word == name)
    };
    IMPORTS
        .iter()
        .filter(|(name, _)| uses(name))
        .map(|(name, path)| format!("import {{ {name} }} from \"{path}\"\n"))
        .collect()
}

/// Asserts that each file, beside the [`FILES`], has the errors at its marks, and that no stage has another one.
#[track_caller]
fn assert_errors(rows: Vec<Row>) {
    assert_errors_beside(FILES, imports_for, rows);
}

/// The same beside other files, with what `head` puts above each program.
#[track_caller]
pub(crate) fn assert_errors_beside(
    beside: &[(&str, &str)],
    head: impl Fn(&str) -> String,
    rows: Vec<Row>,
) {
    let with_head = |(path, program, says): Row| {
        let marked = format!("{}{program}\n", head(program));
        (path, marked, says)
    };
    let rows: Vec<_> = rows.into_iter().map(with_head).collect();
    let files = rows.iter();
    let files = files.map(|(path, marked, says)| (*path, marked.as_str(), says.clone()));
    assert_files(beside, files.collect());
}
