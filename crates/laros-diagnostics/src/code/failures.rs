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
            R002 {
                meaning: "`?` behind a call that can't fail, like `withTax(price)?`",
                severity: Error,
                explain: "A `?` shows where a function may end early, because a call in there failed. A function that only works something out always gives its value: `function number withTax(number price) { return price * 1.19 }`. So a `?` behind its call would promise something that never happens, and whoever reads the code would look for a failure that isn't there. Write the call without it: `number all = withTax(price)`. If the function reads from the database one day, Laros tells you at each of its calls that a `?` is needed.",
            }
            R003 {
                meaning: "arm for `Failed` that shows nothing, so a failure goes unseen",
                severity: Warning,
                lint: "failedArmDoesNothing",
                explain: "With `Failed => nothing`, the person waits for something that never comes, and nothing tells them why. Show what went wrong, offer to try again, or pass the failure on with `raise`, so the part's fallback shows. An arm that says it for several states, like `Pending | Failed => nothing`, has no warning: it says that the whole part is optional. If nothing is what you mean for a failure too, say why with `@allow(failedArmDoesNothing, \"your reason\")`.",
            }
            R004 {
                meaning: "`raise` of a save that could just be tried again, after the network or a server gave up",
                severity: Warning,
                lint: "failedArmRaisesGaveUp",
                explain: "`GaveUp` is what a save gets when the network is gone or the server takes too long. A `raise` puts the fallback in place of what the person had, with all they typed. A button that calls `retry()` sends the same save again, so nothing happens twice. The warning is only for an action or a form over an `expose` function without a `Password` in its input, since only that can be sent again. If the fallback is what you want, say why with `@allow(failedArmRaisesGaveUp, \"your reason\")`.",
            }
            R005 {
                meaning: "`run` with the failed input again, where `retry` was meant",
                severity: Warning,
                lint: "runInFailedArm",
                explain: "`action.run(f.input)` starts a new save. If the first one did arrive and only its answer got lost, it happens twice. `action.retry()` sends the failed save again as the same one, so the server answers with the first result. If a new save is what you want, say why with `@allow(runInFailedArm, \"your reason\")`.",
            }
        }
    };
}
