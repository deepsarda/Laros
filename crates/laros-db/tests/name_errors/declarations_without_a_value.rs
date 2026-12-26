//! A declaration that stops after its name, like `Hello there`, may be no declaration at all: what's missing
//! behind the name is the error that people see, and not that there's no type `Hello` ("One mistake gives one
//! message": Compiler → 16. Diagnostics, hover and the graph dump). One with a value is a declaration, so its
//! unknown type is reported.

use super::names_in_other_files::assert_shown;
use crate::{assert_errors, no_type, no_value, no_value_at_the_top};

#[test]
fn a_declaration_without_its_value_shows_that_alone() {
    assert_shown(
        &[(
            "components/a.component.lr",
            concat!(
                "Hello «there»\n",
                "function void f() {\n",
                "  Hello «a»\n",
                "}\n",
                "component C() {\n",
                "  mut Hello «b»\n",
                "  mount Hello «c»\n",
                "  <p>a</p>\n",
                "}\n",
            ),
        )],
        &[
            no_value_at_the_top("Hello there", None),
            no_value("Hello a", None),
            no_value("mut Hello b", None),
            no_value("mount Hello c", None),
        ],
    );
}

#[test]
fn a_declaration_with_its_value_reports_its_unknown_type() {
    assert_errors(
        &[
            (
                "lib/a.lr",
                concat!(
                    "«Hello» there = 1\n",
                    "function void f() {\n",
                    "  «Hello» a = 1\n",
                    "  List<«Hello»> b = []\n",
                    "  mut «Hello»? c = null\n",
                    "}\n",
                ),
            ),
            // A `ref` needs no value, and a nullable field of the address starts out empty.
            (
                "lib/a.component.lr",
                concat!(
                    "component C() {\n",
                    "  url mut «Hello»? q\n",
                    "  ref «Hello» r\n",
                    "  mount «Hello» m = 1\n",
                    "  <p>a</p>\n",
                    "}\n",
                ),
            ),
        ],
        &std::array::from_fn::<_, 7, _>(|_| no_type("Hello")),
    );
}
