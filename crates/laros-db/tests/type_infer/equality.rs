//! What `==` and `!=` can compare, and what they can't (Language specification → Expressions → Comparison and
//! equality, rules 3 to 6).

use laros_diagnostics::Code;
use laros_diagnostics::messages::T011;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; List<string> tags }
record Settings { string name; () => void onSave }
record Panel { number width; Settings settings }
union Button = Plain | Custom(Markup label)
function void show(User asha, User ravi, List<User> users, List<User> others, Settings old, Settings new, Panel left, Panel right, Button first, Button second, () => void go, () => void stay, (() => void)? maybe, Regex digits, Regex letters, Markup head, Markup foot, Markup? extra, List<() => void> steps, List<() => void> more) {
  ",
    after: "\n}\n",
};

fn never(op: &'static str, what: &'static str) -> Says {
    T011::EqualsNever { op, what }.into()
}

#[test]
fn values_with_a_function_or_markup_anywhere_inside_cannot_be_compared() {
    let inside = |ty, field, inner| {
        T011::EqualsInside {
            op: "==",
            ty,
            field,
            inner,
        }
        .into()
    };
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean equal = asha == ravi",
                &["asha: User", "ravi: User", "asha == ravi: boolean"],
            ),
            (
                "boolean equal = users != others",
                &[
                    "users: List<User>",
                    "others: List<User>",
                    "users != others: boolean",
                ],
            ),
            (
                "boolean equal = old.name == new.name",
                &[
                    "old: Settings",
                    "old.name: string",
                    "new: Settings",
                    "new.name: string",
                    "old.name == new.name: boolean",
                ],
            ),
            (
                "boolean equal = same(go, stay)",
                &[
                    "go: () => void",
                    "stay: () => void",
                    "same(go, stay): boolean",
                ],
            ),
            // A test for `null` compares nothing inside.
            (
                "boolean there = maybe != null",
                &[
                    "maybe: (() => void)?",
                    "null: (() => void)?",
                    "maybe != null: boolean",
                ],
            ),
            (
                "boolean there = null != extra",
                &["null: Markup?", "extra: Markup?", "null != extra: boolean"],
            ),
        ],
        vec![
            (
                "boolean equal = «old == new»",
                vec![inside("Settings", "onSave", "a function")],
            ),
            (
                "boolean equal = «first == second»",
                vec![inside("Button", "label", "markup")],
            ),
            // The function is two levels down.
            (
                "boolean equal = «left == right»",
                vec![Says::Something(Code::T011)],
            ),
            (
                "boolean equal = «go == stay»",
                vec![never("==", "functions")],
            ),
            (
                "boolean equal = «go != stay»",
                vec![never("!=", "functions")],
            ),
            (
                "boolean equal = «digits == letters»",
                vec![never("==", "`Regex` values")],
            ),
            (
                "boolean equal = «head == foot»",
                vec![never("==", "`Markup` values")],
            ),
            (
                "boolean equal = «steps == more»",
                vec![never("==", "`List<() => void>` values")],
            ),
        ],
    );
}

/// `T` could stand for a function.
#[test]
fn a_type_parameter_is_compared_by_a_function_or_by_its_order() {
    const IN_CHECK: Around = Around {
        path: "lib/a.lr",
        item: "check",
        before: "function void check<T, U>(T a, T b, T? maybe, List<T> items, List<T> others, U one, U other, boolean matches(U x, U y)) where T is Comparable {\n  ",
        after: "\n}\n",
    };
    let of_a_parameter = |op, param| T011::EqualsTypeParam { op, param }.into();
    assert_rows(
        IN_CHECK,
        &[
            (
                "boolean equal = matches(one, other)",
                &["one: U", "other: U", "matches(one, other): boolean"],
            ),
            (
                "boolean equal = a.compare(b) == 0",
                &[
                    "a: T",
                    "b: T",
                    "a.compare(b): number",
                    "0: number",
                    "a.compare(b) == 0: boolean",
                ],
            ),
            (
                "boolean there = maybe != null",
                &["maybe: T?", "null: T?", "maybe != null: boolean"],
            ),
        ],
        vec![
            (
                "boolean equal = «one == other»",
                vec![of_a_parameter("==", "U")],
            ),
            // An order isn't enough for `==`.
            ("boolean equal = «a != b»", vec![of_a_parameter("!=", "T")]),
            (
                "boolean equal = «items == others»",
                vec![of_a_parameter("==", "T")],
            ),
        ],
    );
}
