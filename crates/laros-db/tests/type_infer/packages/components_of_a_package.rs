//! A component out of a package, whose tag is an error whatever its props are (Language specification → Modules → npm
//! packages, rule 10). The error itself is in `name_errors`, with each way to import one.

use crate::programs::{Program, wrong_errors_of_the_checker};

use super::CHART_KIT;

/// The package's types are saved, so what its `Chart` holds is known, and it's none of these props.
#[test]
fn the_props_of_a_packages_component_have_no_error_of_their_own() {
    let program = Program {
        path: "ui/sales.component.lr",
        item: "Sales",
        source: "\
import Chart from \"chart-kit\"
component Sales(List<number> days) {
  <Chart bars=\"many\" days=@{days} on:pick=@{() => log.info(\"picked\")}>
    <p>Sales</p>
  </Chart>
}
",
        beside: &[CHART_KIT],
    };
    assert_eq!(wrong_errors_of_the_checker(program, &[]), None);
}
