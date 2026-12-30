//! Cases: `is` and `match`.

messages! {
    T012 {
        NotTestable {
            holes: [found],
            text: "`is` tests a nullable, a union, or a package class, and this is a `«found»`",
            help: ["Use `==` to compare values instead of `is`."],
        }
        // `save is Done`, where `save` is an `Action` or a `Form`.
        NotItsStatus {
            holes: [found, value],
            text: "`is` tests a nullable, a union, or a package class, and this is a `«found»`",
            help: ["To see how far it is, test its `status`, for example: `«value».status is Done`."],
        }
        NotMember {
            holes: [target, found],
            text: "`«target»` isn't a member or case of `«found»`",
            help: ["Write one of the members or cases declared on `«found»`."],
        }
        NotMemberNear {
            holes: [target, found, near],
            text: "`«target»` isn't a member or case of `«found»`",
            help: ["Did you mean `«near»`?"],
        }
        // `User(it)` on a `User?`.
        TypeOfTheValue {
            holes: [name, example],
            text: "`«name»` is the type of this value, not a case that holds one",
            help: ["Write it without `( )`, for example: `«example» => …`."],
        }
        CaseOfAMember {
            holes: [case, member, found, right],
            text: "`«case»` is a case of `«member»`, not of `«found»` itself",
            help: ["Write `«right»`."],
        }
        // `App(NotFound)`, which holds the record itself, or a `Timeout` that two cases have: `NoteId::Lines`, with a
        // line for each place.
        InsideACase {
            holes: [case, found, ways],
            text: "`«case»` isn't a case of `«found»` itself, only inside one",
            help: ["«ways»"],
        }
        // `Small` for the `"small"` of a package's union, beside a record `Small`.
        NamesTwoThings {
            holes: [case, found, text],
            text: "`«case»` names two things here: a case of `«found»`, and a type of yours",
            help: [
                "For the case, write its text: `«text»`.",
                "If the union has a name, that can go in front instead: `UnionName.«case»`.",
            ],
        }
        // `Circle` for the one of a package's `Circle | Square`, beside a record `Circle`.
        NamesTwoThingsWithoutText {
            holes: [case, found],
            text: "`«case»` names two things here: a case of `«found»`, and a type of yours",
            help: ["For the case, write the name of its union in front: `UnionName.«case»`."],
        }
        ValueOnRight {
            holes: [name],
            text: "`«name»` is a value, not a type or union case",
            help: ["Use `==` to compare against a value, or write a type or union case after `is`."],
        }
    }
    T025 {
        LeftOut {
            holes: [cases, example],
            text: "This `match` has no arm for «cases»",
            help: ["Add an arm for what's missing, for example: `«example» => …`."],
        }
        AlsoCatches {
            holes: [cases, example],
            text: "This arm also catches «cases», which no arm names",
            help: ["Name what it catches, so that a case added later isn't caught by mistake, for example: `«example» => …`."],
        }
        NeverMatches {
            holes: [],
            text: "This arm can never match",
            help: [
                "If an arm above it takes these values first, move this one in front of it.",
                "Otherwise, take it out.",
            ],
        }
        TwoTypes {
            holes: [name, first, second],
            text: "`«name»` would be a `«first»` in one case and a `«second»` in the other",
            help: ["Give each case an arm of its own."],
        }
        TooComplex {
            holes: [],
            text: "This `match` is too complex to check that it covers every case",
            help: ["Split it: match on one part first, then on the rest inside its arms."],
        }
    }
}
