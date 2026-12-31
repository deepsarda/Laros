//! Access diagnostics (area `A`): what a function needs of whoever calls it.

messages! {
    A001 {
        Function {
            holes: [function, callee, value, requires, uses],
            text: "`«callee»` requires `«value»`, and `«function»` also runs for callers without one",
            help: [
                "To turn those away, write `«requires»` in front of the `{`.",
                "To make this call only when there is one, write `«uses»` there, and put the call behind `if («value» != null) { … }`.",
            ],
        }
        Public {
            holes: [function, callee, value, requires, uses],
            text: "`«callee»` requires `«value»`, and `«function»` is `@public`, so it also runs for callers without one",
            help: [
                "To turn those away, write `«requires»` in place of `@public`.",
                "To make this call only when there is one, write `«uses»` in front of the `{`, and put the call behind `if («value» != null) { … }`.",
            ],
        }
        Maybe {
            holes: [callee, value],
            text: "`«callee»` requires `«value»`, and there may be no `«value»` here",
            help: [
                "Put the call behind a test, for example: `if («value» != null) { … }`.",
                "To turn callers without one away, write `requires «value»`, and take out `uses «value»?`.",
            ],
        }
        Helper {
            holes: [function, callee, value],
            text: "`«callee»` requires `«value»`, and a helper function like `«function»` can't require anything",
            help: ["Call `«callee»` in the function that calls `«function»`, and pass on what it gives as a parameter."],
        }
        Schedule {
            holes: [function, callee, value],
            text: "`«callee»` requires `«value»`, and `«function»` runs by itself, so there's never one",
            help: ["Put what `«callee»` does into a function without `requires`, and call that here."],
        }
        Limit {
            holes: [function, callee],
            text: "`«callee»` has a limit for each IP address, and `«function»` runs by itself, so there's no address",
            help: [
                "Put what `«callee»` does into a function without a limit, and call that here.",
                "To count all calls together, write `by: Global` at `«callee»`.",
            ],
        }
    }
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
    A003 {
        Provider {
            holes: [function, callee, requires, uses, value],
            text: "`«function»` calls `«callee»`, which knows who is signed in, and a provider only learns that from its own clauses",
            help: [
                "To turn away callers who aren't signed in, write `«requires»` in front of the `{`, and read `«value»` instead.",
                "To let them through, write `«uses»` there.",
            ],
        }
        Identity {
            holes: [function, callee, value, viewer],
            text: "`«function»` says who is signed in, so it depends on the session alone, and `«callee»` reads `«value»`",
            help: ["Call `«callee»` in a provider that has `requires «viewer»`."],
        }
    }
}
