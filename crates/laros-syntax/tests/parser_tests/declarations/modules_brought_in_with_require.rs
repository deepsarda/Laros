//! `const fs = require("fs")` "gets the `import`", as one error at its word (API reference →
//! 3.10 JavaScript globals and what replaces them, under the names people bring along from React).
//! A module of Node's has its `node:` in the advice, a package's own export comes in by its name,
//! and a file of the project whole.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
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
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write `{import}` at the top of the file."),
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
                    Code::S156,
                    start..start + "require".len(),
                    "require",
                    "Laros has no `require`",
                    "Use an `import` at the top of the file.",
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
