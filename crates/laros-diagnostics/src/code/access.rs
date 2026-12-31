//! The code table's A rows — Access: what a function needs of whoever calls it.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through.

macro_rules! access_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            A001 {
                meaning: "call of a function that only lets in some people, from code that also runs for others",
                severity: Error,
                explain: "A function with `requires Admin` turns everybody else away, and that happens before anything of a request runs, never in the middle of it, maybe after a save. So whoever calls such a function has to be sure that there's an `Admin`: it says `requires Admin` too, or it says `uses Admin?` and makes the call where it has tested that `Admin` isn't `null`. What the provider of `Admin` requires itself, like a `Viewer`, is there as well. A helper function has no clauses, so it takes what it needs as a parameter. And a function with `@schedule` runs without a visitor, so it can only call what requires nobody.",
            }
            A002 {
                meaning: "providers that need each other's value, so none of them can run first",
                severity: Error,
                explain: "What a provider names behind `requires` or `uses` is there before the provider runs, so the providers of those values run first. If `team` requires a `Member`, and `member` requires a `Team`, each of them waits for the other. Mostly one of the two clauses isn't needed. If both providers start from the same thing, like a header of the `Request` or who is signed in, a third provider can read that, and both name it.",
            }
            A003 {
                meaning: "provider that learns who is signed in from a function that it calls",
                severity: Error,
                explain: "Who is signed in decides who may see an answer that's kept, so it has to stand where everybody sees it: in the clauses of the provider. With `requires Viewer` or `uses Viewer?` on `team`, everything that needs a `Team` is kept for each person. If `team` only calls a function that reads `Viewer`, nothing says so. The function with `@identity` can't have clauses at all, since it makes the `Viewer`. So it can't call a function that has some, either.",
            }
            A004 {
                meaning: "value that may be somebody else's, where the caller's own has to be",
                severity: Error,
                explain: "Sending the id of somebody else is the most common way into their data. A tag like `Todos(@owner UserId owner)` says whose data it is, so a function of `db/` that reads or changes it with `@reads(Todos(owner: owner))` only takes an id that belongs to the caller. That's `Viewer.userId`, or an id that was compared with it, as `user` is inside `if (user == Viewer.userId) { … }`. An id out of the database doesn't count, whatever row it's from. A helper function that takes an `Owned<UserId>` hands the question on to whoever calls it. With `@actsFor(UserId)`, a function for admins may take the id of anybody. And where nobody is signed in, as in a webhook, `order.customer.asOwner(\"the order names its customer\")` says why the id is right.",
            }
        }
    };
}
