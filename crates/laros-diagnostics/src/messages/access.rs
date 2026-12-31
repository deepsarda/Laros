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
                "Or write `requires «value»` in place of `uses «value»?`, and take out `@public`.",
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
            help: ["Put what `«callee»` does into a function without a limit, and call that here."],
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
    A004 {
        Sent {
            holes: [value, asks, own, function, ty],
            text: "`«value»` is what the caller sent, so it may be somebody else's, and `«asks»` needs the caller's own",
            help: [
                "Use `«own»` in its place.",
                "Or compare them first: `if («value» == «own») { … }`.",
                "If `«function»` may act for other people, write `@actsFor(«ty»)` on it.",
            ],
        }
        SentToAnyone {
            holes: [value, asks, requires, own, function, ty],
            text: "`«value»` is what the caller sent, so it may be somebody else's, and `«asks»` needs the caller's own",
            help: [
                "Write `«requires»`, and use `«own»` in its place.",
                "Or compare them first: `if («value» == «own») { … }`.",
                "If `«function»` may act for other people, write `@actsFor(«ty»)` on it.",
            ],
        }
        Plain {
            holes: [value, asks, function, ty, takes],
            text: "`«value»` is a plain `«ty»`, so it may be anybody's, and `«asks»` needs the caller's own",
            help: ["Take an `Owned<«takes»>` in `«function»`, so that whoever calls it has to pass the caller's own."],
        }
        Unproven {
            holes: [value, asks, own, ty],
            text: "Nothing says that this `«ty»` belongs to the caller, and `«asks»` needs the caller's own",
            help: ["Use `«own»` in its place, or compare them first: `if («value» == «own») { … }`."],
        }
        Nobody {
            holes: [value, asks, requires, own, ty],
            text: "Nothing says that this `«ty»` belongs to the caller, and `«asks»` needs the caller's own",
            help: [
                "Write `«requires»`, and use `«own»` in its place, or compare them first: `if («value» == «own») { … }`.",
                "If nobody is signed in here, say why it's theirs: `«value».asOwner(\"the order names its customer\")`.",
            ],
        }
        Alone {
            holes: [value, asks, ty],
            text: "Nothing says that this `«ty»` belongs to the caller, and `«asks»` needs the caller's own",
            help: ["If nobody is signed in here, say why it's theirs: `«value».asOwner(\"the order names its customer\")`."],
        }
        Outside {
            holes: [function, plain, ty, own],
            text: "A browser calls `«function»`, so it can't take or return an `Owned`",
            help: [
                "Write `«plain»` here.",
                "What the caller sends becomes their own when you compare it with `«own»`, or with `@actsFor(«ty»)` on `«function»`.",
            ],
        }
    }
}
