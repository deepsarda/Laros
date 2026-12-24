//! "What follows `is` is a type, or a union's case without its fields. `shape is Circle(r)` is one
//! compile error" (Language specification → Expressions). The names that such a pattern would have
//! given are no second mistake, wherever a pattern's names could be read.

use laros_diagnostics::Code;

use crate::{Expected, assert_declares, error};

const SHAPES: &str = concat!(
    "union Shape = Circle(number r) | Square(number side)\n",
    "function void g(number n) { }\n",
    "function void go(Shape x) {\n",
    "  if (§) ¤\n",
    "}\n",
);

/// Asserts that a condition `written` has the one error `expected`, and that it alone declares the
/// names marked in `used`, what stands behind the condition. With `right` in its place, which names
/// nothing, each of them is an error.
#[track_caller]
fn assert_named(written: &str, right: &str, used: &str, expected: Expected) {
    assert_declares(("lib/a.lr", SHAPES), (written, right), used, &[expected]);
}

/// Below the `if`, the value is a `Circle`.
#[test]
fn a_name_in_a_test_that_is_not_for_a_case_is_known_below_it() {
    let no = |written: &str| {
        error(
            Code::S149,
            &format!("Laros has no `{written}`"),
            "Write `!(x is Circle)`.",
        )
    };
    assert_named(
        "x «is not Circle(r)»",
        "!(x is Circle)",
        "{ return }\n  g(«r»)",
        no("is not Circle(r)"),
    );
    assert_named(
        "x «is not Circle c»",
        "!(x is Circle)",
        "{ return }\n  g(«c».r)",
        no("is not Circle c"),
    );
}

#[test]
fn a_name_in_a_test_for_a_case_is_known_in_the_block_it_decides() {
    let pattern = || {
        error(
            Code::S170,
            "a pattern can't follow `is`",
            "To look inside a case, use `match`. To compare with a whole value, use `==`.",
        )
    };
    for (written, used) in [
        ("x is Circle«(r)»", "{ g(«r») }"),
        ("x is Circle «c»", "{ g(«c».r) }"),
    ] {
        assert_named(written, "x is Circle", used, pattern());
    }
}
