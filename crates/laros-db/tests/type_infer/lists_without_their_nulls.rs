//! `names.withoutNulls()` "on a `List<T?>`: the items that aren't `null`" (API reference → 1.4 `List<T>`). What it gives is
//! a `List<T>`, so nothing behind it has to ask for `null` again. A list never becomes one by itself: "a `List<string>`
//! isn't a `List<string?>`" (Language specification → Types → Using one type where
//! another is expected).

use laros_diagnostics::messages::{T010, T014};

use crate::programs::{Around, Says, assert_rows, does_not_fit};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; string? nick; Pii<string>? email }
function void print(List<string> all) {}
function void show(List<string?> names, List<User> users, List<string> known, List<Pii<string>?> hidden, string first, string? middle) {
  ",
    after: "\n}\n",
};

/// The error of a `List<string?>` that goes where a `List<string>` is wanted: "Write `names.withoutNulls()`".
fn with_nulls(value: &str) -> Vec<Says> {
    let (found, expected) = ("List<string?>", "List<string>");
    vec![
        T010::ListWithNulls {
            found,
            expected,
            value,
        }
        .into(),
    ]
}

fn mismatch(found: &str, expected: &str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

#[test]
fn a_list_whose_items_may_be_null_gives_those_that_are_not() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<string> all = names.withoutNulls()",
                &["names: List<string?>", "names.withoutNulls(): List<string>"],
            ),
            (
                "print(names.withoutNulls())",
                &[
                    "names: List<string?>",
                    "names.withoutNulls(): List<string>",
                    "print(names.withoutNulls()): void",
                ],
            ),
            // What the error of `names.filter(…)` says to write.
            (
                "List<string> all = names.filter((string? it) => it != \"\").withoutNulls()",
                &[
                    "names: List<string?>",
                    "it: string?",
                    "\"\": string",
                    "it != \"\": boolean",
                    "(string? it) => it != \"\": (string?) => boolean",
                    "names.filter((string? it) => it != \"\"): List<string?>",
                    "names.filter((string? it) => it != \"\").withoutNulls(): List<string>",
                ],
            ),
            // The items come from a function that gives `null` for some, and the next one gets none of these.
            (
                "List<number> all = users.map((User u) => u.nick).withoutNulls().map((string it) => it.length)",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.nick: string?",
                    "(User u) => u.nick: (User) => string?",
                    "users.map((User u) => u.nick): List<string?>",
                    "users.map((User u) => u.nick).withoutNulls(): List<string>",
                    "it: string",
                    "it.length: number",
                    "(string it) => it.length: (string) => number",
                    "users.map((User u) => u.nick).withoutNulls().map((string it) => it.length): List<number>",
                ],
            ),
            // An empty list, and the parts of a name, of which one may be missing.
            (
                "List<string?> none = []\n  List<string> all = none.withoutNulls()",
                &[
                    "[]: List<string?>",
                    "none: List<string?>",
                    "none.withoutNulls(): List<string>",
                ],
            ),
            (
                "string whole = [first, middle].withoutNulls().join(\" \")",
                &[
                    "first: string",
                    "middle: string?",
                    "[first, middle]: List<string?>",
                    "[first, middle].withoutNulls(): List<string>",
                    "\" \": string",
                    "[first, middle].withoutNulls().join(\" \"): string",
                ],
            ),
        ],
        vec![
            ("List<string> all = «names»", with_nulls("names")),
            ("print(«names»)", with_nulls("names")),
            // `filter` leaves the type of the items as it is.
            (
                "List<string> all = «names.filter((string? it) => it != null)»",
                with_nulls("names.filter((string? it) => it != null)"),
            ),
            // Without its `null`s it wouldn't be a list of numbers either.
            (
                "List<number> all = «names»",
                mismatch("List<string?>", "List<number>"),
            ),
        ],
    );
}

#[test]
fn a_list_that_holds_no_null_stays_as_it_is() {
    assert_rows(
        IN_SHOW,
        &[(
            "List<string> all = known.withoutNulls()",
            &["known: List<string>", "known.withoutNulls(): List<string>"],
        )],
        vec![],
    );
}

/// Only the `null`s of the list itself go, and not those of a list in it.
#[test]
fn a_list_in_the_list_keeps_its_nulls() {
    const NESTED: Around = Around {
        before: "function void show(List<List<string?>?> pages, List<string?>? maybe) {\n  ",
        ..IN_SHOW
    };
    assert_rows(
        NESTED,
        &[
            (
                "List<List<string?>> all = pages.withoutNulls()",
                &[
                    "pages: List<List<string?>?>",
                    "pages.withoutNulls(): List<List<string?>>",
                ],
            ),
            // A list that may be missing itself.
            (
                "List<string>? all = maybe?.withoutNulls()",
                &[
                    "maybe: List<string?>?",
                    "maybe?.withoutNulls(): List<string>?",
                ],
            ),
        ],
        vec![
            (
                "List<List<string>> all = «pages.withoutNulls()»",
                mismatch("List<List<string?>>", "List<List<string>>"),
            ),
            (
                "List<string> all = «maybe.withoutNulls»()",
                vec![
                    T014::NullableReceiver {
                        inner: "List<string?>",
                        name: "withoutNulls",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

#[test]
fn personal_data_keeps_its_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<Pii<string>> all = hidden.withoutNulls()",
                &[
                    "hidden: List<Pii<string>?>",
                    "hidden.withoutNulls(): List<Pii<string>>",
                ],
            ),
            (
                "Pii<List<string>> all = users.map((User u) => u.email).withoutNulls()",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.email: Pii<string>?",
                    "(User u) => u.email: (User) => Pii<string>?",
                    "users.map((User u) => u.email): List<Pii<string>?>",
                    "users.map((User u) => u.email).withoutNulls(): List<Pii<string>>",
                ],
            ),
        ],
        vec![
            (
                "List<string> all = «hidden.withoutNulls()»",
                mismatch("List<Pii<string>>", "List<string>"),
            ),
            (
                "print(«hidden.withoutNulls()»)",
                mismatch("List<Pii<string>>", "List<string>"),
            ),
        ],
    );
}

/// The label of a whole list stays on the whole.
#[test]
fn a_labeled_list_stays_labeled() {
    const LABELED: Around = Around {
        before: "function void show(Pii<List<string?>> hidden) {\n  ",
        ..IN_SHOW
    };
    assert_rows(
        LABELED,
        &[(
            "Pii<List<string>> all = hidden.withoutNulls()",
            &[
                "hidden: Pii<List<string?>>",
                "hidden.withoutNulls(): Pii<List<string>>",
            ],
        )],
        vec![(
            "List<string> all = «hidden.withoutNulls()»",
            vec![
                T010::LabelNeedsReveal {
                    inner: "List<string>",
                }
                .into(),
            ],
        )],
    );
}
