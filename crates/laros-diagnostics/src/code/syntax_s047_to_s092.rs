//! The code table's S rows from S047 on — Syntax: lexical, parser and structural validation
//! errors. A new S row goes at the end of this file.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s047_to_s092 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S048 {
                meaning: "unit that Laros doesn't have, or one in the wrong letter case (`5min`, `2TB`, `10KB`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "The units are `ms`, `s`, `m`, `h` and `d` for a length of time, `B`, `kB`, `MB` and `GB` for a size, and `pct` for a percentage. Each is written right after its number, in exactly these letters. A week is `7d`.",
            }
            S051 {
                meaning: "decimal number that starts with a `0`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A decimal number starts with a digit other than `0`, unless it's `0` itself or a number like `0.5`. Older JavaScript reads `010` as 8, so Laros takes neither meaning. A phone number or a postcode is a text: as a number it would lose its zeros.",
            }
            S060 {
                meaning: "unquoted CSS `url(…)` holding a space, a quote or a `(`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "An unquoted CSS `url(…)` can't hold a space, a quote or a `(`: an address with one goes in quotes.",
            }
            S061 {
                meaning: "closing tag with no element of its name open, or with no name and nothing for it to close",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A closing tag closes the element of its name open around it, and here none is.",
            }
            S062 {
                meaning: "`@{ }` in code, outside markup",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "`@{ }` switches from markup to code, and here there's no markup to switch from.",
            }
            S064 {
                meaning: "lines of a `\"\"\"` string indented one with tabs, another with spaces",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "The indentation a multi-line `\"\"\"` string's lines share is removed, and a tab never matches spaces.",
            }
            S065 {
                meaning: "value, type or name missing after a sign or a word, or between parentheses, braces or quotes",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A sign like `+`, `=` or `:` has something after it, and so have words like `return` and `is`. The parentheses of an `if`, a `while` and a `match` hold something too, and so does an `@{ }`.",
            }
            S067 {
                meaning: "two statements, declarations or arms on one line with nothing between them, or with a `,`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A line break or a `;` ends a statement, so two on one line need a `;` between them. A `,` stands between the items of a list or of a call.",
            }
            S068 {
                meaning: "`...` placeholder in a file",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "`...` stands for code left out only in the examples of the documentation: in a file, `todo()` marks code still to write.",
            }
            S071 {
                meaning: "comma in a `match`: between its arms, or between the patterns of one",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "Each case of a `match` stands on a line of its own, or has a `;` behind it on the same line, so there's no comma between two of them. Several cases that do the same have a `|` between them: `Pro | Team => \"paid\"`.",
            }
            S072 {
                meaning: "code at the top of a file that isn't a declaration or a setup statement",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "The top of a file is where things are made: functions, components, types and variables that never change. Nothing runs there but a setup statement, a line that sets up a package for the browser, like `Chart.register(BarController)`. It starts with a name that an import from the package brings in, and stands in the file of a component, a page, a layout or a store, or in one that ends in `.client.lr` or `.worker.lr`.",
            }
            S073 {
                meaning: "comparison at the start of a statement read as type arguments",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A statement that starts with a name and a `<` declares a value of a generic type, so a comparison can't start one.",
            }
            S075 {
                meaning: "`else` that follows no `if` block, or a second one behind the last",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "An `else` continues the `if` or the `@if` whose block it directly follows, and has no `@`. The one with no test is the last.",
            }
            S078 {
                meaning: "token that can't stand among a tag's attributes",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A start tag holds its name, then attributes, then `>` or `/>`.",
            }
            S082 {
                meaning: "element never closed",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "An element that isn't void closes with its closing tag, or with `/>`.",
            }
            S083 {
                meaning: "element still open where the closing tag of one around it stands",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "An element closes inside the element around it, before that element's closing tag.",
            }
            S085 {
                meaning: "value declaration with no starting value, of a type with no example value",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "Every value declaration except a `url mut` field with a nullable type has an explicit starting value.",
            }
            S094 {
                meaning: "`if` with no `else`, or a `for`, where a value goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "An `if` used as a value needs an `else`, so that there's a value either way. That's the same behind the arrow of a case, where the `match` is a value. A `for` never gives a value. To show something only sometimes, use `@if`. To do something only sometimes, write the `if` as a statement, and put it in braces behind the arrow of a lambda.",
            }
            S095 {
                meaning: "keyword of the language written where a name goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A keyword, like `if`, `match` or `number`, means one thing wherever it stands, so it can't name a value, a parameter, a field or a declaration.",
            }
            S097 {
                meaning: "line of a `head` block that's neither a field nor a `meta(…)` or `link(…)` line",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A `head` block holds fields, like `title: post.title`, and lines that call `meta(…)` or `link(…)` by name. Every field and line is in API reference → 13.2 The head and the document.",
            }
        }
    };
}
