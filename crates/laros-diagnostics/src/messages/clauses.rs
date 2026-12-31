//! Who may call a function, the clauses `requires` and `uses`, the values they name, and what an app has only once.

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
    S209 {
        ClauseNotHere {
            holes: [clause],
            text: "A `db/` function and a helper can't write `«clause»`",
            help: ["Take the value as a parameter, and pass it from the exposed function."],
        }
    }
    T031 {
        NotSaid {
            holes: [function],
            text: "Nothing says who may call `«function»`",
            help: [
                "To let everyone on the internet call it, write `@public` in front of it.",
                "To let in only some people, write `requires` behind its parameters, for example: `requires Viewer`. That lets in everyone who's signed in.",
            ],
        }
        Both {
            holes: [function, value],
            text: "`@public` lets everyone call `«function»`, but `requires «value»` turns some of them away",
            help: ["To let everyone in, take out `requires «value»`.", "To turn some people away, take out `@public`."],
        }
        TakesRequest {
            holes: [function],
            text: "`«function»` can't take a `Request`, because the page that calls it would have to pass one",
            help: [
                "To read a header or the address, write a function with `@provides` that takes the `Request`, and name what it gives behind `requires` or `uses`.",
                "To answer other programs, like a webhook, make it a raw route: write `@get` or `@post` in place of `expose`, and return a `Response`.",
            ],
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
        NeverRefuses {
            holes: [function, value],
            text: "`«function»` requires `«value»`, and its provider can answer `null`, which means there's no `«value»`, not that the caller is turned away",
            help: ["Write `uses «value»?` and decide, or return `Result<«value», Denial>` from the provider."],
        }
        NothingProvides {
            holes: [value],
            text: "No provider gives a `«value»`",
            help: ["In a `.server.lr` file, write a function that gives one, for example: `@provides function «value» find«value»() { … }`."],
        }
        NothingProvidesNorIdentifies {
            holes: [value, session],
            text: "No provider gives a `«value»`",
            help: [
                "If it's who is signed in, write a function in a `.server.lr` file that finds it for the session, for example: `@identity(user: userId) function «value»? current«value»(«session» data) { … }`.",
                "Or write one that gives any other value, for example: `@provides function «value» find«value»() { … }`.",
            ],
        }
        ProvidedInATest {
            holes: [value, viewer],
            text: "No provider gives a `«value»`, so nothing would get this one",
            help: [
                "To sign somebody in, provide a `«viewer»`, for example: `provide «viewer» { … }`.",
                "To provide a `«value»` too, write a function for it in a `.server.lr` file, for example: `@provides function «value» find«value»() { … }`.",
            ],
        }
        ProvidedWithNobody {
            holes: [value],
            text: "No provider gives a `«value»`, so nothing would get this one",
            help: ["Write a function for it in a `.server.lr` file, for example: `@provides function «value» find«value»() { … }`."],
        }
        NotYourOwn {
            holes: [value, function],
            text: "A `«value»` can't be provided, because it isn't a type of your own",
            help: ["Put it into a record, and provide that, for example: `record Visitor { «value» «function» }`."],
        }
        ProviderTakesTheRequest {
            holes: [function],
            text: "`@provides` hands `«function»` the `Request` at most, so nothing would fill this parameter",
            help: [
                "To read a header or the address, take the `Request` alone: `«function»(Request req)`.",
                "To use what another provider gives, name it behind `requires` or `uses`, for example: `«function»() requires Viewer`.",
            ],
        }
        VisitorRead {
            holes: [place, value],
            text: "A «place» can't read `«value»`",
            help: ["Read it in a server function, like `getMe()`, and show what that returns."],
        }
        MayBeMissing {
            holes: [value, requires],
            text: "There may be no `«value»` here, and `uses «value»` says there always is",
            help: [
                "Write `uses «value»?`, and say what happens without one.",
                "Or turn those callers away with `«requires»`.",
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
        OnlyWhereItsShown {
            holes: [value],
            text: "Only a page, a layout or a component has a `«value»`",
            help: ["Read `«value»` there, and pass what's needed here as a parameter."],
        }
        ClauseMissing {
            holes: [value, uses],
            text: "This reads `«value»`, and nothing says that it does",
            help: ["Write `«uses»` in front of the `{`."],
        }
        ClauseMissingGate {
            holes: [value, requires, uses],
            text: "This reads `«value»`, and nothing says that it does",
            help: [
                "Write `«requires»` in front of the `{`, to turn away callers without one.",
                "Or write `«uses»`, and say what happens without one.",
            ],
        }
        ClauseMissingMaybe {
            holes: [value, uses],
            text: "This reads `«value»`, and nothing says that it does",
            help: ["Write `«uses»` in front of the `{`, and say what happens without one."],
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
        IdentityTakesAnother {
            holes: [function, session],
            text: "`@identity` hands `«function»` the session's data, and that's a `«session»`",
            help: [
                "Take a `«session»` here.",
                "Or, if the session should hold this instead, change the type that your `session` names.",
            ],
        }
        IdentityHasNoClause {
            holes: [function, clause, value, viewer],
            text: "`«function»` is the `@identity` provider, so it can't have a `«clause»`: it depends on the session alone",
            help: ["Read `«value»` in a provider that has `requires «viewer»`."],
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
    // `place` is where the first one stands, and the error is at the second.
    T046 {
        Session {
            holes: [place],
            text: "There's already a `session` in `«place»`, and an app has at most one",
            help: ["Take one of the two out."],
        }
        Identity {
            holes: [function, other, place],
            text: "`«function»` and `«other»` in `«place»` are both marked `@identity`, and an app has at most one",
            help: ["Mark one of them `@provides` instead, and let it require the other's value."],
        }
        Provider {
            holes: [function, other, place, value],
            text: "`«function»` and `«other»` in `«place»` both provide a `«value»`, and a type has only one provider",
            help: [
                "If they do the same, take one of them out.",
                "If they don't, give one of them a type of its own.",
            ],
        }
        Tag {
            holes: [name, place],
            text: "There's already a tag called `«name»` in `«place»`, and an app has only one of each name",
            help: [
                "If it's the same one, take this one out, and import the other where you need it.",
                "If it isn't, give this one another name.",
            ],
        }
    }
}
