//! Access diagnostics (area `A`): what a function needs of whoever calls it.

messages! {
    A002 {
        Circle {
            holes: [function, needs, value],
            text: "`«function»` needs a `«needs»` first, and there's no `«needs»` without a `«value»`",
            help: [
                "Take one of these clauses out.",
                "If both need the same thing, like a header of the `Request`, give that a provider of its own, and name it in both.",
            ],
        }
        Itself {
            holes: [function, value],
            text: "`«function»` gives the `«value»`, so it can't need one first",
            help: ["Take `«value»` out of the clause."],
        }
    }
}
