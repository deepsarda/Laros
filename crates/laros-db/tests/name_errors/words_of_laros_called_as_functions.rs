//! "A word of Laros's own that isn't a function can't be called: `effect(…)`, `mount(…)`,
//! `after(…)`, `every(…)`, `everyFrame(…)`, `derived(…)`, `ref(…)` and `notFound(…)`. Each is one
//! compile error at the word, which shows how it's written" (API reference → 3.10 JavaScript globals
//! and what replaces them).

use crate::{assert_errors, assert_no_errors, no_function, unknown, unknown_or_text};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// All but `notFound`, a reserved word that's right without the call: `word_errors` tests that one.
const WORDS: [&str; 7] = [
    "effect",
    "mount",
    "after",
    "every",
    "everyFrame",
    "derived",
    "ref",
];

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

/// `items.forEach(effect)`: what isn't called may as well be a variable that nobody declared.
#[test]
fn a_word_of_laros_that_is_not_called_is_a_name_like_any_other() {
    for word in WORDS {
        for (uses, expected) in [
            ("log.info(«§»)", unknown_or_text(word)),
            ("number a = «§»", unknown(word, None)),
            ("log.info(«§».size)", unknown(word, None)),
            ("log.info(«§».go())", unknown(word, None)),
        ] {
            println!("{word} in {uses}");
            let uses = uses.replace('§', word);
            let file = format!("function void go() {{ {uses} }}\n");
            assert_errors(&[(LR, &file)], &[expected]);
        }
    }
}

#[test]
fn a_function_of_the_files_own_may_have_the_word_as_its_name() {
    for word in WORDS {
        for file in [
            "function number §(number a) { return a }\nfunction void go() { log.info(§(1), §) }\n",
            "import { § } from \"./b\"\nfunction void go() { log.info(§(1), §) }\n",
            "import § from \"effects\"\nfunction void go() { log.info(§(1), §) }\n",
            "function void go(() => void §) { log.info(§(), §) }\n",
            "function void go() {\n  function number §() { return 1 }\n  log.info(§(), §)\n}\n",
        ] {
            let [file, other] = [file, "function number §(number a) { return a }\n"]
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
    for word in WORDS {
        println!("{word}");
        let file = format!("function void go() {{ log.info(«{word}»(1, «wrong1»)) }}\n");
        assert_errors(
            &[(LR, &file)],
            &[no_function(word), unknown_or_text("wrong1")],
        );
    }
}
