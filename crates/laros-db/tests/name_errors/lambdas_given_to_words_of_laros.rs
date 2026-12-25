//! `everyFrame((dt) => { … })`: "a word of Laros's own that isn't a function can't be called … Each is
//! one compile error at the word, which shows how it's written" (API reference → 3.10 JavaScript globals
//! and what replaces them). The advice has a block in the lambda's place, so the types that the lambda's
//! parameters lack are no second mistake: "one mistake gives one message" (Compiler → 12. Diagnostics →
//! What stops a flood of follow-on errors).

use laros_diagnostics::{NoteId, messages::S103};

use crate::{Expected, assert_errors, assert_no_errors, error, no_function, not_laros, unknown};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

const WORDS: [&str; 6] = ["effect", "mount", "after", "every", "everyFrame", "derived"];

/// The functions of React and of JavaScript in whose place Laros has one of these words.
const FUNCTIONS: [&str; 6] = [
    "useEffect",
    "useLayoutEffect",
    "onMount",
    "setTimeout",
    "setInterval",
    "requestAnimationFrame",
];

/// The error at a parameter that lacks its type, `like` that.
fn no_type(name: &str, like: &str) -> Expected {
    error(S103 {
        name,
        what: NoteId::Type,
        fix: NoteId::WriteItBeforeTheName.with([like]),
    })
}

/// What stands in the parentheses: lambdas with parameters that have no type, whose names count as
/// declared.
const GIVEN: [&str; 9] = [
    "(x) => { log.info(x) }",
    "(x) => log.info(x)",
    "x => log.info(x)",
    "x => { log.info(x); log.info(x + 1) }",
    "(x, y) => { log.info(x, y) }",
    "500, (x) => { log.info(x) }",
    "(x) => { log.info(x) }, 500",
    "(x) => log.info(x), [1, 2]",
    "(\n    x,\n    y,\n  ) => {\n    log.info(x, y)\n  }",
];

/// Where a call stands, with `§` for it.
const PLACES: [(&str, &str); 6] = [
    (LR, "function void go() { § }\n"),
    (LR, "function void go() {\n  §\n  log.info(1)\n}\n"),
    (LR, "function void go() { number a = § }\n"),
    (LR, "function void go() { }\nnumber a = §\n"),
    (COMPONENT, "component C(number go) {\n  §\n  <p>a</p>\n}\n"),
    (
        COMPONENT,
        "component C(number go) {\n  effect { § }\n  <p>a</p>\n}\n",
    ),
];

#[test]
fn a_lambda_with_no_types_given_to_a_word_of_laros_is_the_one_error_of_the_call() {
    for word in WORDS {
        for given in GIVEN {
            for (path, place) in PLACES {
                println!("{word}({given}) in {place}");
                let file = place.replace('§', &format!("«{word}»({given})"));
                assert_errors(&[(path, &file)], &[no_function(word)]);
            }
        }
    }
}

/// `requestAnimationFrame((time) => { … })`: the advice is the same block, so the lambda's head goes with
/// the call here too.
#[test]
fn a_lambda_with_no_types_given_to_a_function_that_is_a_block_in_laros_is_the_one_error_of_the_call()
 {
    for name in FUNCTIONS {
        for given in GIVEN {
            for (path, place) in PLACES {
                println!("{name}({given}) in {place}");
                let file = place.replace('§', &format!("«{name}»({given})"));
                assert_errors(&[(path, &file)], &[not_laros(name)]);
            }
        }
    }
}

/// What the lambda's body holds is read as ever, and so is a lambda given to anything else in it.
#[test]
fn another_mistake_in_such_a_lambda_is_an_error_of_its_own() {
    for word in WORDS {
        println!("{word}");
        let file =
            format!("function void go() {{\n  «{word}»((x) => {{ log.info(x, «wrong1») }})\n}}\n");
        assert_errors(
            &[(LR, &file)],
            &[no_function(word), unknown("wrong1", None)],
        );
        let file = format!(
            "function void go(List<string> xs) {{\n  «{word}»((x) => {{\n    xs.forEach((«y») => log.info(x, y))\n  }})\n}}\n"
        );
        assert_errors(
            &[(LR, &file)],
            &[no_function(word), no_type("y", "string y")],
        );
    }
}

/// "One that your file declares or imports is yours", so there the lambda is what lacks a type.
#[test]
fn a_lambda_with_no_types_given_to_a_function_of_the_files_own_lacks_them() {
    for word in WORDS.into_iter().chain(FUNCTIONS) {
        for file in [
            "function void §((number) => void f) { f(1) }\nfunction void go() { §((«x») => { log.info(x) }) }\n",
            "import { § } from \"timers\"\nfunction void go() { §((«x») => { log.info(x) }) }\n",
            "function void go(((number) => void) => void §) { §((«x») => { log.info(x) }) }\n",
        ] {
            let file = file.replace('§', word);
            println!("{file}");
            assert_errors(&[(LR, &file)], &[no_type("x", "string x")]);
        }
    }
}

#[test]
fn a_lambda_with_types_given_to_a_function_of_the_files_own_has_no_error() {
    for word in WORDS.into_iter().chain(FUNCTIONS) {
        for file in [
            "function void §((number) => void f) { f(1) }\nfunction void go() { §((number x) => { log.info(x) }) }\n",
            "import { § } from \"timers\"\nfunction void go() { §((number x) => { log.info(x) }) }\n",
            "function void go(((number) => void) => void §) { §((number x) => { log.info(x) }) }\n",
        ] {
            let file = file.replace('§', word);
            println!("{file}");
            assert_no_errors(&[(LR, &file)]);
        }
    }
}

/// The forms that the advice writes, with a name of the program's own for the time since the last frame.
#[test]
fn every_frame_and_the_other_timers_in_their_own_form_have_no_error() {
    for timer in [
        "everyFrame (Duration step) { log.info(step) }",
        "everyFrame (Duration elapsed) { log.info(elapsed) }",
        "everyFrame(Duration elapsed) { log.info(elapsed) }",
        "everyFrame (Duration elapsed) {\n    count += 1\n    log.info(elapsed, count)\n  }",
        "after(500ms) { log.info(count) }",
        "after(500ms) { ys.forEach((number y) => log.info(y)) }",
        "every(5s) { count += 1 }",
    ] {
        println!("{timer}");
        let file = format!(
            "component C(List<number> ys) {{\n  mut number count = 0\n  effect {{ {timer} }}\n  <p on:click=@{{() => {{ {timer} }}}}>@{{count}}</p>\n}}\n"
        );
        assert_no_errors(&[(COMPONENT, &file)]);
        // The name is that block's alone.
        if timer.contains("Duration elapsed") {
            let file = file.replace("@{count}", "@{«elapsed»}");
            assert_errors(&[(COMPONENT, &file)], &[unknown("elapsed", None)]);
        }
    }
}
