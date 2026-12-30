//! "The saved file names every export of each entry point, so a name that isn't in it is a compile error at its import"
//! (API reference → 7.3 npm packages and JavaScript → `laros add`'s translation, binding files and checks). After
//! `import * as kit`, it's an error at the name behind the dot, as with a binding file, which
//! `members_of_a_binding_file.rs` goes through. What the checker says of a type inside of an exported one, like
//! `Chart.Siz`, is in `type_infer/packages`.

use laros_diagnostics::messages::F028;

use crate::common_errors::{near_in_file, not_in_file};
use crate::{Expected, assert_errors, assert_no_errors, error};

/// It exports `measure`, `Series`, `ChartError` and a few others, `Chart` as its default, and `darker` from its entry
/// point `./colors`.
const CHART_KIT: (&str, &str) = (
    ".laros/npm/chart-kit.json",
    include_str!("../type_infer/packages/chart-kit.json"),
);

/// It has no default export. An error lists its names, since none is near.
const TOOL_KIT: (&str, &str) = (
    ".laros/npm/tool-kit.json",
    r#"{
  "exports": {
    ".": {
      "Tool": { "type": { "named": { "name": "Tool" } } },
      "cut": { "value": { "named": { "name": "cut" } } },
      "glue": { "value": { "named": { "name": "cut" } } }
    }
  },
  "types": {
    "Tool": { "fields": [{ "name": "title", "type": "string" }] },
    "cut": { "calls": [{ "params": [], "returns": "number" }] }
  }
}"#,
);

fn none_of_the_tools(name: &str) -> Expected {
    not_in_file("tool-kit", name, &["Tool", "cut", "glue"])
}

#[track_caller]
fn assert_file(marked: &str, expected: &[Expected]) {
    println!("{marked}");
    assert_errors(&[("lib/a.lr", marked), CHART_KIT, TOOL_KIT], expected);
}

#[track_caller]
fn assert_right(files: &[&str]) {
    for text in files {
        println!("{text}");
        assert_no_errors(&[("lib/a.lr", text), CHART_KIT, TOOL_KIT]);
    }
}

/// The quick fix of a slip writes the name that's meant.
#[test]
fn a_name_in_braces_that_the_package_does_not_export() {
    for (names, says) in [
        ("«mesure»", near_in_file("chart-kit", "mesure", "measure")),
        (
            "measure, «Seris», parse",
            near_in_file("chart-kit", "Seris", "Series"),
        ),
    ] {
        assert_file(
            &format!("import {{ {names} }} from \"chart-kit\"\n"),
            &[says],
        );
    }
    for names in ["«Nope»", "cut, «Nope as Wrong»"] {
        let import = format!("import {{ {names} }} from \"tool-kit\"\n");
        assert_file(&import, &[none_of_the_tools("Nope")]);
    }
    assert_file(
        "import { «darkr» } from \"chart-kit/colors\"\n",
        &[near_in_file("chart-kit/colors", "darkr", "darker")],
    );
    // One entry point doesn't have the names of another.
    assert_file(
        "import { «measure» } from \"chart-kit/colors\"\n",
        &[not_in_file("chart-kit/colors", "measure", &["darker"])],
    );
    assert_right(&[
        "import { measure, Series, parse } from \"chart-kit\"\n",
        "import { ChartError as Wrong } from \"chart-kit\"\n",
        "import { cut, glue as stick } from \"tool-kit\"\n",
        "import { darker } from \"chart-kit/colors\"\n",
    ]);
}

#[test]
fn a_name_behind_the_dot_has_the_error_that_it_has_in_braces() {
    let whole = |rest: &str| {
        format!(
            "import * as kit from \"chart-kit\"\nimport * as colors from \"chart-kit/colors\"\nimport * as tools from \"tool-kit\"\n{rest}\n"
        )
    };
    for (marked, says) in [
        (
            "function void f() { log.info(\"a\", value: kit.«mesure»(\"tea\")) }",
            near_in_file("chart-kit", "mesure", "measure"),
        ),
        (
            "function void f() { log.info(\"a\", value: tools.«nope») }",
            none_of_the_tools("nope"),
        ),
        (
            "function void f() { log.info(\"a\", value: colors.«darkr»(\"red\")) }",
            near_in_file("chart-kit/colors", "darkr", "darker"),
        ),
        (
            "function void f(tools.«Nope» it) { }",
            none_of_the_tools("Nope"),
        ),
        (
            "record Page { List<kit.«Seris»<number>> all }",
            near_in_file("chart-kit", "Seris", "Series"),
        ),
        (
            "function boolean f(JsError e) { return e.thrown is kit.«ChartEror» }",
            near_in_file("chart-kit", "ChartEror", "ChartError"),
        ),
    ] {
        assert_file(&whole(marked), &[says]);
    }
    for right in [
        "function void f() { log.info(\"a\", value: kit.measure(\"tea\")) }",
        "function void f() { log.info(\"a\", value: colors.darker(\"red\")) }",
        "function void f(kit.default.Bar it, tools.Tool tool) { }",
        "record Page { List<kit.Series<number>> all }",
        "function boolean f(JsError e) { return e.thrown is kit.ChartError }",
    ] {
        assert_right(&[&whole(right)]);
    }
}

#[test]
fn a_package_without_a_default_export_says_what_to_write_in_braces() {
    let (path, name) = ("chart-kit/colors", "darker");
    assert_file(
        "import «colors» from \"chart-kit/colors\"\n",
        &[error(F028::NoDefaultInPackage { path, name })],
    );
    // As the help writes it, and a package that has one.
    assert_right(&[
        "import { darker } from \"chart-kit/colors\"\n",
        "import Chart from \"chart-kit\"\n",
    ]);
}

/// "An import that fails still declares its name, of type `Unknown`" (Compiler → 10. The front end → Name resolution →
/// Imports, item 1).
#[test]
fn what_uses_a_name_that_is_not_there_has_no_error_of_its_own() {
    assert_file(
        "\
import { «Nope» } from \"tool-kit\"
import { «mesure» } from \"chart-kit\"
record Page { Nope first; List<Nope> all }
function void f(Nope t) { log.info(\"a\", size: mesure(t.name), whole: t.whatever) }
",
        &[
            none_of_the_tools("Nope"),
            near_in_file("chart-kit", "mesure", "measure"),
        ],
    );
}

/// Nobody has saved the types of `not-saved`, and the saved file of `chart-kit` knows no entry point `./not-there`.
#[test]
fn nothing_is_said_of_a_package_or_an_entry_point_that_no_saved_file_has() {
    for path in ["not-saved", "not-saved/part", "chart-kit/not-there"] {
        assert_right(&[&format!(
            "\
import {{ Tone, mix }} from \"{path}\"
import other from \"{path}\"
import * as all from \"{path}\"
function void f(Tone tone, all.Any any) {{ log.info(\"a\", a: mix(tone), b: other.x, c: all.any(any)) }}
"
        )]);
    }
}
