//! The clauses `requires` and `uses`, and the values they name.

messages! {
    S207 {
        RequiresOnAComponent {
            holes: [value],
            text: "A component can't require anything",
            help: [
                "Put `requires «value»` on the page that shows it.",
                "To show something about the visitor, get it from a server function.",
            ],
        }
        RequiresMaybe {
            holes: [value],
            text: "`requires «value»?` turns nobody away, because the `?` lets everyone in",
            help: ["Write `uses «value»?` instead.", "To turn people away, take out the `?`."],
            quick_fix: 0 => "writes `uses`",
        }
        RequiresMaybeOnAPage {
            holes: [value],
            text: "`requires «value»?` turns nobody away, because the `?` lets everyone in",
            help: ["To turn people away, take out the `?`."],
        }
    }
    T033 {
        VisitorOnAPage {
            holes: [place, value],
            text: "A «place» can't use `«value»`, because that's who is signed in",
            help: [
                "To let in only people who are signed in, write `requires «value»`.",
                "To show something about them, get it from a server function, for example: `getMe()`.",
            ],
        }
        VisitorOnAComponent {
            holes: [value],
            text: "A component can't use `«value»`, because that's who is signed in",
            help: ["To show something about them, get it from a server function, for example: `getMe()`."],
        }
        VisitorRead {
            holes: [place, value],
            text: "A «place» can't read `«value»`",
            help: ["Read it in a server function, like `getMe()`, and show what that returns."],
        }
        MayBeMissing {
            holes: [value],
            text: "There may be no `«value»` here, and `uses «value»` says there always is",
            help: [
                "Write `uses «value»?`, and say what happens without one.",
                "Or turn those callers away with `requires «value»`.",
            ],
        }
        MayBeMissingNoGate {
            holes: [value],
            text: "There may be no `«value»` here, and `uses «value»` says there always is",
            help: ["Write `uses «value»?`, and say what happens without one."],
        }
        AlwaysThere {
            holes: [value],
            text: "There's always a `«value»`, so the `?` doesn't fit here",
            help: ["Write `uses «value»`."],
        }
        ClauseMissing {
            holes: [value],
            text: "This reads `«value»`, and nothing says that it does",
            help: ["Write `uses «value»` in front of the `{`."],
        }
        ClauseMissingGate {
            holes: [value],
            text: "This reads `«value»`, and nothing says that it does",
            help: [
                "Write `requires «value»` in front of the `{`, to turn away callers without one.",
                "Or write `uses «value»?`, and say what happens without one.",
            ],
        }
        ClauseMissingMaybe {
            holes: [value],
            text: "This reads `«value»`, and nothing says that it does",
            help: ["Write `uses «value»?` in front of the `{`, and say what happens without one."],
        }
        ReadInAHelper {
            holes: [function, value],
            text: "`«function»` reads `«value»`, and a helper function can't have a clause",
            help: ["Read `«value»` in the function that calls this one, and pass what's needed here as a parameter."],
        }
        IdentityTakesTheSession {
            holes: [function],
            text: "`@identity` hands `«function»` the session's data, so it takes one parameter",
            help: ["For example: `«function»(SessionData data)`, with the record that your `session` names."],
        }
        IdentityLetsEverybodyIn {
            holes: [function, returned, value],
            text: "`«function»` can't turn anybody away, since it returns `«returned»`",
            help: [
                "Return `«value»?`, and `null` for somebody who isn't signed in.",
                "To say why, return a `Result<«value», Denial>`.",
            ],
        }
    }
}
