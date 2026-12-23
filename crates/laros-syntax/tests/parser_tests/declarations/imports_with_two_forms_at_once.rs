//! "An import has one form, so two of JavaScript's at once are two imports", and `import React, {
//! useState } from "react"` "is one error over the names" (Language specification → Modules →
//! Imports, rule 2). "Every name counts as declared, and `laros fix` writes the two."

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The names as they're written, the text after them, and the two imports.
const TWO_FORMS: [(&str, &str, [&str; 2]); 8] = [
    (
        "React, { useState }",
        "from \"react\"",
        [
            "import React from \"react\"",
            "import { useState } from \"react\"",
        ],
    ),
    (
        "React, { useState, useRef as useBox }",
        "from \"react\"",
        [
            "import React from \"react\"",
            "import { useState, useRef as useBox } from \"react\"",
        ],
    ),
    (
        "React, * as All",
        "from \"react\"",
        [
            "import React from \"react\"",
            "import * as All from \"react\"",
        ],
    ),
    // One pair of quotes in Laros, whichever is written.
    (
        "React, { useState }",
        "from 'react'",
        [
            "import React from \"react\"",
            "import { useState } from \"react\"",
        ],
    ),
    (
        "React,\n  { useState }",
        "from \"react\"",
        [
            "import React from \"react\"",
            "import { useState } from \"react\"",
        ],
    ),
    // "What the advice already writes is no error of its own": it has no `type`.
    (
        "React, { type ReactNode, useState }",
        "from \"react\"",
        [
            "import React from \"react\"",
            "import { ReactNode, useState } from \"react\"",
        ],
    ),
    (
        "app, { b }",
        "from \"./b\"",
        ["import app from \"./b\"", "import { b } from \"./b\""],
    ),
    (
        "chart, { \"$t\" as t }",
        "from \"chart.js\"",
        [
            "import chart from \"chart.js\"",
            "import { \"$t\" as t } from \"chart.js\"",
        ],
    ),
];

/// Comments in the names, and the names over lines: "the `Edit`, safe or not, is what `laros fix`
/// applies", and it keeps both as they were.
const KEPT_BY_THE_FIX: [(&str, &str, &str); 2] = [
    (
        "React, {\n  useState, <!-- a -->\n  useRef,\n}",
        "import { useState, useRef } from \"react\"",
        "import {\n  useState, <!-- a -->\n  useRef,\n} from \"react\"",
    ),
    (
        "React, {\n  useState }",
        "import { useState } from \"react\"",
        "import {\n  useState } from \"react\"",
    ),
];

const PLACES: [(Entry, &str); 4] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "§;\nnumber n = 1\n"),
    (
        Entry::File,
        "import { a } from \"./a\"\n§\n\nnumber n = 1\n",
    ),
    (Entry::File, "§\nimport { a } from \"./a\"\nnumber n = 1\n"),
];

/// The error over `names`, which `from` and a path stand behind. `laros fix` writes both imports in
/// place of what comes after `import`.
fn two_imports(start: usize, names: &str, from: &str, [first, second]: [&str; 2]) -> Diag {
    let end = start + names.len();
    let names_of_the_first = first.trim_start_matches("import ");
    diag(
        Code::S181,
        start..end,
        names,
        "an import has one form, and this has two at once",
        &format!("Write two imports: `{first}` and `{second}`."),
    )
    .safe_over(
        start..end + 1 + from.len(),
        &format!("{names_of_the_first}\n{second}"),
    )
}

/// The names in any order would be one list in braces, so that's what the tree is compared with.
#[test]
fn two_forms_at_once_are_one_error_over_the_names_that_writes_two_imports() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (names, from, imports) in TWO_FORMS {
            let written = format!("import {names} {from}");
            wrong.extend(differs(place, &written, imports[1], |start| {
                two_imports(start + "import ".len(), names, from, imports)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TWO_FORMS.len());
}

#[test]
fn the_advice_is_on_one_line_and_the_fix_keeps_the_lines_and_the_comments() {
    let first = "import React from \"react\"";
    let from = "from \"react\"";
    let mut wrong = Vec::new();
    for place in PLACES {
        for (names, second, written) in KEPT_BY_THE_FIX {
            let whole = format!("import {names} {from}");
            wrong.extend(differs(place, &whole, second, |start| {
                let start = start + "import ".len();
                Diag {
                    safe: Some(format!("React from \"react\"\n{written}")),
                    ..two_imports(start, names, from, [first, second])
                }
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * KEPT_BY_THE_FIX.len());
}

/// The advice is to be pasted, so both of its imports have to be ones that Laros reads.
#[test]
fn the_two_imports_that_are_advised_are_valid() {
    for (_, _, [first, second]) in TWO_FORMS {
        let input = format!("{first}\n{second}\nnumber n = 1\n");
        assert_eq!(check(Entry::File, &input).diags, [], "{input}");
    }
}

/// "What the advice already writes is no error of its own", and it leaves `type` out, so the error
/// covers that as well.
#[test]
fn a_type_word_before_two_forms_is_part_of_the_one_error() {
    let input = "import type React, { FC } from \"react\"\nnumber n = 1\n";
    let names = "type React, { FC }";
    let imports = [
        "import React from \"react\"",
        "import { FC } from \"react\"",
    ];
    let start = at(input, names, 0).start;
    assert_eq!(
        check(Entry::File, input).diags,
        [two_imports(start, names, "from \"react\"", imports)]
    );
}

#[test]
fn the_trees_of_imports_with_two_forms_at_once() {
    let input = concat!(
        "import React, { useState, useRef as useBox } from \"react\"\n",
        "import chart, * as charts from 'chart.js'\n",
        "number n = 1\n",
    );
    let error = |names, from, imports| two_imports(at(input, names, 0).start, names, from, imports);
    assert_parse(
        "imports_with_two_forms_at_once",
        Entry::File,
        input,
        &[
            error(
                "React, { useState, useRef as useBox }",
                "from \"react\"",
                [
                    "import React from \"react\"",
                    "import { useState, useRef as useBox } from \"react\"",
                ],
            ),
            error(
                "chart, * as charts",
                "from 'chart.js'",
                [
                    "import chart from \"chart.js\"",
                    "import * as charts from \"chart.js\"",
                ],
            ),
        ],
    );
}
