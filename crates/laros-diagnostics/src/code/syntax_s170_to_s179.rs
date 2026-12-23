//! The code table's S rows S170 to S179 — Syntax: expressions, patterns and literals, continued.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s170_to_s179 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S170 {
                meaning: "pattern after `is`, like `shape is Circle(r)`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a pattern can't follow `is`",
                fix: "To look inside a case, use `match`. To compare with a whole value, use `==`.",
                explain: "On the right of `is` goes a type, or a union's case without its fields: `plan is Free`. It answers yes or no, and names nothing inside the value. An arm of a `match` does both: `Circle(r) => r * 2`.",
            }
            S171 {
                meaning: "blank between a number and its unit (`5 s`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a unit touches its number, and `{0}` has a blank between them",
                fix: "Write `{1}`.",
                explain: "A duration, a size and a percentage are one word each: `300ms`, `1kB`, `50pct`. After a blank, a unit's letters are an ordinary name.",
            }
        }
    };
}
