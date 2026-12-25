//! `const fs = require("fs")` "gets the `import`", as one error at its word (API reference →
//! 3.10 JavaScript globals and what replaces them, under the names people bring along from React).
//! A module of Node's has its `node:` in the advice, a package's own export comes in by its name,
//! and a file of the project whole.

use laros_diagnostics::{NoteId, messages::S156};

use crate::around::{assert_none, differs};
use crate::table_rows::strings_in;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What's written after the word, and the import.
const REQUIRES: [(&str, &str); 10] = [
    ("fs = require(\"fs\")", "import * as fs from \"node:fs\""),
    ("fs = require('fs')", "import * as fs from \"node:fs\""),
    (
        "path = require(\"path\")",
        "import * as path from \"node:path\"",
    ),
    (
        "fs = require(\"node:fs\")",
        "import * as fs from \"node:fs\"",
    ),
    (
        "fs = require(\"fs/promises\")",
        "import * as fs from \"node:fs/promises\"",
    ),
    (
        "{ join } = require(\"path\")",
        "import { join } from \"node:path\"",
    ),
    (
        "{ a: b, c } = require(\"x\")",
        "import { a as b, c } from \"x\"",
    ),
    (
        "chart = require(\"chart.js\")",
        "import chart from \"chart.js\"",
    ),
    ("lib = require(\"./lib\")", "import * as lib from \"./lib\""),
    (
        "lib = require(\"../a/lib\")",
        "import * as lib from \"../a/lib\"",
    ),
];

const WORDS: [&str; 3] = ["const", "let", "var"];

const PLACES: [(Entry, &str); 5] = [
    (Entry::File, "§\nnumber n = 1\n"),
    (Entry::File, "number n = 1\n§\nrecord R { string s }\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "§;\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
];

fn no_word(start: usize, word: &str, import: &str) -> Diag {
    diag(
        S156 {
            word,
            fix: NoteId::WriteAtTheTop.with([import]),
        },
        start..start + word.len(),
        word,
    )
}

#[test]
fn a_required_module_is_one_error_that_writes_its_import() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in WORDS {
            for (written, import) in REQUIRES {
                let text = format!("{word} {written}");
                wrong.extend(differs(place, &text, "number a = 1", |start| {
                    no_word(start, word, import)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len() * REQUIRES.len());
}

/// Node's own modules: its `module.builtinModules`, but for the parts of one, like `fs/promises`, and
/// its private ones, which start with a `_`.
const OF_NODE: [&str; 42] = [
    "assert",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "domain",
    "events",
    "fs",
    "http",
    "http2",
    "https",
    "inspector",
    "module",
    "net",
    "os",
    "path",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "repl",
    "stream",
    "string_decoder",
    "sys",
    "timers",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
];

/// "Node modules, like `node:fs`" (Language specification → Modules → Platform APIs, rule 1).
#[test]
fn every_module_of_nodes_is_advised_with_its_node() {
    let mut wrong = Vec::new();
    for name in OF_NODE {
        for (written, import) in [
            (
                format!("m = require(\"{name}\")"),
                format!("import * as m from \"node:{name}\""),
            ),
            (
                format!("m = require(\"node:{name}\")"),
                format!("import * as m from \"node:{name}\""),
            ),
            (
                format!("{{ a, b: c }} = require('{name}/x')"),
                format!("import {{ a, b as c }} from \"node:{name}/x\""),
            ),
        ] {
            let text = format!("const {written}");
            wrong.extend(differs(PLACES[1], &text, "number a = 1", |start| {
                no_word(start, "const", &import)
            }));
        }
    }
    assert_none(&wrong, 3 * OF_NODE.len());
}

#[test]
fn every_module_that_the_parser_knows_as_nodes_is_one() {
    let source = include_str!("../../../src/parser/stmt/foreign_call/require.rs");
    assert_eq!(strings_in(source, "is_of_node"), OF_NODE);
}

/// A name alone is a package's, also where Node has a module that only its `node:` calls, as it has
/// `node:sqlite`.
#[test]
fn a_package_named_like_a_module_of_nodes_is_advised_by_its_own_name() {
    let mut wrong = Vec::new();
    let packages = [
        "sqlite",
        "sea",
        "test",
        "fs-extra",
        "path-to-regexp",
        "os-locale",
        "url-join",
        "crypto-js",
        "events-to-array",
        "streams",
        "fss",
        "@scope/fs",
        "@scope/path/x",
    ];
    for name in packages {
        let text = format!("const m = require(\"{name}\")");
        wrong.extend(differs(PLACES[1], &text, "number a = 1", |start| {
            no_word(start, "const", &format!("import m from \"{name}\""))
        }));
    }
    assert_none(&wrong, packages.len());
}

/// The advice is to be pasted, so it has to be an import that Laros reads.
#[test]
fn every_import_that_is_advised_is_valid() {
    for (_, import) in REQUIRES {
        let input = format!("{import}\nnumber n = 1\n");
        assert_eq!(check(Entry::File, &input).diags, [], "{input}");
    }
}

/// What's done with the module right there doesn't fit in an import, so nothing is made up.
#[test]
fn a_required_module_that_is_used_at_once_is_one_error_at_require() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for written in [
            "app = require(\"express\")()",
            "read = require(\"fs\").readFileSync",
        ] {
            let text = format!("const {written}");
            wrong.extend(differs(place, &text, "number a = 1", |start| {
                let start = start + text.find("require").expect("the call");
                diag(
                    S156 {
                        word: "require",
                        fix: NoteId::UseInstead.with([NoteId::UseAnImport]),
                    },
                    start..start + "require".len(),
                    "require",
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * 2);
}

#[test]
fn the_trees_of_required_modules() {
    let input = concat!(
        "const fs = require(\"fs\")\n",
        "const { join, resolve: full } = require('path');\n",
        "\n",
        "function void f() {\n",
        "  const chart = require(\"chart.js\")\n",
        "  g(chart)\n",
        "}\n",
    );
    let word = |nth, import| no_word(at(input, "const", nth).start, "const", import);
    assert_parse(
        "modules_brought_in_with_require",
        Entry::File,
        input,
        &[
            word(0, "import * as fs from \"node:fs\""),
            word(1, "import { join, resolve as full } from \"node:path\""),
            word(2, "import chart from \"chart.js\""),
        ],
    );
}
