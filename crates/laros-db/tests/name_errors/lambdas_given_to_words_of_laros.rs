//! `everyFrame((dt) => { … })`: "a word of Laros's own that isn't a function can't be called … Each is
//! one compile error at the word, which shows how it's written" (API reference → 3.10 JavaScript globals
//! and what replaces them). The advice has a block in the lambda's place, so the types that the lambda's
//! parameters lack are no second mistake: "one mistake gives one message" (Compiler → 12. Diagnostics →
//! What stops a flood of follow-on errors).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// Each word, and how the advice writes it.
const WORDS: [(&str, &str); 6] = [
    ("effect", "Write its code in a block: `effect { … }`."),
    (
        "mount",
        "Write `effect { … }` instead, or `mount T name = …` for a value that's made once.",
    ),
    ("after", "Write its code in a block: `after(500ms) { … }`."),
    ("every", "Write its code in a block: `every(5s) { … }`."),
    (
        "everyFrame",
        "Write its code in a block: `everyFrame (Duration step) { … }`.",
    ),
    ("derived", "Write `derived number total = a + b`."),
];

/// The functions of React and of JavaScript in whose place Laros has one of these words, and the advice
/// for each.
#[rustfmt::skip]
const FUNCTIONS: [(&str, &str); 6] = [
    ("useEffect", "Use `effect { … }`, or `mount` for what's made once."),
    ("useLayoutEffect", "Use `effect { … }`, or `mount` for what's made once."),
    ("onMount", "Use `effect { … }`, or `mount` for what's made once."),
    ("setTimeout", "Use `after(500ms) { ... }` to run code once, or `every(...)` to repeat."),
    ("setInterval", "Use `every(...) { ... }` to run code again and again."),
    ("requestAnimationFrame", "Use `everyFrame (Duration step) { ... }` to run code on every frame."),
];

fn no_function(word: &str, advice: &str) -> Expected {
    error(Code::F056, &format!("`{word}` isn't a function"), advice)
}

/// The error at a parameter that lacks its type, `like` that.
fn no_type(name: &str, like: &str) -> Expected {
    error(
        Code::S103,
        &format!("`{name}` has no type"),
        &format!("Write it before the name, like `{like}`."),
    )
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
    for (word, advice) in WORDS {
        for given in GIVEN {
            for (path, place) in PLACES {
                println!("{word}({given}) in {place}");
                let file = place.replace('§', &format!("«{word}»({given})"));
                assert_errors(&[(path, &file)], &[no_function(word, advice)]);
            }
        }
    }
}

/// `requestAnimationFrame((time) => { … })`: the advice is the same block, so the lambda's head goes with
/// the call here too.
#[test]
fn a_lambda_with_no_types_given_to_a_function_that_is_a_block_in_laros_is_the_one_error_of_the_call()
 {
    for (name, advice) in FUNCTIONS {
        for given in GIVEN {
            for (path, place) in PLACES {
                println!("{name}({given}) in {place}");
                let file = place.replace('§', &format!("«{name}»({given})"));
                let no_function = error(Code::F008, &format!("Laros has no `{name}`"), advice);
                assert_errors(&[(path, &file)], &[no_function]);
            }
        }
    }
}

/// What the lambda's body holds is read as ever, and so is a lambda given to anything else in it.
#[test]
fn another_mistake_in_such_a_lambda_is_an_error_of_its_own() {
    for (word, advice) in WORDS {
        println!("{word}");
        let file =
            format!("function void go() {{\n  «{word}»((x) => {{ log.info(x, «wrong1») }})\n}}\n");
        assert_errors(
            &[(LR, &file)],
            &[no_function(word, advice), unknown("wrong1", None)],
        );
        let file = format!(
            "function void go(List<string> xs) {{\n  «{word}»((x) => {{ xs.forEach((«y») => log.info(x, y)) }})\n}}\n"
        );
        assert_errors(
            &[(LR, &file)],
            &[no_function(word, advice), no_type("y", "string y")],
        );
    }
}

/// "One that your file declares or imports is yours", so there the lambda is what lacks a type.
#[test]
fn a_lambda_with_no_types_given_to_a_function_of_the_files_own_lacks_them() {
    for (word, _) in WORDS.into_iter().chain(FUNCTIONS) {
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
    for (word, _) in WORDS.into_iter().chain(FUNCTIONS) {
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
