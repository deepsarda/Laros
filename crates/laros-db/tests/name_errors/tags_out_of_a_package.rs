//! A component out of a package, as a tag. "React and Vue components **can't** run inside Laros. Plain JavaScript
//! libraries can" (Language specification → Modules → npm packages, rule 10), and a component of your own calls them.
//! What the checker says about the tag's props is in `type_infer/packages`.

use laros_diagnostics::messages::{F002, T029};
use laros_diagnostics::words::Place;

use crate::{Expected, assert_errors, assert_no_errors, error, of_word};

const PAGE: &str = "ui/page.component.lr";

/// A package whose types are saved.
const CHART_KIT: (&str, &str) = (
    ".laros/npm/chart-kit.json",
    include_str!("../type_infer/packages/chart-kit.json"),
);

fn from_a_package(tag: &str, from: &str) -> Expected {
    error(T029::FromAPackage { tag, from })
}

/// Checks a component of these imports and tags, beside a binding file and a saved package.
fn assert_tags(imports: &str, tags: &str, expected: &[Expected]) {
    println!("{imports}\n{tags}");
    let file = format!("{imports}\n\ncomponent Panel() {{\n  {tags}\n}}\n");
    assert_errors(
        &[
            (PAGE, &file),
            ("bindings/plot.ts", "export * from \"./rest\"\n"),
            CHART_KIT,
        ],
        expected,
    );
}

#[test]
fn a_component_out_of_a_package_is_an_error_at_each_tags_name() {
    const MATERIAL: &str = "@mui/material";
    for (import, tags, expected) in [
        (
            "import { Button } from \"@mui/material\"",
            "<«Button» variant=\"contained\">Save</Button>",
            vec![from_a_package("Button", MATERIAL)],
        ),
        (
            "import { Button, Card } from \"@mui/material\"",
            "<«Card»><«Button» /><«Button»>Save</Button></Card>",
            vec![
                from_a_package("Card", MATERIAL),
                from_a_package("Button", MATERIAL),
                from_a_package("Button", MATERIAL),
            ],
        ),
        // The name that the file gives it.
        (
            "import { Button as MuiButton } from \"@mui/material\"",
            "<«MuiButton»>Save</MuiButton>",
            vec![from_a_package("MuiButton", MATERIAL)],
        ),
        (
            "import Slider from \"@mui/material/Slider\"",
            "<«Slider» />",
            vec![from_a_package("Slider", "@mui/material/Slider")],
        ),
        (
            "import Chart from \"chart-kit\"",
            "<«Chart» />",
            vec![from_a_package("Chart", "chart-kit")],
        ),
        (
            "import { Plot } from \"~/bindings/plot.ts\"",
            "<«Plot» size=@{3} />",
            vec![from_a_package("Plot", "bindings/plot.ts")],
        ),
    ] {
        assert_tags(import, tags, &expected);
    }
}

/// The import has an error that says what to do, so the tag has none.
#[test]
fn a_component_whose_import_is_wrong_has_no_second_error_at_its_tag() {
    assert_tags(
        "import Link from «\"next/link\"»",
        "<Link href=\"/blog\">Blog</Link>",
        &[of_word("next/link", Place::Package)],
    );
    let react = "import { Suspense } from \"react\"";
    assert_tags(
        "import { Suspense } from «\"react\"»",
        "<Suspense>Wait</Suspense>",
        &[of_word("react", Place::Package).rewriting(react, "")],
    );
    assert_tags(
        "import { Missing } from «\"./missing\"»",
        "<Missing />",
        &[error(F002::Unknown {
            found: "./missing",
            file: "ui/missing.lr",
        })],
    );
}

/// The library draws into an element of your component, and your own component may have the name of the package's.
#[test]
fn a_component_of_your_own_that_calls_a_library_is_right() {
    assert_no_errors(&[
        (
            PAGE,
            "\
import { Chart, BarController } from \"chart.js\"
import { Button as MuiButton } from \"@mui/material\"
import { Card } from \"./card.component\"

Chart.register(BarController)

component Button(Markup children) {
  <button>@{children}</button>
}

component SalesChart(List<number> days) {
  ref dom.HTMLCanvasElement canvas
  mount Chart chart = Chart(canvas, { type: Bar, data: { labels: [], datasets: [] } }) cleanup { chart.destroy() }

  effect {
    chart.data.datasets = [{ label: \"Orders\", data: days }]
    chart.update()
  }

  <canvas ref=@{canvas} aria-label=\"Sales by day\"></canvas>
}

component Panel() {
  <Card><SalesChart days=@{[1, 2]} /><Button>Save</Button></Card>
}
",
        ),
        (
            "ui/card.component.lr",
            "component Card(Markup children) {\n  <section>@{children}</section>\n}\n",
        ),
    ]);
}
