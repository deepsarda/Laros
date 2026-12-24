//! "A word of Laros's own that isn't a function can't be called: `effect(…)`, `mount(…)`,
//! `after(…)`, `every(…)`, `everyFrame(…)`, `derived(…)` and `ref(…)`. Each is one compile error at
//! the word, which shows how it's written" (API reference → 3.10 JavaScript globals and what
//! replaces them).

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// Each word, and how the advice writes it.
const WORDS: [(&str, &str); 7] = [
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
    (
        "ref",
        "Write `mut number count = 0` for a value, or `ref dom.HTMLDivElement box` for an element.",
    ),
];

fn no_function(word: &str, advice: &str) -> Expected {
    error(Code::F056, &format!("`{word}` isn't a function"), advice)
}

/// What stands in the parentheses.
const GIVEN: [&str; 7] = [
    "",
    "() => { log.info(1) }",
    "() => log.info(1), [1, 2]",
    "5s, () => { log.info(1) }",
    "() => { log.info(1) }, 1000",
    "go",
    "0",
];

/// Where a call stands, with `§` for it.
const PLACES: [(&str, &str); 8] = [
    (LR, "function void go() { § }\n"),
    (LR, "function void go() {\n  §\n  log.info(1)\n}\n"),
    (LR, "function void go() { log.info(§) }\n"),
    (LR, "function void go() { number a = § }\n"),
    (LR, "function void go() { }\nnumber a = §\n"),
    (
        LR,
        "function void go() { go2(() => §) }\nfunction void go2(() => void f) { f() }\n",
    ),
    (COMPONENT, "component C(number go) {\n  §\n  <p>a</p>\n}\n"),
    (
        COMPONENT,
        "component C(number go) {\n  effect { § }\n  <p>a</p>\n}\n",
    ),
];

#[test]
fn a_word_of_laros_that_is_called_is_one_error_at_the_word() {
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

/// `items.forEach(effect)`: what isn't called may as well be a variable that nobody declared.
#[test]
fn a_word_of_laros_that_is_not_called_is_a_name_like_any_other() {
    for (word, _) in WORDS {
        for uses in [
            "log.info(«§»)",
            "number a = «§»",
            "log.info(«§».size)",
            "log.info(«§».go())",
        ] {
            println!("{word} in {uses}");
            let uses = uses.replace('§', word);
            let file = format!("function void go() {{ {uses} }}\n");
            assert_errors(&[(LR, &file)], &[unknown(word, None)]);
        }
    }
}

#[test]
fn a_function_of_the_files_own_may_have_the_word_as_its_name() {
    for (word, _) in WORDS {
        for file in [
            "function number §(number a) { return a }\nfunction void go() { log.info(§(1), §) }\n",
            "import { § } from \"./b\"\nfunction void go() { log.info(§(1), §) }\n",
            "import § from \"effects\"\nfunction void go() { log.info(§(1), §) }\n",
            "function void go(() => void §) { log.info(§(), §) }\n",
            "function void go() {\n  function number §() { return 1 }\n  log.info(§(), §)\n}\n",
        ] {
            let [file, other] = [file, "export function number §(number a) { return a }\n"]
                .map(|text| text.replace('§', word));
            println!("{file}");
            assert_no_errors(&[(LR, &file), ("lib/b.lr", &other)]);
        }
    }
}

/// What the advice writes is right.
#[test]
fn each_word_written_as_the_advice_says_is_no_error() {
    let file = concat!(
        "import { Chart } from \"chart.js\"\n",
        "component C(number a, number b) {\n",
        "  mut number count = 0\n",
        "  ref dom.HTMLDivElement box\n",
        "  derived number total = a + b\n",
        "  mount Chart chart = Chart(box) cleanup { chart.destroy() }\n",
        "  effect { log.info(total) }\n",
        "  effect { after(500ms) { count += 1 } }\n",
        "  effect { every(5s) { count += 1 } }\n",
        "  effect { everyFrame (Duration step) { log.info(step) } }\n",
        "  <div ref=@{box}>@{total}</div>\n",
        "}\n",
    );
    assert_no_errors(&[(COMPONENT, file)]);
}

/// The call is the one mistake, and what it's given is read as ever.
#[test]
fn a_name_given_to_a_word_that_is_called_is_looked_up() {
    for (word, advice) in WORDS {
        println!("{word}");
        let file = format!("function void go() {{ log.info(«{word}»(1, «wrong1»)) }}\n");
        assert_errors(
            &[(LR, &file)],
            &[no_function(word, advice), unknown("wrong1", None)],
        );
    }
}
