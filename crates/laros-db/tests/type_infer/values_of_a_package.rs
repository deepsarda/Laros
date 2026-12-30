//! The values of a package or a binding file whose types nobody has read. What such a value has is unknown, so it's
//! never an error, and a part of it may be set in place (Language specification → Statements → Assignment, rule 7).
//! What's declared in Laros beside it has its types, and its errors, as everywhere.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T011, T014, T015, T016};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A function of the browser, which is given a package's value and others.
const DRAW: InProject<'static> = InProject {
    path: "lib/draw.client.lr",
    item: "draw",
    before: "\
import { Chart } from \"chart.js\"
record Profile { string name; number age; List<string> tags }
record Panel { string title; Chart chart }
function string line(string name, number age) { return \"@{name}: @{age}\" }
function void draw(Chart chart, List<Chart> charts, Panel panel, Profile who, List<string> days) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// A component that makes a package's value.
const SALES: InProject<'static> = InProject {
    path: "components/sales.component.lr",
    item: "Sales",
    before: "\
import { Chart } from \"chart.js\"
record Profile { string name; number age; List<string> tags }
component Sales(Profile who, List<string> days) {
  ref dom.HTMLCanvasElement canvas
  mount Chart chart = Chart(canvas, { type: Bar, data: { labels: [], datasets: [] } }) cleanup { chart.destroy() }",
    after: "  <canvas ref=@{canvas} aria-label=\"Sales\"></canvas>\n}\n",
    ..DRAW
};

/// A function of a database file, which calls a binding file.
const LOAD: InProject<'static> = InProject {
    path: "db/profiles.lr",
    item: "load",
    before: "\
import { connect, Database, profilesOf } from \"~/bindings/db.ts\"
record Profile { string name; number age; List<string> tags }
tag Profiles
@reads(Profiles) function List<Profile> load(Profile who) {",
    after: "}\n",
    beside: &[("bindings/db.ts", "export * from \"./rest\"\n")],
    without_a_type: &[],
};

fn not_mutable(name: &'static str) -> Says {
    T016::NotMutable { name }.into()
}

fn needs_mut(name: &'static str, twin: &'static str) -> Says {
    T015::NeedsMutReceiver { name, twin }.into()
}

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn near_member(ty: &'static str, name: &'static str, near: &'static str) -> Says {
    T014::Near { ty, name, near }.into()
}

#[test]
fn a_part_of_a_packages_value_is_set_in_place() {
    DRAW.assert_types(&[
        (
            "chart.data.labels = days",
            &[
                "chart: Unknown",
                "chart.data: Unknown",
                "chart.data.labels: Unknown",
                "days: List<string>",
            ],
        ),
        (
            "chart.data.datasets[0].data = days",
            &[
                "chart: Unknown",
                "chart.data: Unknown",
                "chart.data.datasets: Unknown",
                "0: number",
                "chart.data.datasets[0]: Unknown",
                "chart.data.datasets[0].data: Unknown",
                "days: List<string>",
            ],
        ),
        (
            "chart.options.scale += who.age",
            &[
                "chart: Unknown",
                "chart.options: Unknown",
                "chart.options.scale: Unknown",
                "who: Profile",
                "who.age: number",
            ],
        ),
        (
            "chart.data.labels.append(who.name)",
            &[
                "chart: Unknown",
                "chart.data: Unknown",
                "chart.data.labels: Unknown",
                "who: Profile",
                "who.name: string",
                "chart.data.labels.append(who.name): Unknown",
            ],
        ),
        // It's the package's own object in a lambda too.
        (
            "days.forEach((string day) => chart.title = day)",
            &[
                "days: List<string>",
                "chart: Unknown",
                "chart.title: Unknown",
                "day: string",
                "(string day) => chart.title = day: (string) => void",
                "days.forEach((string day) => chart.title = day): void",
            ],
        ),
        // What belongs to the class itself.
        (
            "Chart.defaults.color = \"red\"",
            &[
                "Chart: Unknown",
                "Chart.defaults: Unknown",
                "Chart.defaults.color: Unknown",
                "\"red\": string",
            ],
        ),
    ]);
}

#[test]
fn the_variable_of_a_packages_value_is_an_ordinary_one() {
    DRAW.assert_mistakes(vec![
        (
            "«chart» = Chart(chart.canvas)",
            not_mutable("chart"),
            "mut Chart own = chart\nown = Chart(chart.canvas)",
        ),
        (
            "Chart other = chart\n«other» = chart",
            not_mutable("other"),
            "mut Chart other = chart\nother = chart",
        ),
        (
            "«charts[0]» = chart",
            not_mutable("charts"),
            "mut List<Chart> own = charts\nown[0] = chart",
        ),
        (
            "«panel.chart» = chart",
            not_mutable("panel"),
            "mut Panel own = panel\nown.chart = chart",
        ),
    ]);
    SALES.assert_mistakes(vec![(
        "<button on:click=@{() => «chart» = Chart(canvas)}>New</button>",
        not_mutable("chart"),
        "<button on:click=@{() => chart.data.labels = []}>Clear</button>",
    )]);
}

#[test]
fn a_record_beside_a_packages_value_still_has_to_be_mut() {
    DRAW.assert_mistakes(vec![
        (
            "chart.data.labels = days\n«who.name» = \"Asha\"",
            not_mutable("who"),
            "chart.data.labels = days\nmut Profile own = who\nown.name = \"Asha\"",
        ),
        (
            "«who.name» = chart.title",
            not_mutable("who"),
            "chart.title = who.name",
        ),
        (
            "«panel.title» = chart.title",
            not_mutable("panel"),
            "mut Panel own = panel\nown.title = chart.title",
        ),
        (
            "«who.tags.append(chart.title)»",
            needs_mut("append", "appended"),
            "mut List<string> tags = who.tags\ntags.append(chart.title)",
        ),
        (
            "chart.onClick(() => «who.name» = \"Asha\")",
            not_mutable("who"),
            "chart.onClick(() => chart.title = \"Asha\")",
        ),
    ]);
    SALES.assert_mistakes(vec![(
        "effect {\n  chart.data.labels = days\n  «who.name» = chart.title\n}",
        T016::Prop {
            name: "who",
            component: "Sales",
        }
        .into(),
        "effect {\n  chart.data.labels = days\n  chart.title = who.name\n}",
    )]);
}

#[test]
fn a_type_written_in_laros_keeps_its_errors_beside_a_packages_value() {
    DRAW.assert_mistakes(vec![
        // Handed to the package.
        (
            "chart.update(«who.nmae»)",
            near_member("Profile", "nmae", "name"),
            "chart.update(who.name)",
        ),
        (
            "chart.data.title = «who.nmae»",
            near_member("Profile", "nmae", "name"),
            "chart.data.title = who.name",
        ),
        (
            "chart.data.title = line(who.name, «who.name»)",
            mismatch("string", "number"),
            "chart.data.title = line(who.name, who.age)",
        ),
        (
            "chart.onHover((Profile near) => «near.nmae»)",
            near_member("Profile", "nmae", "name"),
            "chart.onHover((Profile near) => near.name)",
        ),
        // Beside a package's value in a call, a list, a record or a condition.
        (
            "string text = line(chart.title, «who.name»)",
            mismatch("string", "number"),
            "string text = line(chart.title, who.age)",
        ),
        (
            "string text = «line(chart.title)»",
            T015::MissingArg {
                callee: "line",
                name: "age",
            }
            .into(),
            "string text = line(chart.title, chart.count)",
        ),
        (
            "List<string> names = [chart.title, «who.age»]",
            mismatch("number", "string"),
            "List<string> names = [chart.title, who.name]",
        ),
        (
            "Profile own = Profile { name: chart.title, age: «who.name», tags: chart.tags }",
            mismatch("string", "number"),
            "Profile own = Profile { name: chart.title, age: who.age, tags: chart.tags }",
        ),
        (
            "Profile own = «Profile { name: chart.title, age: chart.count }»",
            T015::MissingField {
                record: "Profile",
                field: "tags",
            }
            .into(),
            "Profile own = Profile { name: chart.title, age: chart.count, tags: [] }",
        ),
        (
            "if (chart.visible && «who.name») { chart.update() }",
            T011::LogicNotBool {
                op: "&&",
                found: Arg::Ty("string".into()),
            }
            .into(),
            "if (chart.visible && who.name == \"Asha\") { chart.update() }",
        ),
        // Held as a type of Laros, it's a value of that type.
        (
            "string title = chart.title\nnumber size = «title»",
            mismatch("string", "number"),
            "string title = chart.title\nnumber size = title.length",
        ),
        (
            "for (string label of chart.data.labels) { chart.width = «label.widht» }",
            T014::NoSuchMember {
                ty: "string",
                name: "widht",
            }
            .into(),
            "for (string label of chart.data.labels) { chart.width = label.length }",
        ),
    ]);
}

#[test]
fn a_binding_files_value_is_unknown_and_what_it_is_held_as_is_not() {
    LOAD.assert_types(&[(
        "Database database = connect()?\nreturn profilesOf(database, who.name)?",
        &[
            "connect(): Unknown",
            "connect()?: Unknown",
            "database: Unknown",
            "who: Profile",
            "who.name: string",
            "profilesOf(database, who.name): Unknown",
            "profilesOf(database, who.name)?: Unknown",
        ],
    )]);
    LOAD.assert_mistakes(vec![
        (
            "return profilesOf(connect()?, «who.nmae»)?",
            near_member("Profile", "nmae", "name"),
            "return profilesOf(connect()?, who.name)?",
        ),
        (
            "List<Profile> found = profilesOf(connect()?, who.name)?\nreturn «found.first»",
            mismatch("Profile?", "List<Profile>"),
            "List<Profile> found = profilesOf(connect()?, who.name)?\nreturn found.take(1)",
        ),
        (
            "List<Profile> found = profilesOf(connect()?, who.name)?\n«found[0]» = who\nreturn found",
            not_mutable("found"),
            "mut List<Profile> found = profilesOf(connect()?, who.name)?\nfound[0] = who\nreturn found",
        ),
    ]);
}
