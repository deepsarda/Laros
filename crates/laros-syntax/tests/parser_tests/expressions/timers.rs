//! `after`, `every` and `everyFrame` start a timer where a block follows their parentheses, and
//! are names like any other everywhere else (Language specification → Statements → Grammar,
//! `TimerExpr`; Lexical structure → Contextual keywords: "At the start of a timer").

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S022, S065, S103},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag};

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
            "every(delay(\"a@{b(\")\")} {\")) { a() }\n",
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

fn left_over(found_at: usize, found: &str) -> Diag {
    diag(
        S020::Leftover {
            found: NoteId::Quoted.with([found]),
        },
        found_at..found_at + found.len(),
        found,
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
    // Right behind the one delay.
    let no_close = |delay: &str| {
        let end = at(input, delay, 0).end;
        diag(
            S020::Leftover {
                found: NoteId::Quoted.with([","]),
            },
            end..end + 1,
            ",",
        )
    };
    let no_value = |timer: &str| {
        let open = timer.find('(').expect("a parenthesis");
        let end = at(input, timer, 0).start + open + 1;
        diag(
            S065::Value {
                sign: "(",
                what: NoteId::MissingValue,
            },
            end..end,
            "",
        )
    };
    let checked = assert_parse(
        "timers_without_one_delay",
        Entry::Body,
        input,
        &[
            no_close("after(1s"),
            no_close("after(5s"),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([":"]),
                },
                at(input, ":", 0),
                ":",
            ),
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
    let checked = assert_parse(
        "every_frame_without_a_type_and_a_name",
        Entry::Body,
        input,
        &[
            diag(
                S065::Value {
                    sign: "(",
                    what: NoteId::MissingType,
                },
                behind(input, "(", 0),
                "",
            ),
            diag(
                S103 {
                    name: "step",
                    what: NoteId::Type,
                    fix: NoteId::WriteItBeforeTheName.with(["Duration step"]),
                },
                at(input, "step", 0),
                "step",
            ),
            left_over(at(input, "3", 0).start, "3"),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([","]),
                },
                at(input, ",", 0),
                ",",
            ),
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
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 0),
                "(",
            )
            .safe_over(behind(input, "5s", 0), ")"),
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 2),
                "(",
            )
            .safe_over(behind(input, "step", 0), ")"),
            diag(
                S022 {
                    close: ")",
                    open: "(",
                },
                extra..extra + 1,
                ")",
            )
            .not_safe(""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 3);
}

/// The line below isn't the call's, so the `(` is the one never closed.
#[test]
fn a_timer_word_whose_parenthesis_its_line_ends_is_a_call_left_open() {
    let input = "after(5s\nb()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )],
    );
}

#[test]
fn every_frame_with_its_type_alone_lacks_the_name() {
    let input = "everyFrame(Duration) { a() }\nf()\n";
    let checked = assert_errors(
        Entry::Body,
        input,
        &[diag(
            S065::Value {
                sign: "Duration",
                what: NoteId::MissingName,
            },
            behind(input, "Duration", 0),
            "",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::TIMER_EXPR), 1);
}
