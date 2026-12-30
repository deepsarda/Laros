//! What stands behind a `.`.

messages! {
    T014 {
        InsideJsValue {
            holes: [name],
            text: "Laros doesn't know what's in a `JsValue`, so it can't read `«name»` from it",
            help: [
                "Hold it as a type of yours first, for example: `Order order = answer`.",
                "If it can be several things, test it: `if (answer is string) { ... }`.",
            ],
        }
        NoSuchMember {
            holes: [ty, name],
            text: "`«ty»` has no member called `«name»`",
            help: ["Check the spelling of `«name»` and the type of the value before the `.`."],
        }
        Near {
            holes: [ty, name, near],
            text: "`«ty»` has no member called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        // `todo.id`, where nothing is called `todo`.
        OnFunction {
            holes: [function, name],
            text: "`«function»` is one of Laros's own functions, so it has no `«name»`",
            help: [
                "To use a variable of yours, write the name that you gave it. None is called `«function»` here.",
                "To get one from outside, write it in the parentheses of the function or the component, for example: `(Order «function»)`.",
                "To go through a list, name it in the loop, for example: `(Order «function» of orders)`.",
            ],
        }
        NullableTarget {
            holes: [inner, name],
            text: "This is a `«inner»?`, so it may be `null`, and then it has no `«name»` to change",
            help: [
                "Test it first, for example: `if (user != null) { user.age = 1 }`.",
                "State stays nullable inside a function, so copy it there, for example: `User? now = user`, then `if (now != null) { user = now.with(age: 1) }`.",
            ],
        }
        NullableReceiver {
            holes: [inner, name],
            text: "This is a `«inner»?`, so it may be `null` before `.«name»`",
            help: ["Use `?.«name»`, or check `!= null` first."],
        }
        ForeignMember {
            holes: [owner, foreign, member],
            text: "`«owner»` has no `«foreign»`; in Laros it's called `«member»`",
            help: ["Write `.«member»` instead of `.«foreign»`."],
        }
        ForeignOnType {
            holes: [owner, foreign, member],
            text: "`«owner»` has no `«foreign»`; in Laros it's called `«owner».«member»`",
            help: ["Write the name of the type in front of the `.`, and not a value: `«owner».«member»( … )`."],
        }
        ForeignGuidance {
            holes: [owner, foreign, guidance],
            text: "`«owner»` has no `«foreign»`",
            help: ["«guidance»."],
        }
        ForeignEither {
            holes: [owner, foreign, first, second],
            text: "`«owner»` has no `«foreign»`",
            help: ["«first».", "«second»."],
        }
        // `names.slice(0, 2)` and `title.substring(1)`.
        ForeignParts {
            holes: [owner, foreign],
            text: "`«owner»` has no `«foreign»`; in Laros, each part has a name of its own",
            help: [
                "To get the first two, write `.take(2)`.",
                "To leave out the first one, write `.skip(1)`.",
                "To get some from the middle, use both, for example: `.skip(2).take(3)`.",
                "To count from the end, write `.takeLast(2)`, or `.skipLast(1)` to leave out the last one.",
            ],
        }
        UseSomeNull {
            holes: [],
            text: "Laros uses `null` instead of `Some`/`None` for missing values",
            help: ["Write the value directly for a present value, or `null` when it is missing."],
        }
        ListSumCurrency {
            holes: [],
            text: "Can't sum a `List<Money<Currency>>` directly because the currencies may differ",
            help: ["Use `.sumIn(Currency)` or sum a list of one known currency like `List<Money<Inr>>`."],
        }
        ShadowedStdModule {
            holes: [name],
            text: "`«name»` is a local value here, shadowing the built-in `«name»` module",
            help: ["Rename the local variable so `«name»` refers to the built-in module."],
        }
        // `who.permissions`, where an `Admin` has some and a `User` doesn't.
        FieldNotInEachCase {
            holes: [r#type, name, none, value, case],
            text: "`«name»` isn't in every case of `«type»`: `«none»` has none",
            help: ["Find out which one it is first, for example: `if («value» is «case») { … }`."],
        }
        // `who.note`, which is a `string` in one case and a `number` in another.
        FieldOfTwoTypes {
            holes: [r#type, name, first, case, second, other, value],
            text: "`«name»` has more than one type in `«type»`: `«first»` in `«case»` and `«second»` in `«other»`",
            help: ["Find out which one it is first, for example: `if («value» is «case») { … }`."],
        }
        // A method of the cases, like `who.label()`.
        FieldNotOnUnion {
            holes: [r#type, name],
            text: "A `«type»` can be one of several things, so it has no `«name»` of its own",
            help: [
                "Find out which one it is first, with `is` or `match`.",
                "If the union is yours, you can also give it a method that has an answer for each of them, in an `impl`.",
            ],
        }
        // `save(id)?.ok`, where a package gives a `{ ok: true; id: string } | { ok: false; error: string }`.
        FieldNotOnNameless {
            holes: [r#type, name],
            text: "A `«type»` can be one of several things, so it has no `«name»` of its own",
            help: [
                "Make it a record of yours with the fields of all of them, for example: `record Saved { boolean ok; string? id; string? error }`.",
                "Or give each of them a name in the binding file, for example: `export type Saved = { ok: true; id: string }`. Then a `match` can tell them apart.",
            ],
        }
        // `photo.value` behind `photo is Done`, where `photo` is an `Async`.
        FieldNotOnLive {
            holes: [r#type, name],
            text: "A `«type»` can be `Pending`, `Done` or `Failed`, so it has no `«name»` of its own",
            help: ["Use a `match` to get what's in it, with the case `Done(value)`. An `is` only tells you which case it is."],
        }
        NoSuchCase {
            holes: [r#type, name, cases],
            text: "`«type»` has no case called `«name»`",
            help: ["It has «cases»."],
        }
    }
}
