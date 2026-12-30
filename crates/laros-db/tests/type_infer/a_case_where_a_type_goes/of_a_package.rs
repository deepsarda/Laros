//! `Size.Small s`, where `Size` is a package's `"small" | "large"`. "A dotted name is a type from an npm package"
//! (Language specification → Types → Writing types, rule 6), so a dot alone is no mistake here: `shop.Size s`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T002;

use crate::packages::cases_behind_their_unions_name::{SHOP, SIZES};
use crate::rows_in_a_project::assert_files;

use super::a_case;

const SHOW: &str = "function void show(HERE x) { log.info(\"seen\") }";

/// Checks a `line` with the `written` type for its `HERE`, which has the error, and with each of the `right` ones.
#[track_caller]
fn assert_a_type_goes_in(line: &str, written: &str, says: Message, right: &[&str]) {
    let of = |ty: &str| format!("{}\n{}\n", SHOP.before, line.replace("HERE", ty));
    let wrong = of(&format!("«{written}»"));
    let right: Vec<_> = right.iter().map(|ty| of(ty)).collect();
    let right = right.iter().map(|text| (SHOP.path, text.as_str(), vec![]));
    let rows = std::iter::once((SHOP.path, wrong.as_str(), vec![says])).chain(right);
    assert_files(SHOP.beside, rows.collect());
}

#[test]
fn a_case_of_a_package_is_no_type_in_each_place_where_one_goes() {
    for line in [
        SHOW,
        "function HERE show(Size size) { return size }",
        "function void show(Size size) { HERE x = size }",
        "function void show(List<HERE> all) { log.info(\"seen\") }",
        "function void show(HERE? x) { log.info(\"seen\") }",
        "function void show(List<Size> all) { all.forEach((HERE x) => log.info(\"seen\")) }",
        "record Shirt { HERE size }",
        "union Fit = type HERE | Open",
    ] {
        let says = a_case("Size.Small", "Size");
        assert_a_type_goes_in(line, "Size.Small", says, &["Size"]);
    }
}

/// Each of the names is shown as it's written.
#[test]
fn a_union_of_a_package_is_shown_by_the_name_that_it_has_here() {
    for size in SIZES {
        for case in ["Small", "Unlisted"] {
            let written = format!("{size}.{case}");
            assert_a_type_goes_in(SHOW, &written, a_case(&written, size), &[size]);
        }
        let nothing = T002::NothingInIt {
            name: "Middle",
            of: size,
        };
        let written = format!("{size}.Middle");
        assert_a_type_goes_in(SHOW, &written, nothing.into(), &[size, "string"]);
    }
}

/// `Box | Tube`, whose cases are types of the package.
#[test]
fn a_type_of_a_package_stands_without_the_union_that_it_is_a_case_of() {
    let alone = T002::Alone {
        name: "Box",
        of: "Parcel",
    };
    let right = ["Box", "Parcel", "shop.Box", "shop.Parcel"];
    assert_a_type_goes_in(SHOW, "Parcel.Box", alone.into(), &right);
}
