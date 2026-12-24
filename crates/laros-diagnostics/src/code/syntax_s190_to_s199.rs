//! The code table's S rows from S190 to S199.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s190_to_s199 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S190 {
                meaning: "something outside the one block of `app.config.lr` or `tokens.lr`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} stand in one `{1} {{ … }}` block",
                fix: "{2}",
                explain: "`app.config.lr` holds one `config { … }` block, with all the settings in it, and only imports and tests stand beside it. So `export default { target: … }` and `target: Node()` alone are wrong, and `config { target: Node() }` is right. A helper, like a function, goes in a file of its own. In the same way, `tokens.lr` holds one `tokens { … }` block, with its themes beside it.",
            }
        }
    };
}
