//! Names of other languages than JavaScript, where a value, a call or a string's tag goes, and Laros's
//! own words where one is called like a function (API reference → 3.10 JavaScript globals and what
//! replaces them).

use crate::words::Place::{CalledName, CalledWord, Line, Name, Tag};
use crate::words::Topic::{
    self, Components, Conditions, Dates, Effects, Elements, Lambdas, Lists, Logging, Methods, Null,
    OtherLanguages, Pages, Records, Sharing, State, Tests, Texts, Timers, Types,
};
use crate::words::WordRow;

use super::{
    ARROW, COUNT, DERIVE, EFFECT, ELEMENT, IN_BROWSER, IS, LACKS, MOUNT, MUT, NO_VALUE, NOT,
    NOT_NEEDED, PLAIN_TEXT, PRINT, REMEMBER, TEST,
};

const OF_SVELTE: &str = "`«word»` comes from Svelte, and Laros doesn't need it";

const NO_FUNCTION: &str = "`«word»` isn't a function";

const fn name(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Name, wrong, topic, help)
}

const fn called(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, CalledName, wrong, topic, help)
}

/// One of Laros's own words, called as if it were a function.
const fn own_word(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, CalledWord, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    // Other languages'.
    name(&["lambda"], LACKS, Lambdas, &[ARROW]),
    // Many a union has a case `None`, so only type checking can tell one by itself from that, and swap it.
    name(&["None"], LACKS, Null, &["Write `null` instead."]).own_fix(),
    name(&["nil", "undefined"], LACKS, Null, &[
        "Write `null` instead. It's the only empty value there is.",
    ]).own_fix(),
    name(&["print"], LACKS, Logging, &[
        PRINT,
        "To print the page on paper, use `dom.window.print()`.",
    ]),
    name(&["Console.WriteLine", "printf", "println"], LACKS, Logging, &[PRINT]),
    name(&["Guid.NewGuid"], LACKS, Texts, &["Write `random.uuid` instead."]).swap("random.uuid"),
    name(&[
        "TimeSpan.FromDays", "TimeSpan.FromHours", "TimeSpan.FromMilliseconds",
        "TimeSpan.FromMinutes", "TimeSpan.FromSeconds",
    ], LACKS, Dates, &[
        "Put `ms`, `s`, `m`, `h` or `d` right after the number, for example: `5s`.",
    ]),
    name(&["super"], LACKS, Records, &[
        "Nothing inherits here. Put the one record inside the other, as a field, and use it through that field.",
    ]),
    name(&["this"], "`this` doesn't mean anything here", Methods, &[
        "In a component, use the name of the variable or function itself.",
        "In an `impl`, write `self` for the value that the function was called on.",
    ]).own_fix(),
    // The runes of Svelte.
    name(&["$state"], OF_SVELTE, State, &[MUT]),
    name(&["$derived"], OF_SVELTE, State, &[DERIVE]),
    name(&["$effect"], OF_SVELTE, Effects, &[
        "Put the code in an `effect` block, for example: `effect { … }`. It runs again whenever something it uses changes.",
    ]),
    name(&["$props"], OF_SVELTE, Components, &[
        "Write each one as a parameter of the component, for example: `component Card(string title) { … }`.",
    ]),
    // Jest's, and Rust's for a test.
    called(&["it"], LACKS, Tests, &[TEST]),
    called(&["describe"], LACKS, Tests, &[
        "Tests don't go in groups. Say in each test's name what it's about, for example: `test \"sum adds two numbers\" { … }`.",
    ]),
    called(&["assert_eq", "expect"], LACKS, Tests, &[
        "Use `assert` instead, for example: `assert sum == 3`.",
    ]),
    called(&["len"], LACKS, Lists, &[
        "Put `.length` at the end instead, for example: `names.length`.",
    ]),
    called(&["new"], NOT_NEEDED, Records, &[
        "To make a list, use square brackets: `[]` is an empty one.",
        "To make a map, use braces: `{}` is an empty one.",
        "To make a record, write its name and its fields, for example: `Todo { title: \"Buy milk\" }`.",
    ]),
    called(&["not"], LACKS, Conditions, &[NOT]),
    called(&["onDestroy"], LACKS, Effects, &[
        "To clean up when the component goes away, add a `cleanup` to the effect, for example: `effect { … } cleanup { … }`.",
    ]),
    called(&["onMount"], LACKS, Effects, &[
        EFFECT,
        MOUNT,
    ]),
    called(&["range"], LACKS, Lists, &[COUNT]),
    called(&["require"], LACKS, Sharing, &[
        "Import it at the top of the file, for example: `import { readFile } from \"node:fs/promises\"`.",
    ]),
    called(&["str"], LACKS, Texts, &["Put the value into a string, for example: `\"@{count}\"`."]),
    called(&["typeof"], LACKS, Types, &[
        IS,
        NO_VALUE,
        IN_BROWSER,
    ]),
    WordRow::new(&["pass"], Line, NOT_NEEDED, OtherLanguages, &[
        "Take it out. A block can simply be empty.",
    ]),
    WordRow::new(&["f"], Tag, "A string doesn't need an `f` in front", Texts, &[PLAIN_TEXT]),
    own_word(&["after"], NO_FUNCTION, Timers, &[
        "Write the time in parentheses and then a block, for example: `after(3s) { … }`.",
    ]),
    own_word(&["cleanup"], NO_FUNCTION, Effects, &[
        "For an effect, write it right behind the block, for example: `effect { … } cleanup { … }`. It runs before the effect runs again, and when the component goes away.",
        "For a `mount`, write it behind the value, for example: `mount Chart chart = Chart(canvas, options) cleanup { chart.destroy() }`. It runs when the component goes away.",
    ]),
    own_word(&["derived"], NO_FUNCTION, State, &[
        "Put it in front of a variable, for example: `derived number total = price * count`. It's always up to date.",
    ]),
    own_word(&["effect"], NO_FUNCTION, Effects, &[
        "Write a block right after it, for example: `effect { … }`. It runs again whenever something it uses changes.",
    ]),
    own_word(&["every"], NO_FUNCTION, Timers, &[
        "Write the time in parentheses and then a block, for example: `every(5s) { … }`.",
    ]),
    own_word(&["everyFrame"], NO_FUNCTION, Timers, &[
        "Give the time since the last frame a name, and then write a block, for example: `everyFrame (Duration step) { … }`.",
    ]),
    own_word(&["mount"], NO_FUNCTION, Effects, &[
        EFFECT,
        MOUNT,
    ]),
    own_word(&["notFound"], NO_FUNCTION, Pages, &[
        "Write it without the parentheses: `notFound`.",
    ]).own_fix(),
    own_word(&["ref"], NO_FUNCTION, Elements, &[
        REMEMBER,
        ELEMENT,
    ]),
    own_word(&["test"], NO_FUNCTION, Tests, &[TEST]),
];
