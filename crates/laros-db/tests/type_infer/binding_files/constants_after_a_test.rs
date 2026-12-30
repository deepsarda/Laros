//! What a test says of a value that a binding file or a package exports: "A binding file's `export const` is a constant
//! too, but its `export let` never narrows, since the file can assign it at any time: copy it into a constant and test
//! the constant" (Language specification → Expressions → How long a narrowing lasts, rule 1).

use laros_diagnostics::messages::{T010, T016};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const SETTINGS: (&str, &str) = (
    "bindings/settings.ts",
    "\
export interface Settings { mode: string | null; size: number }
export const limit: string | null = null;
export const other: string | null = null;
export const hook: ((n: number) => void) | null = null;
export const settings: Settings = { mode: null, size: 1 };
export let live: string | null = null;
export let liveSettings: Settings = { mode: null, size: 1 };
const title: string | null = null;
export default title;
",
);

/// The saved file of a package. `title` says nothing about whether it can change.
const SITE_KIT: (&str, &str) = (
    ".laros/npm/site-kit.json",
    r#"{
  "exports": {
    ".": {
      "title": { "value": { "union": ["string", "null"] } },
      "fixed": { "value": { "union": ["string", "null"] }, "canChange": false },
      "current": { "value": { "union": ["string", "null"] }, "canChange": true }
    }
  },
  "types": {}
}"#,
);

/// A row is a whole function `go`.
const FILE: InProject<'static> = InProject {
    path: "lib/use.lr",
    item: "go",
    before: "\
import title from \"~/bindings/settings.ts\"
import { limit, other, hook, settings, live, Settings } from \"~/bindings/settings.ts\"
import { limit as most, live as now } from \"~/bindings/settings.ts\"
import * as b from \"~/bindings/settings.ts\"
import { title as siteTitle, fixed, current } from \"site-kit\"
Settings kept = settings
function string greet(string name) { return name }
function string later(() => string what) { return what() }",
    after: "",
    beside: &[SETTINGS, SITE_KIT],
    // The file, in front of the dot.
    without_a_type: &["b"],
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "components/card.component.lr",
    item: "Card",
    before: "\
import { limit, live } from \"~/bindings/settings.ts\"
import * as b from \"~/bindings/settings.ts\"
function string greet(string name) { return name }
component Card() {",
    after: "}\n",
    ..FILE
};

fn may_be_null() -> Says {
    T010::MaybeNull { found: "string?" }.into()
}

