//! "A misspelled keyword that starts a statement …, like `retrun a` or `whlie (a)`, is one compile
//! error too, which names the keyword" (Language specification → Statements → Statements of other
//! languages). One that stands alone, like `brek`, reads as a value's name, so its error is that
//! nothing declares it, and the keyword is named only where it could stand.

use crate::{assert_errors, unknown};

/// The keywords that may stand alone, each with a misspelling of it.
const WORDS: [(&str, &str); 4] = [
    ("brek", "break"),
    ("contineu", "continue"),
    ("retrun", "return"),
    ("rais", "raise"),
];

/// Asserts the one error of each word in the `§` of each place, which stands in the `BODY` of `text`:
/// the word is unknown there, and its keyword is offered where it's one of those beside the place.
#[track_caller]
fn assert_offered(text: &str, places: &[(&str, &[&str])]) {
    for (place, keywords) in places {
        assert_eq!(place.matches('§').count(), 1, "{place}");
        for (word, keyword) in WORDS {
            let code = place.replace('§', &format!("«{word}»"));
            println!("{code}");
            let offered = keywords.contains(&keyword).then_some(keyword);
            assert_errors(
                &[("components/a.component.lr", &text.replace("BODY", &code))],
                &[unknown(word, offered)],
            );
        }
    }
}

const IN_A_FUNCTION: &str = concat!(
    "union Payment = Paid | Failed(string reason)\n",
    "function void save() { }\n",
    "function void go(boolean ready, List<string> names, Async<string> found, Payment paid) {\n",
    "  BODY\n",
    "}\n",
);

const IN_A_COMPONENT: &str = concat!(
    "function void save() { }\n",
    "component A(boolean ready, List<string> names, Async<string> found) {\n",
    "  BODY\n",
    "}\n",
);

/// "`break` leaves the innermost loop. `continue` skips to its next round", and "`return` alone leaves
/// a `void` function" (Statements → break and continue, return).
#[test]
fn a_loop_offers_break_and_continue_and_a_function_return() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("§", &["return"]),
            ("if (ready) { § }", &["return"]),
            ("while (ready) { § }", &["break", "continue", "return"]),
            (
                "for (string name of names) { § }",
                &["break", "continue", "return"],
            ),
            (
                "while (ready) { if (ready) { save() } else { § } }",
                &["break", "continue", "return"],
            ),
            // Below the loop, and in what it repeats over.
            ("while (ready) { save() }\n  §", &["return"]),
            ("while (§) { save() }", &[]),
        ],
    );
}

/// "Both work in `while` loops, and in `for` loops that don't produce markup", and "`return` can't
/// stand in the body of a component" (Statements → break and continue, return).
#[test]
fn a_loop_that_produces_markup_offers_neither_break_nor_continue() {
    assert_offered(
        IN_A_COMPONENT,
        &[
            ("§\n  <p>a</p>", &[]),
            (
                "for (string name of names; key name) {\n    <p>@{name}</p>\n    §\n  }",
                &[],
            ),
            // The code of a handler is a function's, with loops of its own.
            (
                "<ul>@for (string name of names; key name) { <li on:click=@{() => { §; save() }}>a</li> }</ul>",
                &["return"],
            ),
            (
                "<p on:click=@{() => { while (ready) { § } }}>a</p>",
                &["break", "continue", "return"],
            ),
            ("function void close() { § }\n  <p>a</p>", &["return"]),
        ],
    );
}

/// "… a lambda or a function in between, whose edge the loop is outside of" (Statements → break and
/// continue). A timer's block runs later and "is handler code", which has its `return` as anywhere, and
/// one that runs after the response "has no `return`" (Statements → after).
#[test]
fn a_block_that_runs_on_its_own_inside_a_loop_offers_neither_break_nor_continue() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("while (ready) { after(5s) { § } }", &["return"]),
            ("while (ready) { every(5s) { § } }", &["return"]),
            (
                "while (ready) { everyFrame (Duration step) { § } }",
                &["return"],
            ),
            ("while (ready) { after response { § } }", &[]),
            (
                "while (ready) { names.forEach((string name) => { §; save() }) }",
                &["return"],
            ),
            (
                "while (ready) {\n    function void inner() { § }\n    inner()\n  }",
                &["return"],
            ),
            (
                "names.forEach((string name) => { while (ready) { § } })",
                &["break", "continue", "return"],
            ),
        ],
    );
    assert_offered(
        IN_A_COMPONENT,
        &[("after(5s) { § }\n  <p>a</p>", &["return"])],
    );
}

