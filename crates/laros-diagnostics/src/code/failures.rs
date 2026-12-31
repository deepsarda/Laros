//! The code table's R rows — Failures: calls that can fail, `?` and `match`.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through.

macro_rules! failure_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            R001 {
                meaning: "call that can fail, without a `?` or a `match`, like `db.todos.all()`",
                severity: Error,
                explain: "A database or another service can be down, or take too long. So a call that needs one can fail, however right its code is, and so can each function that hands such a failure on. The `?` shows where that happens: `List<Todo> todos = db.todos.all()?`. If the call fails, the function ends there, and its caller gets the failure. A page gets it in the `Failed` of its `match`. One `?` is enough for everything that follows the call, and it goes at the end: `db.products.byId(id)?.price?`. The `?.` in there does something else: it skips a value that's `null`. To go on without the call's value, use `match`: `match (db.todos.all()) { List<Todo> all => all; Failed => [] }`.",
            }
        }
    };
}
