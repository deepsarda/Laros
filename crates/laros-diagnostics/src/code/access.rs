//! The code table's A rows — Access: what a function needs of whoever calls it.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through.

macro_rules! access_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            A002 {
                meaning: "providers that need each other's value, so none of them can run first",
                severity: Error,
                explain: "What a provider names behind `requires` or `uses` is there before the provider runs, so the providers of those values run first. If `team` requires a `Member`, and `member` requires a `Team`, each of them waits for the other. Mostly one of the two clauses isn't needed. If both providers start from the same thing, like a header of the `Request` or who is signed in, a third provider can read that, and both name it.",
            }
        }
    };
}
