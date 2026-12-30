//! A plain value in a component's body can't read what changes later (Language specification → Declarations →
//! Constants, rule 2). `filter` calls its lambda at once, so what that reads is a part of the value. Nobody knows when
//! a package calls the one that it gets.

use laros_diagnostics::messages::T032;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::CHART_KIT;

const SEARCH: InProject<'static> = InProject {
    path: "ui/search.component.lr",
    item: "Search",
    before: "\
import { sortBy } from \"chart-kit\"
component Search(string first) {
  mut string query = \"\"",
    after: "  <input field=@{query} />\n}",
    beside: &[CHART_KIT],
    without_a_type: &[],
};

fn goes_stale(read: &str) -> Says {
    let line = "List<string> shown";
    T032::GoesStale {
        name: "shown",
        read,
        line,
    }
    .into()
}

#[test]
fn what_a_lambda_reads_that_a_package_gets_makes_no_value_stale() {
    SEARCH.assert_mistakes(vec![
        (
            "  List<string> shown = [\"tea\"].filter((string drink) => drink.includes(«query»))",
            goes_stale("query"),
            "  Result<List<string>, JsError> shown = sortBy([\"tea\"], (string drink) => drink.includes(query))",
        ),
        (
            "  List<string> shown = [\"tea\"].filter((string drink) => drink == «first»)",
            goes_stale("first"),
            "  Result<List<string>, JsError> shown = sortBy([\"tea\"], (string drink) => drink == first)",
        ),
    ]);
}
