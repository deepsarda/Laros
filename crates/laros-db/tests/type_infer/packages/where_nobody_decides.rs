//! Where nothing could be done about a throw of a package, a call gives its value directly, with no `Result` (API
//! reference → 7.3 → A package call returns a `Result`, rule 3). Nothing there can wait for a promise either.

use laros_diagnostics::messages::{T010, T018, T019};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{CHART_KIT, mismatch, needs_an_action, still_in_result};

/// A row is a part of a component.
const SALES: InProject<'static> = InProject {
    path: "ui/sales.component.lr",
    item: "Sales",
    before: "\
import Chart from \"chart-kit\"
component Sales(Chart chart, string color) {",
    after: "  <p>Sales</p>\n}\n",
    beside: &[CHART_KIT],
    without_a_type: &[],
};

/// A row is the constant `chart`, with or without a line above it.
const CONSTANT: InProject<'static> = InProject {
    path: "lib/charts.client.lr",
    item: "chart",
    before: "import Chart from \"chart-kit\"",
    after: "",
    ..SALES
};

fn promise_where_nothing_waits() -> Says {
    T018::PromiseWhereNothingWaits {}.into()
}

#[test]
fn a_call_in_code_that_only_does_something_gives_its_value() {
    SALES.assert_types(&[
        (
            "effect { chart.resize(5).update() }",
            &[
                "chart: Chart",
                "5: number",
                "chart.resize(5): Chart",
                "chart.resize(5).update(): void",
            ],
        ),
        (
            "effect { chart.update() } cleanup { chart.destroy() }",
            &[
                "chart: Chart",
                "chart.update(): void",
                "chart: Chart",
                "chart.destroy(): void",
            ],
        ),
        (
            "mount Chart other = Chart(\"here\", { kind: color }) cleanup { other.destroy() }",
            &[
                "\"here\": string",
                "color: string",
                "{ kind: color }: Chart.Options",
                "Chart(\"here\", { kind: color }): Chart",
                "other: Chart",
                "other.destroy(): void",
            ],
        ),
        (
            "<button on:click=@{() => chart.update()}>Draw</button>",
            &[
                "chart: Chart",
                "chart.update(): void",
                "() => chart.update(): () => void",
            ],
        ),
        // What such code reads is a plain value too.
        (
            "<button on:click=@{() => {\n  number? size = chart.find(color)?.value\n  chart.resize(size ?? 1)\n}}>Draw</button>",
            &[
                "chart: Chart",
                "color: string",
                "chart.find(color): Chart.Bar?",
                "chart.find(color)?.value: number?",
                "chart: Chart",
                "size: number?",
                "1: number",
                "size ?? 1: number",
                "chart.resize(size ?? 1): Chart",
                "() => { number? size = chart.find(color)?.value chart.resize(size ?? 1) }: () => void",
            ],
        ),
        // Timers and what runs when an action is done are handlers (Effects and contexts → Contexts).
        (
            "every(5s) { chart.update() }",
            &[
                "5s: Duration",
                "chart: Chart",
                "chart.update(): void",
                "every(5s) { chart.update() }: Timer",
            ],
        ),
        // So is a function of the component that does something.
        (
            "function void draw(number width) { chart.resize(width).update() }",
            &[
                "chart: Chart",
                "width: number",
                "chart.resize(width): Chart",
                "chart.resize(width).update(): void",
            ],
        ),
    ]);
}

#[test]
fn a_promise_that_a_mount_holds_is_an_async() {
    SALES.assert_types(&[
        (
            "mount Async<Chart, JsError> other = Chart.load(color)",
            &[
                "Chart: ChartClass",
                "color: string",
                "Chart.load(color): Async<Chart, JsError>",
            ],
        ),
        (
            "mount Async<Bytes, JsError> image = chart.resize(5).png()",
            &[
                "chart: Chart",
                "5: number",
                "chart.resize(5): Chart",
                "chart.resize(5).png(): Async<Bytes, JsError>",
            ],
        ),
    ]);
    SALES.assert_mistakes(vec![
        (
            "mount Chart other = «Chart.load(color)»",
            T018::NotHereYet { value: "Chart" }.into(),
            "mount Async<Chart, JsError> other = Chart.load(color)",
        ),
        // Without a promise there's nothing to wait for, and no `Result` either.
        (
            "mount Async<Chart, JsError> other = «Chart({ kind: color })»",
            mismatch("Chart", "Async<Chart, JsError>"),
            "mount Chart other = Chart({ kind: color })",
        ),
        (
            "mount Result<Chart, JsError> other = «Chart({ kind: color })»",
            T010::MissingOk {}.into(),
            "mount Chart other = Chart({ kind: color })",
        ),
    ]);
}

#[test]
fn a_promise_in_a_handler_or_an_effect_runs_as_an_action_or_in_a_mount() {
    let as_an_action = "\
Action<void, Bytes, JsError> image = action(() => chart.png())
<button on:click=@{() => image.run()}>Save</button>";
    let save = || {
        needs_an_action(
            "chart.png",
            "Action<void, Bytes, JsError>",
            "() => chart.png()",
        )
    };
    SALES.assert_mistakes(vec![
        (
            "<button on:click=@{() => «chart.png()»}>Save</button>",
            save(),
            as_an_action,
        ),
        (
            "<button on:click=@{() => {\n  Bytes image = «chart.png()»\n}}>Save</button>",
            save(),
            as_an_action,
        ),
        ("every(5s) { «chart.png()» }", save(), as_an_action),
        (
            "effect { «Chart.load(color)» }",
            needs_an_action(
                "Chart.load",
                "Action<void, Chart, JsError>",
                "() => Chart.load(color)",
            ),
            "mount Async<Chart, JsError> other = Chart.load(color)",
        ),
        (
            "effect { chart.update() } cleanup { «chart.png()» }",
            save(),
            "effect { chart.update() } cleanup { chart.destroy() }",
        ),
    ]);
}