/// "The value of a block is its last statement" (Statements → Blocks and their values, rule 2), so a
/// name that's all of a lambda is most likely the value it gives.
#[test]
fn a_lambda_of_one_name_offers_no_keyword() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("names.map((string name) => §)", &[]),
            ("names.map((string name) => { § })", &[]),
            ("while (ready) { names.map((string name) => §) }", &[]),
        ],
    );
}

/// "Inside a `Failed` arm, passes on the failure that arm matched", and it's allowed in "`Failed` arms
/// only" (Expressions → raise and notFound). An arm without braces takes a value, which `raise` is and
/// the other three aren't.
#[test]
fn a_failed_arm_offers_raise() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("match (found) { Failed => §; _ => save() }", &["raise"]),
            ("match (found) { Failed(e) => §; _ => save() }", &["raise"]),
            (
                "match (found) { Failed(GaveUp(_)) => §; _ => save() }",
                &["raise"],
            ),
            (
                "match (found) { Failed(GaveUp(_)) | Failed(Bug(_)) => §; _ => save() }",
                &["raise"],
            ),
            (
                "match (found) { Failed => { §; save() }; _ => save() }",
                &["return", "raise"],
            ),
            (
                "while (ready) { match (found) { Failed => §; _ => save() } }",
                &["raise"],
            ),
            (
                "while (ready) { match (found) { Failed => { § }; _ => save() } }",
                &["break", "continue", "return", "raise"],
            ),
            (
                "match (found) { Failed => { for (string name of names) { § } }; _ => save() }",
                &["break", "continue", "return", "raise"],
            ),
            // A `match` inside the arm is inside it too.
            (
                "match (found) { Failed => match (ready) { true => §; false => save() }; _ => save() }",
                &["raise"],
            ),
        ],
    );
    assert_offered(
        IN_A_COMPONENT,
        &[
            (
                "<div>@match (found) { Failed => §; _ => <p>a</p> }</div>",
                &["raise"],
            ),
            (
                "<ul>@for (string name of names; key name) { <li>@match (found) { Failed => §; _ => <p>a</p> }</li> }</ul>",
                &["raise"],
            ),
        ],
    );
}

/// "A bare `raise` outside a `Failed` arm is a compile error" (Patterns → raise inside an arm). An arm
/// that takes another state as well has no failure to pass on, and "a case of your own called …
/// `Failed` is written with its union" (Patterns → The states of live values, rule 5).
#[test]
fn an_arm_of_another_case_offers_no_raise() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("match (found) { Done(_) => §; _ => save() }", &[]),
            ("match (found) { Failed => save(); _ => § }", &[]),
            ("match (found) { Pending | Failed => §; _ => save() }", &[]),
            ("match (paid) { Payment.Failed(_) => §; _ => save() }", &[]),
            (
                "match (found) { Done(_) => { §; save() }; _ => save() }",
                &["return"],
            ),
            (
                "while (ready) { match (found) { Done(_) => §; _ => save() } }",
                &[],
            ),
            (
                "while (ready) { match (found) { Done(_) => { § }; _ => save() } }",
                &["break", "continue", "return"],
            ),
            // Below the `match` whose arm it was.
            (
                "match (found) { Failed => save(); _ => save() }\n  §",
                &["return"],
            ),
        ],
    );
}

/// A name that's a part of something is a value that's meant to be one.
#[test]
fn a_name_that_does_not_stand_alone_is_offered_no_keyword() {
    assert_offered(
        IN_A_FUNCTION,
        &[
            ("while (ready) { log.info(§) }", &[]),
            ("while (ready) { string name = § }", &[]),
            ("while (ready) { return § }", &[]),
            ("while (ready) { if (§) { save() } }", &[]),
            ("match (found) { Failed => log.info(§); _ => save() }", &[]),
            ("match (found) { Failed => raise §; _ => save() }", &[]),
        ],
    );
}
