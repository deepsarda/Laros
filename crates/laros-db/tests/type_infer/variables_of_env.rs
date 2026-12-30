//! `env.name` has "the variable's value, of its declared type" (API reference → 17.2 Environment variables).

use laros_diagnostics::messages::{T010, T014};

use crate::programs::{Says, number_for_duration};
use crate::rows_in_a_project::InProject;

const CONFIG: &str = "\
import { Level, ShopId } from \"~/lib/shop\"
config {
  env {
    string siteName
    public string shownName = \"Tea\"
    @masked string teaKey
    number maxItems = 20
    boolean isTrial = false
    Level level = Warn
    ShopId shop
    Url docs
    Link home
    Currency currency
    Duration timeout = 10s
    Size limit = 4MB
    Percent sampling = 10pct
  }
}
";

const SHOP: &str = "union Level = Info | Warn\nnewtype ShopId(string)\n";

/// A server function, which can read every variable.
const SERVER: InProject<'static> = InProject {
    path: "lib/a.server.lr",
    item: "read",
    before: "import { Level, ShopId } from \"~/lib/shop\"\nfunction void read() {",
    after: "}",
    beside: &[("app.config.lr", CONFIG), ("lib/shop.lr", SHOP)],
    without_a_type: &["env"],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    T010::Mismatch { found, expected }.into()
}

#[test]
fn a_variable_has_the_type_that_the_config_declares() {
    let variables = [
        ("siteName", "string"),
        ("shownName", "string"),
        ("teaKey", "string"),
        ("maxItems", "number"),
        ("isTrial", "boolean"),
        ("level", "Level"),
        ("shop", "ShopId"),
        ("docs", "Url"),
        ("home", "Link"),
        ("currency", "Currency"),
        ("timeout", "Duration"),
        ("limit", "Size"),
        ("sampling", "Percent"),
    ];
    let entries = CONFIG.lines().filter(|line| line.starts_with("    "));
    assert_eq!(entries.count(), variables.len(), "a row for each entry");
    for (name, ty) in variables {
        SERVER.assert_types(&[(
            &format!("  {ty} it = env.{name}"),
            &[&format!("env.{name}: {ty}")],
        )]);
    }
}

#[test]
fn a_variable_goes_only_where_its_type_goes() {
    SERVER.assert_mistakes(vec![
        (
            "  string shown = «env.maxItems»",
            T010::NumberForText {}.into(),
            "  number shown = env.maxItems",
        ),
        (
            "  number most = «env.siteName»",
            T010::TextForNumber {}.into(),
            "  number most = env.maxItems",
        ),
        (
            "  Level level = «env.siteName»",
            mismatch("string", "Level"),
            "  Level level = env.level",
        ),
        // A number has no letters to count.
        (
            "  number letters = «env.maxItems.length»",
            T014::NoSuchMember {
                ty: "number",
                name: "length",
            }
            .into(),
            "  number letters = env.siteName.length",
        ),
        (
            "  boolean isTrial = «env.siteName»",
            mismatch("string", "boolean"),
            "  boolean isTrial = env.isTrial",
        ),
    ]);
}

/// A default stands in the config file, in front of nothing but its variable's type.
#[test]
fn a_default_has_the_type_of_its_variable() {
    let entry = InProject {
        path: "app.config.lr",
        item: "",
        before: "import { Level, ShopId } from \"~/lib/shop\"\nconfig {\n  env {",
        after: "  }\n}",
        beside: &[("lib/shop.lr", SHOP)],
        without_a_type: &[],
    };
    entry.assert_mistakes(vec![
        (
            "    number maxItems = «\"20\"»",
            T010::TextForNumber {}.into(),
            "    number maxItems = 20",
        ),
        (
            "    string siteName = «20»",
            T010::NumberForText {}.into(),
            "    string siteName = \"20\"",
        ),
        (
            "    boolean isTrial = «\"false\"»",
            mismatch("string", "boolean"),
            "    boolean isTrial = false",
        ),
        (
            "    Duration timeout = «10»",
            number_for_duration("10").into(),
            "    Duration timeout = 10s",
        ),
        (
            "    Size limit = «10s»",
            mismatch("Duration", "Size"),
            "    Size limit = 10MB",
        ),
        (
            "    Level level = «\"Warn\"»",
            T010::CaseAsText {
                case: "Warn",
                r#union: "Level",
            }
            .into(),
            "    Level level = Warn",
        ),
        (
            "    ShopId shop = «\"main\"»",
            mismatch("string", "ShopId"),
            "    ShopId shop = ShopId(\"main\")",
        ),
    ]);
}
