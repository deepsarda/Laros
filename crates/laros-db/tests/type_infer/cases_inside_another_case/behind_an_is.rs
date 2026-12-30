//! `e is Full`: what a test asks for that means a case inside another one, or the value that a case holds.

use super::{assert_shown, inside, no_case, of_e, only_inside};

/// Where a test stands.
const IF: &str = "if (HERE) { log.info(\"seen\") }";

/// No pattern can stand behind an `is` (Expressions → `is`, rule 1), so what's shown is a test that works.
#[test]
fn a_test_with_is_is_shown_a_comparison_or_a_second_test() {
    assert_shown(
        IF,
        vec![
            (
                "e is Full",
                of_e("Full", "SaveError", "e == App(Full)"),
                &["e == App(Full)"],
            ),
            (
                "e is Empty",
                of_e("Empty", "TitleError", "e == App(TitleError.Empty)"),
                &["e == App(TitleError.Empty)"],
            ),
            (
                "e is Timeout",
                only_inside(
                    "Timeout",
                    "RequestError",
                    &["e == App(Timeout)", "e == GaveUp(Timeout)"],
                ),
                &["e == App(Timeout)", "e == GaveUp(Timeout)"],
            ),
            (
                "gone is NotFound",
                only_inside("NotFound", "RequestError", &["gone == App(NotFound)"]),
                &["gone == App(NotFound)"],
            ),
            // Nothing can be compared with it, since what it holds isn't known, and a `match` would have to name every
            // other case too.
            (
                "e is TooLong",
                of_e("TooLong", "SaveError", "e is App && e.error is TooLong"),
                &["e is App && e.error is TooLong"],
            ),
        ],
    );
}

/// The value is of a type that a case holds, so the test for that case says it all.
#[test]
fn a_test_with_is_for_what_a_case_holds_asks_for_that_case() {
    assert_shown(
        IF,
        vec![
            (
                "clash is Clash",
                only_inside("Clash", "RequestError", &["clash is App"]),
                &["clash is App"],
            ),
            (
                "e is SaveError",
                only_inside("SaveError", "RequestError", &["e is App"]),
                &["e is App"],
            ),
            // `App` holds a union here, and the record is one of its members.
            (
                "moved is Clash",
                of_e("Clash", "MoveError", "moved is App && moved.error is Clash"),
                &["moved is App && moved.error is Clash"],
            ),
        ],
    );
}

/// Behind an `is`, the union in front of a case is no type to test for: `pay is OrderError.Expired` isn't true for each
/// `OrderError`.
#[test]
fn a_test_with_is_for_a_case_with_its_unions_name_in_front_means_that_case() {
    let of_big = || {
        inside(
            "Slow",
            "LoadError",
            "BigError",
            "big is LoadError && big is Slow",
        )
    };
    assert_shown(
        IF,
        vec![
            (
                "e is SaveError.Full",
                of_e("Full", "SaveError", "e == App(Full)"),
                &["e == App(Full)"],
            ),
            (
                "e is SaveError.TooLong",
                of_e("TooLong", "SaveError", "e is App && e.error is TooLong"),
                &["e is App && e.error is TooLong"],
            ),
            // Only the one of the union that's written.
            (
                "e is SaveError.Timeout",
                of_e("Timeout", "SaveError", "e == App(Timeout)"),
                &["e == App(Timeout)"],
            ),
            (
                "paid is OrderError.Expired",
                of_e("Expired", "OrderError", "paid == App(OrderError.Expired)"),
                &["paid == App(OrderError.Expired)"],
            ),
            // The member itself is one that `is` can ask for.
            (
                "pay is OrderError.Expired",
                inside(
                    "Expired",
                    "OrderError",
                    "PayError",
                    "pay == OrderError.Expired",
                ),
                &["pay == OrderError.Expired", "pay is OrderError"],
            ),
            (
                "big is LoadError.Slow",
                of_big(),
                &["big is LoadError && big is Slow"],
            ),
            ("big is Slow", of_big(), &["big is LoadError"]),
            // Another union's case, though `Plan` has one of that name.
            (
                "plan is Tariff.Free",
                no_case("Tariff.Free", "Plan"),
                &["plan is Plan.Free", "plan is Free"],
            ),
            ("plan is Inner.Dot", no_case("Dot", "Plan"), &[]),
        ],
    );
}

#[test]
fn a_test_with_is_for_a_case_that_holds_a_value_shows_each_place_of_it() {
    let places = [
        "twice is From && twice.i is Square",
        "twice is To && twice.i is Square",
    ];
    assert_shown(
        IF,
        vec![
            (
                "twice is Square",
                only_inside("Square", "Twice", &places),
                &places,
            ),
            // A field that may be `null`, where the first test narrows it.
            (
                "order.failure is TooLong",
                of_e(
                    "TooLong",
                    "SaveError",
                    "order.failure is App && order.failure.error is TooLong",
                ),
                &["order.failure is App && order.failure.error is TooLong"],
            ),
            (
                "order.failure is Full",
                of_e("Full", "SaveError", "order.failure == App(Full)"),
                &["order.failure == App(Full)", "order.failure is App"],
            ),
            // Two levels down.
            (
                "deep is Square",
                inside(
                    "Square",
                    "Inner",
                    "Deep",
                    "match (deep) { Down(Wrapped(Square(side))) => … }",
                ),
                &["deep is Down && deep.o is Wrapped && deep.o.i is Square"],
            ),
            // A second test would call it a second time.
            (
                "make() is TooLong",
                of_e(
                    "TooLong",
                    "SaveError",
                    "match (make()) { App(TooLong(max)) => … }",
                ),
                &[],
            ),
        ],
    );
}
