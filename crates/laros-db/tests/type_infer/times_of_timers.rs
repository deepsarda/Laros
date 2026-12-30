//! `after(d) { … }` and `every(d) { … }` take a `Duration`, and `everyFrame (Duration step) { … }` gives one (Compiler → 11.
//! Type checking → The walk's rule for each kind of statement; API reference → 12.4 Timers). Whoever knows
//! `setTimeout(save, 3000)` writes a number.

use laros_diagnostics::messages::T010;

use crate::programs::number_for_duration;
use crate::rows_in_a_project::InProject;

const IN_START: InProject<'static> = InProject {
    path: "components/clock.component.lr",
    item: "Clock",
    before: "\
component Clock(number seconds, number? maybe, Duration? pause) {
  mut number count = 0
  mut Duration seen = 0s
  mut Timer? hide = null
  function void start() {",
    after: "  }\n  <button on:click=@{start}>@{count} @{format.duration(seen)}</button>\n}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_timer_takes_a_duration_and_no_number() {
    IN_START.assert_mistakes(vec![
        (
            "after(«3000») { count = 3 }",
            number_for_duration("3000").into(),
            "after(3s) { count = 3 }",
        ),
        (
            "every(«seconds») { count += 1 }",
            T010::OneStepAway {
                found: "number",
                expected: "Duration",
                before: "",
                value: "seconds",
                after: " * 1ms",
                why: " for milliseconds. A length that's always the same has its unit behind it, like `30s`",
            }
            .into(),
            "every(seconds * 1ms) { count += 1 }",
        ),
        (
            "every(«maybe») { count += 1 }",
            T010::MaybeNull { found: "number?" }.into(),
            "every((maybe ?? 5) * 1s) { count += 1 }",
        ),
        (
            "after(«pause») { count = 3 }",
            T010::MaybeNull { found: "Duration?" }.into(),
            "after(pause ?? 1s) { count = 3 }",
        ),
        // Its value is a `Timer` all the same.
        (
            "hide = after(«500») { count = 3 }",
            number_for_duration("500").into(),
            "hide = after(500ms) { count = 3 }",
        ),
    ]);
}

#[test]
fn the_time_since_the_last_frame_is_a_duration() {
    IN_START.assert_mistakes(vec![(
        "everyFrame (number «step») { count += 1 }",
        T010::LambdaParam {
            name: "step",
            written: "number",
            given: "Duration",
        }
        .into(),
        "everyFrame (Duration step) { seen += step }",
    )]);
}
