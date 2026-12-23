//! The code table's S rows S180 to S189 — Syntax: what a body can't hold.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s180_to_s189 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S180 {
                meaning: "`return` in the body of a component, a page or a layout, like `component Card() { return <p>…</p> }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}'s body has no `return`: its markup stands in it",
                fix: "{1}",
                explain: "The body of a component, a page or a layout shows the markup that stands in it, in the order it's written, as in `component Card(string title) { <p>@{title}</p> }`. So it returns nothing, and neither does an `if`, a `for` or an arm of a `match` in it. Where there's nothing to show in some case, the markup goes in an `if`, which needs no `else`. A function, a lambda and a handler inside the body return their values as anywhere.",
            }
        }
    };
}
