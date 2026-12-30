//! `everyFrame((dt) => { … })`: "a word of Laros's own that isn't a function can't be called … Each is
//! one compile error at the word, which shows how it's written" (API reference → 3.10 JavaScript globals
//! and what replaces them). The advice has a block in the lambda's place, so nothing is said of the types
//! that the lambda's parameters lack: "A line shows one error" (`docs/errors.md` → One error for
//! a line).

use laros_diagnostics::messages::{S021, S103};

use crate::{
    Expected, assert_errors, assert_no_errors, error, no_function, not_laros, unknown,
    unknown_or_text,
};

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

/// The error at a parameter in parentheses that lacks its type.
fn no_type(name: &str) -> Expected {
    error(S103::VariableOrParameter { name })
}

/// The same where the function that gets the lambda says the type: `right` is the parameter with it.
fn needs(name: &str, right: &str) -> Expected {
    error(S103::KnownType { name, right }).rewritten_as(right)
}

/// What stands in the parentheses: lambdas with parameters that have no type, whose names count as
/// declared.
const GIVEN: [&str; 8] = [
    "(x) => { log.info(x) }",
    "(x) => log.info(x)",
    "x => log.info(x)",
    "x => { log.info(x); log.info(x + 1) }",
    "(x, y) => { log.info(x, y) }",
    "500, (x) => { log.info(x) }",
    "(x) => { log.info(x) }, 500",
    "(x) => log.info(x), [1, 2]",
];

/// A lambda whose parameters stand on lines of their own, so they're told about their types.
const ON_MORE_LINES: &str = "(\n    «x,\n    y»,\n  ) => {\n    log.info(x, y)\n  }";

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

/// Asserts that a call of `name` with a lambda is the error `of_the_call`, and nothing more on its line.
#[track_caller]
fn assert_one_error_on_the_line_of_the_call(name: &str, of_the_call: &Expected) {
    let no_types = error(S103::Several {
        names: "`x` and `y`",
        first: "x",
    });
    let on_more_lines = [of_the_call.clone(), no_types];
    let given = GIVEN.map(|given| (given, std::slice::from_ref(of_the_call)));
    for (given, expected) in given
        .into_iter()
        .chain([(ON_MORE_LINES, &on_more_lines[..])])
    {
        for (path, place) in PLACES {
            println!("{name}({given}) in {place}");
            let file = place.replace('§', &format!("«{name}»({given})"));
            assert_errors(&[(path, &file)], expected);
        }
    }
}

#[test]
fn a_lambda_with_no_types_given_to_a_word_of_laros_is_the_one_error_of_the_calls_line() {
    for word in WORDS {
        assert_one_error_on_the_line_of_the_call(word, &no_function(word));
    }
}

/// `requestAnimationFrame((time) => { … })`: the advice is the same block.
#[test]
fn a_lambda_with_no_types_given_to_a_function_of_react_or_javascript_is_the_one_error_of_the_calls_line()
 {
    for name in FUNCTIONS {
        assert_one_error_on_the_line_of_the_call(name, &not_laros(name));
    }
}

/// A list of parameters on lines of its own is wrong by itself, so it's told beside the call, also where
/// the code ends in the middle of the lambda. The `(` of the call is never closed either: it stands on a
/// line that has its error, and hides nothing on the lines below.
#[test]
fn a_parameter_below_the_call_lacks_its_type_where_the_lambda_is_cut_off() {
    let words = WORDS.map(|word| (word, no_function(word)));
    let functions = FUNCTIONS.map(|name| (name, not_laros(name)));
    let never_closed = error(S021::Brace {});
    let y = no_type("y");
    for (name, of_the_call) in words.into_iter().chain(functions) {
        println!("{name}");
        let at_the_top = format!("«{name}»((\n «y»\n)=>«{{»");
        let expected = [of_the_call, y.clone(), never_closed.clone()];
        assert_errors(&[(LR, &at_the_top)], &expected);
        let in_a_function = format!("function void f() «{{»\n  «{name}»((\n    «y»\n  ) => «{{»");
        let expected = [std::slice::from_ref(&never_closed), &expected[..]].concat();
        assert_errors(&[(LR, &in_a_function)], &expected);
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
            &[no_function(word), unknown_or_text("wrong1")],
        );
        let file = format!(
            "function void go(List<string> xs) {{\n  «{word}»((x) => {{\n    xs.forEach((«y») => log.info(x, y))\n  }})\n}}\n"
        );
        assert_errors(&[(LR, &file)], &[no_function(word), needs("y", "string y")]);
    }
}

/// "One that your file declares or imports is yours", so there the lambda is what lacks a type.
#[test]
fn a_lambda_with_no_types_given_to_a_function_of_the_files_own_lacks_them() {
    for word in WORDS.into_iter().chain(FUNCTIONS) {
        let number = needs("x", "number x");
        for (file, expected) in [
            (
                "function void §((number) => void f) { f(1) }\nfunction void go() { §((«x») => { log.info(x) }) }\n",
                &number,
            ),
            // Nobody has read what this package's function takes.
            (
                "import { § } from \"timers\"\nfunction void go() { §((«x») => { log.info(x) }) }\n",
                &no_type("x"),
            ),
            (
                "function void go(((number) => void) => void §) { §((«x») => { log.info(x) }) }\n",
                &number,
            ),
        ] {
            let file = file.replace('§', word);
            println!("{file}");
            assert_errors(&[(LR, &file)], std::slice::from_ref(expected));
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
