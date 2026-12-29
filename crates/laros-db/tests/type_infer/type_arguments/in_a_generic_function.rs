//! The body of a generic function: a value of type `T` has what its constraints promise, and nothing else.

use laros_diagnostics::messages::{T014, T015};

use super::mismatch;
use crate::programs::{Around, assert_rows};

/// The function that the rows are the body of. `T` and `U` are its own.
const IN_A_GENERIC_FUNCTION: Around = Around {
    path: "lib/a.lr",
    item: "check",
    before: "\
interface Named { function string name(number most) }
interface Scaled { function Self scaled(number by) }
function void check<T, U>(T a, T b, List<T> items, U other) where T is Comparable, T is Named, T is Scaled {
  ",
    after: "\n}\n",
};

#[test]
fn a_type_parameter_has_the_functions_of_its_constraints() {
    let no_member = |ty, name| T014::NoSuchMember { ty, name }.into();
    assert_rows(
        IN_A_GENERIC_FUNCTION,
        &[
            (
                "boolean more = a.compare(b) > 0",
                &[
                    "a: T",
                    "b: T",
                    "a.compare(b): number",
                    "0: number",
                    "a.compare(b) > 0: boolean",
                ],
            ),
            ("boolean less = a < b", &["a: T", "b: T", "a < b: boolean"]),
            (
                "number order = a.compare(other: b)",
                &["a: T", "b: T", "a.compare(other: b): number"],
            ),
            (
                "string label = a.name(8)",
                &["a: T", "8: number", "a.name(8): string"],
            ),
            // `Self` is the type that has the constraint.
            (
                "T twice = a.scaled(2)",
                &["a: T", "2: number", "a.scaled(2): T"],
            ),
            (
                "List<string> labels = items.map((T item) => item.name(8))",
                &[
                    "items: List<T>",
                    "item: T",
                    "8: number",
                    "item.name(8): string",
                    "(T item) => item.name(8): (T) => string",
                    "items.map((T item) => item.name(8)): List<string>",
                ],
            ),
        ],
        vec![
            (
                "number order = a.compare(«3»)",
                vec![mismatch("number", "T")],
            ),
            (
                "number order = a.compare(«other»)",
                vec![mismatch("U", "T")],
            ),
            (
                "number order = «a.compare()»",
                vec![
                    T015::MissingArg {
                        callee: "compare",
                        name: "other",
                    }
                    .into(),
                ],
            ),
            (
                "string label = a.name(«\"8\"»)",
                vec![mismatch("string", "number")],
            ),
            ("number wide = «a.width»", vec![no_member("T", "width")]),
            // Only `T` has the constraints.
            (
                "number order = «other.compare»(other)",
                vec![no_member("U", "compare")],
            ),
        ],
    );
}
