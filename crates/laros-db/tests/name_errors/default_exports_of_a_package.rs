//! A name in braces that a package doesn't have, where it has a default export: `import { Stripe } from "stripe"` for
//! `import Stripe from "stripe"` (Language specification → Modules → npm packages). A default export has no name, so any
//! name may be the one that's meant. One that's near an export with a name is a slip in that name.

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::F028;

use crate::common_errors::{near_in_file, not_in_file};
use crate::{Expected, assert_errors, assert_no_errors, error};

/// The saved packages: `stripe` has only a default export, `chart-kit` has one and names too, and `leaflet` only names.
const PACKAGES: [(&str, &str); 3] = [
    (
        ".laros/npm/stripe.json",
        include_str!("../type_infer/packages/stripe.json"),
    ),
    (
        ".laros/npm/chart-kit.json",
        include_str!("../type_infer/packages/chart-kit.json"),
    ),
    (
        ".laros/npm/leaflet.json",
        include_str!("../type_infer/packages/leaflet.json"),
    ),
];

/// Checks a file with these lines beside the saved packages.
#[track_caller]
fn assert_file(lines: &str, expected: &[Expected]) {
    println!("{lines}");
    let text = format!("{lines}\n");
    let mut files = vec![("lib/a.server.lr", text.as_str())];
    files.extend(PACKAGES);
    if expected.is_empty() {
        assert_no_errors(&files);
    } else {
        assert_errors(&files, expected);
    }
}

/// The names of `chart-kit` that braces can bring in.
const NAMES_OF_CHART_KIT: [&str; 7] = [
    "ChartError",
    "Series",
    "anything",
    "measure",
    "parse",
    "plain",
    "sortBy",
];

/// "Write it without braces: `import Stripe from "stripe"`." What uses the name has no error of its own.
#[test]
fn a_name_in_braces_of_a_package_with_only_a_default_export() {
    let only_default = |name, local| {
        error(F028::OnlyDefault {
            path: "stripe",
            name,
            local,
        })
    };
    assert_file(
        "import { «Stripe» } from \"stripe\"\nfunction void keep(Stripe client) {}",
        &[only_default("Stripe", "Stripe")],
    );
    assert_file(
        "import Stripe from \"stripe\"\nfunction void keep(Stripe client) {}",
        &[],
    );
    // The import that it says to write has the name that the file uses.
    assert_file(
        "import { «Stripe as Payments» } from \"stripe\"\nfunction void keep(Payments client) {}",
        &[only_default("Stripe", "Payments")],
    );
    assert_file(
        "import Payments from \"stripe\"\nfunction void keep(Payments client) {}",
        &[],
    );
}

/// The name may be meant for the default export or for one of the others, so the error shows both.
#[test]
fn a_name_in_braces_of_a_package_with_a_default_export_and_names() {
    let using = "function Result<number, JsError> draw(Chart chart) { return measure(\"tea\") }";
    assert_file(
        &format!("import {{ «Chart», measure }} from \"chart-kit\"\n{using}"),
        &[error(F028::DefaultAndOthers {
            path: "chart-kit",
            name: "Chart",
            local: "Chart",
            names: NoteId::Names.with(NAMES_OF_CHART_KIT),
        })],
    );
    assert_file(
        &format!(
            "import Chart from \"chart-kit\"\nimport {{ measure }} from \"chart-kit\"\n{using}"
        ),
        &[],
    );
}

/// Behind `import * as kit` there are no braces to take off.
#[test]
fn a_name_behind_a_package_imported_whole_is_not_meant_for_the_default_export() {
    let kit = "import * as kit from \"chart-kit\"";
    assert_file(
        &format!("{kit}\nfunction void draw(kit.«Chart» chart) {{}}"),
        &[not_in_file("chart-kit", "Chart", &NAMES_OF_CHART_KIT)],
    );
    assert_file(
        &format!("{kit}\nfunction void show(kit.ChartError error) {{}}"),
        &[],
    );
}

#[test]
fn a_name_that_is_near_another_is_a_slip_and_not_the_default_export() {
    assert_file(
        "import { «mesure» } from \"chart-kit\"",
        &[near_in_file("chart-kit", "mesure", "measure")],
    );
    assert_file("import { measure } from \"chart-kit\"", &[]);
}

#[test]
fn a_package_without_a_default_export_has_only_its_names() {
    let names = [
        "LatLng",
        "LatLngLiteral",
        "Layer",
        "Map",
        "Marker",
        "TileLayer",
        "marker",
    ];
    assert_file(
        "import { «Popup» } from \"leaflet\"",
        &[not_in_file("leaflet", "Popup", &names)],
    );
    assert_file("import { Marker } from \"leaflet\"", &[]);
}
