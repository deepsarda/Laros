//! What an import can't have, and what stands at the top of a file in another language (Language
//! specification → Modules → Imports).

use crate::words::Place::{Import, Package, Top};
use crate::words::Topic::{self, Components, Javascript, Markup, Pages, Server, Sharing};
use crate::words::WordRow;

use super::NOT_NEEDED;

const NO_TYPE_IN_IMPORT: &str = "You don't need `type` in an import";
const IMPORTED_LIKE: &str = "Say what you need, and then which file it's in, for example: `import { todos } from \"./todos\"`.";

const FRAMEWORKS: &[&str] = &["next", "react", "react-dom", "svelte", "vue"];

/// `next/navigation` is part of `next`, and `next-auth` is a package like any other.
fn is_below_a_framework(path: &str) -> bool {
    path.split_once('/')
        .is_some_and(|(package, _)| FRAMEWORKS.contains(&package))
}

const fn import(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Import, wrong, topic, help)
}

const fn package(
    words: &'static [&'static str],
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Package, NOT_NEEDED, topic, help)
}

const fn top(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Top, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    import(&["import type"], NO_TYPE_IN_IMPORT, Sharing, &[
        "Write `import` instead. A type is imported like everything else.",
    ]).swap("import"),
    // `import { type User } from "./users"`
    import(&["type"], NO_TYPE_IN_IMPORT, Sharing, &[
        "Take it out. A type is imported like everything else.",
    ]).swap(""),
    // A picture and a package's default export are imported without braces.
    import(&["import X from"], "This name needs braces around it", Sharing, &[
        "Put it between `{` and `}`, for example: `import { Card } from \"~/ui/card.component\"`. Only a package, a file in `bindings/`, or one like a picture or a PDF can go without them.",
    ]),
    import(&["from"], "In Laros, an import starts with `import`", Sharing, &[IMPORTED_LIKE]),
    import(&["#include", "use", "using"], "Laros writes `import`, not `«word»`", Sharing, &[
        IMPORTED_LIKE,
    ]),
    import(&["package"], NOT_NEEDED, Sharing, &[
        "Take this line out. Other files find this one by its name and its folder.",
    ]),
    package(FRAMEWORKS, Components, &[
        "Take this import out. Components and everything they need are part of the language.",
    ]).and_each(is_below_a_framework).own_fix(),
    package(&["next/image"], Components, &[
        "Take this import out. `<Image>` is part of Laros, so you can just use it.",
    ]).own_fix(),
    package(&["next/link"], Markup, &[
        "Take this import out, and use a normal link, for example: `<a href=\"/blog\">Blog</a>`.",
    ]),
    package(&["next/head"], Pages, &[
        "Take this import out, and set the title in a `head` block, for example: `head { title: \"Home\" }`.",
    ]),
    top(&["\"use client\""], NOT_NEEDED, Server, &[
        "Take it out. Laros works out by itself what has to run in the browser.",
    ]).swap(""),
    top(&["\"use server\""], NOT_NEEDED, Server, &[
        "Put the function in a file whose name ends in `.server.lr`, and write `@public expose` in front of it, for example: `@public expose function void save() { … }`. Then every browser can call it.",
        "If only some people may call it, write `requires` instead of `@public`, for example: `expose function void save() requires Viewer { … }`.",
    ]),
    top(&["\"use strict\""], NOT_NEEDED, Javascript, &[
        "Take it out. Laros is always strict.",
    ]).swap(""),
    top(&["<script>"], "You don't need a `<script>` in Laros", Components, &[
        "Put the code and the tags together in a component, for example: `component Counter() { … }`.",
    ]),
];
