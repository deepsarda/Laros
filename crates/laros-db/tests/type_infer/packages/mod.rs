//! Calls into packages whose types are saved in `.laros/npm/`, and the values that they give (API reference → 7.3 npm
//! packages and JavaScript). A package that nobody has saved is in `values_of_a_package`.
//!
//! Four packages are made up, so that each one shows exactly what the rows need. Their saved files are
//! `chart-kit.json`, which draws charts, `row-store.json`, a database, `paint-kit.json`, with a union of texts under
//! several names, and `pay-kit.json`, with classes of errors. The others are parts of real ones, with the types that
//! those declare as far as the rows need them: `stripe.json`, `resend.json`, `leaflet.json` and `fuse.js.json`.

mod a_case_without_its_unions_name;
mod a_field_that_can_only_be_one_text;
mod a_generic_type_in_front_of_braces;
mod a_package_imported_whole;
mod answers_with_data_and_error;
mod braces_behind_the_name_of_their_type;
mod braces_for_one_of_several_objects;
mod calls_in_a_database_file;
pub(crate) mod cases_behind_their_unions_name;
mod classes_in_a_match;
mod classes_of_a_package;
mod comparing_two_objects;
mod components_of_a_package;
mod dom;
mod fields_typed_as_this;
mod into_a_package_and_back;
mod lambdas_given_to_a_package;
mod lists_and_maps_where_a_package_takes_anything;
mod names_inside_a_packages_type;
mod names_that_are_only_a_type;
mod objects_built_with_braces;
mod objects_named_by_their_tag;
mod one_result_for_a_chain;
mod overloads_and_options;
mod personal_data;
mod records_from_a_package;
mod records_given_to_a_package;
mod rows_of_a_database;
mod saved_files;
mod values_of_an_open_type;
mod values_of_no_known_shape;
mod what_a_function_gives_back_to_a_package;
mod where_nobody_decides;

use laros_diagnostics::messages::{T017, T018, T019};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

pub(crate) const CHART_KIT: (&str, &str) =
    (".laros/npm/chart-kit.json", include_str!("chart-kit.json"));
const ROW_STORE: (&str, &str) = (".laros/npm/row-store.json", include_str!("row-store.json"));
const STRIPE: (&str, &str) = (".laros/npm/stripe.json", include_str!("stripe.json"));
const LEAFLET: (&str, &str) = (".laros/npm/leaflet.json", include_str!("leaflet.json"));

/// A row is a whole function `draw` of an ordinary file, which decides about each throw.
const DRAW: InProject<'static> = InProject {
    path: "lib/draw.lr",
    item: "draw",
    before: "\
import Chart from \"chart-kit\"
import { measure, parse, plain, anything, Series } from \"chart-kit\"
import { darker } from \"chart-kit/colors\"
union DrawError = NoBar
function number twice(number n) { return n * 2 }",
    after: "",
    beside: &[CHART_KIT],
    without_a_type: &[],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn still_in_result(value: &'static str) -> Says {
    T019::StillInResult { value }.into()
}

fn dropped() -> Says {
    T017::DroppedResult {}.into()
}

/// What's said of a function that gives a promise where nothing waits. It shows an `action` around the lambda `run`.
pub(crate) fn needs_an_action(call: &str, action: &str, run: &str) -> Says {
    let (params, code) = run.split_once(" => ").expect("a lambda");
    T018::PromiseInHandler {
        call,
        action,
        params,
        code,
    }
    .into()
}

/// Checks that it's said in each row, of the `call`, and that the action has no error as it's shown.
pub(crate) fn assert_actions_shown(project: &InProject, rows: &[(&str, &str, &str, &str)]) {
    let shown = rows.iter();
    let shown = shown.map(|(_, _, action, run)| format!("{action} start = action({run})"));
    let shown: Vec<_> = shown.collect();
    let rows = rows.iter().zip(&shown);
    let rows = rows.map(|((mistake, call, action, run), shown)| {
        (*mistake, needs_an_action(call, action, run), shown.as_str())
    });
    project.assert_mistakes(rows.collect());
}
