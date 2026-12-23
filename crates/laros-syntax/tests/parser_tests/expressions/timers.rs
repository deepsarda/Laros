//! `after`, `every` and `everyFrame` start a timer where a block follows their parentheses, and
//! are names like any other everywhere else (Language specification → Statements → Grammar,
//! `TimerExpr`; Lexical structure → Contextual keywords: "At the start of a timer").

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// A timer is an expression, whose value is a `Timer`, or a statement of its own. The block is
/// the timer's on the next line too: a line that starts with `{` continues the line above.
#[test]
fn a_timer_is_a_statement_or_a_value() {
    let checked = assert_parse(
        "timers",
        Entry::Body,
        concat!(
            "after(5s) { shown = false }\n",
            "every(1m) { a() }\n",
            "everyFrame(Duration step) { x += step }\n",
            "everyFrame(Map<string, List<number>> step) { x = step }\n",
            "hide = after(4s) { shown = false }\n",
            "mount Timer t = every(5s) { a() }\n",
            "after(after(1s) { a() }) { b() }\n",
            "after(5s)\n",
            "{ a() }\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 9);
}

/// What tells a timer from a call is the `{` after its own `)`, and a string or markup holds
/// brackets that aren't code.
#[test]
fn a_timer_is_one_whatever_its_delay_holds() {
    let checked = assert_parse(
        "timers_with_long_delays",
        Entry::Body,
        concat!(
            "after(if (a) wait(b, [c, d], { \"e\": 1 }) else 5s) { a() }\n",
            "after(delay(\"a) b\")) { a() }\n",
            "every(delay(\"(\")) { a() }\n",
            "every(delay(\"a${b(\")\")} {\")) { a() }\n",
            "after(delay(<p>a ) (</p>)) { a() }\n",
            "after(match (a) { 1 => 1s; _ => 2s }) { a() }\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 6);
}

#[test]
fn with_no_block_after_them_the_words_are_names() {
    let checked = assert_parse(
        "timer_words_as_names",
        Entry::Body,
        concat!(
            "after(5s)\n",
            "every(x, y).z\n",
            "number n = every(n: 3)\n",
            "number k = everyFrame(3) + 1\n",
            "after()\n",
            "after<number>(3)\n",
            "after = every\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 0);
}

fn expected(found_at: usize, found: &str, needs: &str, add: &str) -> Diag {
    diag(
        Code::S020,
        found_at..found_at + found.len(),
        found,
        &format!("expected {needs}, found `{found}`"),
        &format!("Add {add} here."),
    )
}

/// `after` and `every` take one expression, with no name before it and no comma after it.
#[test]
fn anything_but_one_delay_is_one_error_and_the_block_stays() {
    let input = concat!(
        "after(1s, 2s) { a() }\n",
        "after(5s,) { a() }\n",
        "after(x: 5s) { a() }\n",
        "after() { a() }\n",
        "every( ) { a() }\n",
        "b()\n",
    );
    let no_close = |found: &str, nth| {
        let start = at(input, found, nth).start;
        expected(start, found, "`)`", "`)`")
    };
    let no_value = |timer: &str| {
        let close = at(input, timer, 0).end - 1;
        diag(
            Code::S065,
            close..close + 1,
            ")",
            "a value is missing after `(`",
            "Write the value, or remove the `(`.",
        )
    };
    let checked = assert_parse(
        "timers_without_one_delay",
        Entry::Body,
        input,
        &[
            no_close(",", 0),
            no_close(",", 1),
            no_close(":", 0),
            no_value("after()"),
            no_value("every( )"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 5);
}

/// `everyFrame` takes a type and a name, and the type is `Duration` (API reference → 12.4 Timers).
#[test]
fn anything_but_a_type_and_a_name_in_every_frame_is_one_error_and_the_block_stays() {
    let input = concat!(
        "everyFrame() { a() }\n",
        "everyFrame(step) { b(step) }\n",
        "everyFrame(3) { c() }\n",
        "everyFrame(Duration step, number d) { e(step) }\n",
        "f()\n",
    );
    let close = |nth| at(input, ")", nth).start;
    let checked = assert_parse(
        "every_frame_without_a_type_and_a_name",
        Entry::Body,
        input,
        &[
            expected(close(0), ")", "a type", "a type"),
            diag(
                Code::S103,
                at(input, "step", 0),
                "step",
                "`step` has no type",
                "Write it before the name, like `Duration step`.",
            ),
            expected(at(input, "3", 0).start, "3", "a type", "a type"),
            expected(at(input, ",", 0).start, ",", "`)`", "`)`"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 4);
}

/// A `(` that a `{` cuts short, and a `)` too many: one error each, and the block is the timer's.
#[test]
fn a_timers_parentheses_that_end_wrong_are_one_error_and_the_block_stays() {
    let input = concat!(
        "after(5s { a() }\n",
        "everyFrame(Duration step { b(step) }\n",
        "every(5s)) { c() }\n",
        "d()\n",
    );
    let extra = at(input, "))", 0).start + 1;
    let checked = assert_parse(
        "timers_whose_parentheses_end_wrong",
        Entry::Body,
        input,
        &[
            expected(at(input, "{", 0).start, "{", "`)`", "`)`"),
            expected(at(input, "{", 1).start, "{", "`)`", "`)`"),
            diag(
                Code::S022,
                extra..extra + 1,
                ")",
                "this `)` closes nothing: no `(` is open here",
                "Remove it, or add the `(` it was meant to close.",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 3);
}

/// The line below isn't the call's, so the `(` is the one never closed.
#[test]
fn a_timer_word_whose_parenthesis_its_line_ends_is_a_call_left_open() {
    let input = "after(5s\nb()\n";
    assert_parse(
        "timer_word_left_open",
        Entry::Body,
        input,
        &[diag(
            Code::S021,
            at(input, "(", 0),
            "(",
            "this `(` is never closed",
            "Close it with `)`.",
        )],
    );
}

#[test]
fn every_frame_with_its_type_alone_lacks_the_name() {
    let input = "everyFrame(Duration) { a() }\nf()\n";
    let close = at(input, ")", 0).start;
    let checked = assert_parse(
        "every_frame_with_its_type_alone",
        Entry::Body,
        input,
        &[diag(
            Code::S020,
            close..close + 1,
            ")",
            "expected a name, found `)`",
            "Add a name here.",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 1);
}