/// The file that exports it may assign it before the next line runs.
fn may_have_changed(name: &'static str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

#[test]
fn a_test_of_a_binding_files_constant_counts_behind_it() {
    FILE.assert_types(&[
        (
            "function string go() { return if (limit != null) greet(limit) else \"\" }",
            &[
                "limit: string?",
                "null: string?",
                "limit != null: boolean",
                "limit: string",
                "greet(limit): string",
                "\"\": string",
                "if (limit != null) greet(limit) else \"\": string",
            ],
        ),
        (
            "function string go() { return if (b.limit != null) greet(b.limit) else \"\" }",
            &[
                "b.limit: string?",
                "null: string?",
                "b.limit != null: boolean",
                "b.limit: string",
                "greet(b.limit): string",
                "\"\": string",
                "if (b.limit != null) greet(b.limit) else \"\": string",
            ],
        ),
    ]);
    FILE.assert_right(&[
        "function string go() {\n  if (limit == null) { return \"\" }\n  return greet(limit)\n}",
        "function string go() { return if (title != null) greet(title) else \"\" }",
        "function string go() { return if (settings.mode != null) greet(settings.mode) else \"\" }",
        "function string go() { return if (b.settings.mode != null) greet(b.settings.mode) else \"\" }",
        "function Result<void, JsError> go() {\n  if (hook != null) { hook(3)? }\n  return Ok()\n}",
        "function Result<void, JsError> go() {\n  if (b.hook != null) { b.hook(3)? }\n  return Ok()\n}",
        // It never changes, so the test counts in what runs later too.
        "function string go() { return if (limit != null) later(() => greet(limit)) else \"\" }",
        "function string go() { return if (b.limit != null) later(() => greet(b.limit)) else \"\" }",
    ]);
    CARD.assert_right(&[
        "if (limit != null) { <b>@{greet(limit)}</b> }",
        "if (limit != null) { <button on:click=@{() => log.info(\"a\", limit: greet(limit))}>a</button> }",
        "if (b.limit != null) { <button on:click=@{() => log.info(\"a\", limit: greet(b.limit))}>a</button> }",
    ]);
}

/// One constant, whatever a file calls it.
#[test]
fn a_test_counts_for_the_same_constant_under_each_of_its_names() {
    FILE.assert_right(&[
        "function string go() { return if (limit != null) greet(b.limit) else \"\" }",
        "function string go() { return if (b.limit != null) greet(limit) else \"\" }",
        "function string go() { return if (most != null) greet(b.limit) else \"\" }",
        "function string go() { return if (limit != null) greet(most) else \"\" }",
        "function string go() { return if (settings.mode != null) greet(b.settings.mode) else \"\" }",
    ]);
}

#[test]
fn a_binding_files_constant_that_was_not_tested_may_be_null() {
    FILE.assert_mistakes(vec![
        (
            "function string go() { return greet(«limit») }",
            may_be_null(),
            "function string go() { return greet(limit ?? \"\") }",
        ),
        (
            "function string go() { return greet(«b.limit») }",
            may_be_null(),
            "function string go() { return greet(b.limit ?? \"\") }",
        ),
        (
            "function string go() { return if (other != null) greet(«limit») else \"\" }",
            may_be_null(),
            "function string go() { return if (other != null) greet(other) else \"\" }",
        ),
        (
            "function string go() { return if (b.other != null) greet(«b.limit») else \"\" }",
            may_be_null(),
            "function string go() { return if (b.other != null) greet(b.other) else \"\" }",
        ),
        // The package's `title` was tested, and not the file's.
        (
            "function string go() { return if (siteTitle != null) greet(«title») else \"\" }",
            may_be_null(),
            "function string go() { return if (siteTitle != null) greet(siteTitle) else \"\" }",
        ),
    ]);
}

#[test]
fn a_test_of_an_export_let_says_nothing_about_the_next_read() {
    FILE.assert_mistakes(vec![
        (
            "function string go() { return if (live != null) greet(«live») else \"\" }",
            may_have_changed("live"),
            "function string go() {\n  string? copy = live\n  return if (copy != null) greet(copy) else \"\"\n}",
        ),
        (
            "function string go() {\n  if (live == null) { return \"\" }\n  return greet(«live»)\n}",
            may_have_changed("live"),
            "function string go() {\n  string? copy = live\n  if (copy == null) { return \"\" }\n  return greet(copy)\n}",
        ),
        // The error names it as the line does.
        (
            "function string go() { return if (b.live != null) greet(«b.live») else \"\" }",
            may_have_changed("b.live"),
            "function string go() { return if (b.limit != null) greet(b.limit) else \"\" }",
        ),
        (
            "function string go() { return if (now != null) greet(«now») else \"\" }",
            may_have_changed("now"),
            "function string go() { return if (most != null) greet(most) else \"\" }",
        ),
        (
            "function string go() { return if (b.liveSettings.mode != null) greet(«b.liveSettings.mode») else \"\" }",
            may_have_changed("b.liveSettings.mode"),
            "function string go() { return if (b.settings.mode != null) greet(b.settings.mode) else \"\" }",
        ),
        // Without a test there's nothing that could have ended.
        (
            "function string go() { return greet(«live») }",
            may_be_null(),
            "function string go() { return greet(live ?? \"a\") }",
        ),
    ]);
    // State narrows here, since its markup runs again when it changes. Nothing tells the page that `live` did.
    CARD.assert_mistakes(vec![(
        "if (live != null) { <b>@{greet(«live»)}</b> }",
        may_have_changed("live"),
        "if (limit != null) { <b>@{greet(limit)}</b> }",
    )]);
}

/// The other thing that the error's help says.
#[test]
fn a_match_unpacks_an_export_let() {
    FILE.assert_right(&[
        "function string go() {\n  return match (live) {\n    null => \"\"\n    string it => greet(it)\n  }\n}",
        "function string go() {\n  return match (b.live) {\n    null => \"\"\n    string it => greet(it)\n  }\n}",
    ]);
}

#[test]
fn a_package_narrows_unless_its_saved_file_says_that_the_value_can_change() {
    FILE.assert_types(&[(
        "function string go() { return if (siteTitle != null) greet(siteTitle) else \"\" }",
        &[
            "siteTitle: string?",
            "null: string?",
            "siteTitle != null: boolean",
            "siteTitle: string",
            "greet(siteTitle): string",
            "\"\": string",
            "if (siteTitle != null) greet(siteTitle) else \"\": string",
        ],
    )]);
    FILE.assert_mistakes(vec![(
        "function string go() { return if (current != null) greet(«current») else \"\" }",
        may_have_changed("current"),
        "function string go() { return if (fixed != null) greet(fixed) else \"\" }",
    )]);
}

/// "Assigning a part ends only the narrowing of that part, and of what's below it" (rule 2).
#[test]
fn an_assignment_to_a_part_of_a_binding_files_object_ends_what_a_test_said_of_it() {
    let after = |object: &str, assigned: &str, read: &str| {
        format!(
            "function string go() {{\n  if ({object}.mode == null) {{ return \"\" }}\n  {assigned}\n  return greet({read})\n}}"
        )
    };
    let rows = [
        ("settings", "settings"),
        ("b.settings", "b.settings"),
        ("kept", "kept"),
        // The same object under its other name.
        ("settings", "b.settings"),
    ]
    .map(|(tested, assigned)| {
        (
            after(
                tested,
                &format!("{assigned}.mode = null"),
                &format!("«{tested}.mode»"),
            ),
            after(
                tested,
                &format!("{assigned}.size = 3"),
                &format!("{tested}.mode"),
            ),
        )
    });
    let rows = rows
        .iter()
        .map(|(mistake, right)| (mistake.as_str(), may_be_null(), right.as_str()));
    FILE.assert_mistakes(rows.collect());
}

/// A round starts behind the one before it, so the assignment further down counts at its top too.
#[test]
fn an_assignment_in_a_loop_ends_what_a_test_said_where_the_loop_starts() {
    let ended = |name| T016::NarrowingEndedByLoop { name }.into();
    FILE.assert_mistakes(vec![
        (
            "function void go() {\n  if (settings.mode == null) { return }\n  for (number n of [1, 2]) {\n    log.info(\"a\", mode: greet(«settings.mode»))\n    settings.mode = null\n  }\n}",
            ended("settings.mode"),
            "function void go() {\n  if (settings.mode == null) { return }\n  for (number n of [1, 2]) {\n    log.info(\"a\", mode: greet(settings.mode))\n    settings.size = n\n  }\n}",
        ),
        (
            "function void go() {\n  if (b.settings.mode == null) { return }\n  for (number n of [1, 2]) {\n    log.info(\"a\", mode: greet(«b.settings.mode»))\n    b.settings.mode = null\n  }\n}",
            ended("b.settings.mode"),
            "function void go() {\n  if (b.settings.mode == null) { return }\n  for (number n of [1, 2]) {\n    log.info(\"a\", mode: greet(b.settings.mode))\n    b.settings.size = n\n  }\n}",
        ),
    ]);
}
