//! The code table's S rows S160 to S169 — Syntax: strings that hold plain text alone.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s160_to_s169 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S160 {
                meaning: "`@{ }` in an import's path, an exported name or a test's name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "You can't insert a value into {0}, because Laros reads it before any of your code runs",
                fix: "Write it out in full, for example: `{1}`.",
                explain: "The compiler reads an import's path to find the file, an exported name to find what's imported, and a test's name to list the tests and pick some. It does so before any code runs, so none of the three can hold a value that code works out. An `@{` that belongs to the text is written `\\@{`.",
            }
        }
    };
}