/// A throw is a bug there, so there's no failure for a `?` to pass on.
#[test]
fn a_question_mark_has_nothing_to_pass_on_there() {
    let on_plain_value = |found| T019::OnPlainValue { found }.into();
    SALES.assert_mistakes(vec![
        (
            "effect { «chart.update()?» }",
            on_plain_value("void"),
            "effect { chart.update() }",
        ),
        (
            "mount Chart other = «Chart({ kind: color })?»",
            on_plain_value("Chart"),
            "mount Chart other = Chart({ kind: color })",
        ),
    ]);
}

/// It's called for its value, so whoever calls it can decide.
#[test]
fn a_function_of_a_component_that_gives_something_back_decides_about_a_throw() {
    SALES.assert_mistakes(vec![(
        "function number first() { return «chart.bar(1).value» }",
        still_in_result("number"),
        "function Result<number, JsError> first() { return chart.bar(1).value }",
    )]);
}

/// An action's function waits for its calls, and the action keeps the error.
#[test]
fn an_action_decides_about_a_throw() {
    SALES.assert_types(&[(
        "Action<void, Chart, JsError> other = action(() => Chart.load(color))",
        &[
            "Chart: ChartClass",
            "color: string",
            "Chart.load(color): Result<Chart, JsError>",
            "() => Chart.load(color): () => Result<Chart, JsError>",
            "action(() => Chart.load(color)): Action<void, Chart, JsError>",
        ],
    )]);
}

/// The body of a component isn't one of those places: what it declares can say what happens then.
#[test]
fn a_component_decides_about_a_throw_in_what_it_declares() {
    let once = InProject {
        before: "\
import { measure } from \"chart-kit\"
component Sales() {",
        ..SALES
    };
    once.assert_types(&[(
        "Result<number, JsError> width = measure(\"tea\")",
        &[
            "\"tea\": string",
            "measure(\"tea\"): Result<number, JsError>",
        ],
    )]);
    once.assert_mistakes(vec![(
        "number width = «measure(\"tea\")»",
        still_in_result("number"),
        "number width = measure(\"tea\").orBug(\"it's a word\")",
    )]);

    let loads = InProject {
        before: "\
import Chart from \"chart-kit\"
component Sales() {",
        ..SALES
    };
    loads.assert_mistakes(vec![(
        "Async<Chart, JsError> chart = «Chart.load(\"sales\")»",
        promise_where_nothing_waits(),
        "mount Async<Chart, JsError> chart = Chart.load(\"sales\")",
    )]);
}

/// "A top-level constant may hold what a package makes, when the call doesn't wait" (Declarations → Constants).
#[test]
fn a_constant_of_a_file_holds_what_a_package_makes() {
    CONSTANT.assert_types(&[
        (
            "Chart chart = Chart(\"here\", { kind: \"bar\" })",
            &[
                "\"here\": string",
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "Chart(\"here\", { kind: \"bar\" }): Chart",
            ],
        ),
        (
            "Chart chart = Chart({ kind: \"bar\" }).resize(5)",
            &[
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "Chart({ kind: \"bar\" }): Chart",
                "5: number",
                "Chart({ kind: \"bar\" }).resize(5): Chart",
            ],
        ),
    ]);
    CONSTANT.assert_mistakes(vec![
        (
            "Chart chart = «Chart({ kind: \"bar\" })?»",
            T019::OnPlainValue { found: "Chart" }.into(),
            "Chart chart = Chart({ kind: \"bar\" })",
        ),
        (
            "Chart chart = «Chart.load(\"sales\")»",
            promise_where_nothing_waits(),
            "Chart chart = Chart({ kind: \"sales\" })",
        ),
        // Deciding about its failure doesn't make it wait.
        (
            "Chart chart = «Chart.load(\"sales\")».orBug(\"it's there\")",
            promise_where_nothing_waits(),
            "Chart chart = Chart({ kind: \"sales\" })",
        ),
    ]);
}

/// "Except in a worker file, where it takes a `?`": without the value, the worker doesn't start.
#[test]
fn a_constant_of_a_worker_file_waits_for_a_promise() {
    let in_a_worker = InProject {
        path: "lib/charts.worker.lr",
        ..CONSTANT
    };
    in_a_worker.assert_types(&[(
        "Chart chart = Chart.load(\"sales\")?",
        &[
            "Chart: ChartClass",
            "\"sales\": string",
            "Chart.load(\"sales\"): Result<Chart, JsError>",
            "Chart.load(\"sales\")?: Chart",
        ],
    )]);
    in_a_worker.assert_mistakes(vec![(
        "Chart chart = «Chart.load(\"sales\")»",
        still_in_result("Chart"),
        "Chart chart = Chart.load(\"sales\")?",
    )]);
}

/// A row is the first setup statement of the file, which has no name.
#[test]
fn a_setup_statement_has_no_decision() {
    let setup = InProject {
        item: "",
        before: "\
import Chart from \"chart-kit\"
import { plain } from \"chart-kit\"",
        ..CONSTANT
    };
    setup.assert_types(&[
        (
            "Chart.register(5, \"bars\")",
            &[
                "Chart: ChartClass",
                "5: number",
                "\"bars\": string",
                "Chart.register(5, \"bars\"): void",
            ],
        ),
        (
            "plain.kind = \"bar\"",
            &[
                "plain: Chart.Options",
                "plain.kind: string",
                "\"bar\": string",
            ],
        ),
    ]);
    setup.assert_mistakes(vec![(
        "«Chart.load(\"sales\")»",
        promise_where_nothing_waits(),
        "Chart.register(5)",
    )]);
}
