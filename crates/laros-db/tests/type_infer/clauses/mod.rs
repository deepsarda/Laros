//! `requires` and `uses` (Language specification → Clauses): which values each may name on which declaration, and
//! a value that's read where no clause names it. And the function that all of them ask who the visitor is.

mod the_function_that_knows_the_visitor;
mod values_read_without_one;
mod what_each_may_name;

use laros_diagnostics::Message;

use crate::RenderedDiag;
use crate::lost_parts::{errors_in_the_project, unmarked};

const PAGE: &str = "routes/cart/page.lr";
const LAYOUT: &str = "routes/layout.lr";
const COMPONENT: &str = "ui/badge.component.lr";
const SERVER: &str = "routes/orders.server.lr";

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
fn assert_errors_beside(beside: &[(&str, &str)], head: impl Fn(&str) -> String, rows: Vec<Row>) {
    let mut wrong = Vec::new();
    let count = rows.len();
    for (path, program, says) in rows {
        let marked = format!("{}{program}\n", head(program));
        let (text, expected) = unmarked(path, &marked, &says);
        let mut files = vec![(path, text.as_str())];
        files.extend(beside);
        let found = errors_in_the_project(&files);
        if found != expected {
            wrong.push(format!(
                "{program}\n  expected:{}\n  found:{}",
                listed(&expected),
                listed(&found)
            ));
        }
    }
    crate::programs::assert_no_row_is_wrong(count, &wrong);
}

fn listed(errors: &[RenderedDiag]) -> String {
    let line = |e: &RenderedDiag| {
        let place = e.text.as_deref().unwrap_or("no place");
        let help = e.fix.replace('\n', " / ");
        format!(
            "\n    {} in {} at `{place}`: {}\n      {help}",
            e.code, e.file, e.message
        )
    };
    if errors.is_empty() {
        return " none".to_owned();
    }
    errors.iter().map(line).collect()
}
