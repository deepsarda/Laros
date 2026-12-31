//! Types. Where one stands, and what it's called.

messages! {
    S103 {
        Variable {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Put one in front of the name, for example: `string databaseUrl`. For a key or a password, write `@masked` in front of that, for example: `@masked string stripeKey`."],
        }
        ServerName {
            holes: [name, ours, line],
            text: "In Laros, the variable `«name»` is called `«ours»`",
            help: ["Write its type and that name, for example: `«line»`. Laros finds `«name»` by itself. The value stays out of this file: set it on your server. On your own computer, put it in a file called `.env`."],
        }
        VariableOrParameter {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Put one in front of the name, for example: `string «name»`."],
        }
        Several {
            holes: [names, first],
            text: "«names» don't have a type",
            help: ["Put one in front of each name, for example: `number «first»`."],
        }
        FunctionAndParameters {
            holes: [name],
            text: "`«name»` and what's in its parentheses don't have types yet",
            help: ["Write one in front of each name, for example: `function number add(number a, number b)`. The one in front of `add` is what the function gives back. If that's nothing, write `void`."],
        }
        Function {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: [
                "If it gives something back, write the type of that in front of the name, for example: `function string «name»()`.",
                "If it gives nothing back, write `void` there, for example: `function void «name»()`.",
            ],
        }
        FunctionWithAValue {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: ["Write the type of that in front of the name, for example: `function string «name»()`."],
        }
        FunctionWithNothing {
            holes: [name],
            text: "`«name»` doesn't say what it gives back",
            help: ["That's nothing, so write `void` in front of the name, for example: `function void «name»()`."],
            quick_fix: 0 => "writes `void`",
        }
        Lambda {
            holes: [name],
            text: "`«name»` doesn't have a type",
            help: ["Write it in parentheses with its type in front, for example: `(number price) => price * 2`."],
        }
        KnownType {
            holes: [name, right],
            text: "`«name»` doesn't have a type",
            help: ["Put it in front of the name: `«right»`."],
            quick_fix: 0 => "writes it",
        }
        KnownTypes {
            holes: [names, right],
            text: "«names» don't have a type",
            help: ["Put one in front of each name: `«right»`."],
            quick_fix: 0 => "writes each one",
        }
        KnownTypeInParentheses {
            holes: [name, right],
            text: "`«name»` doesn't have a type",
            help: ["Write it in parentheses with its type in front: `«right»`."],
            quick_fix: 0 => "writes the two and the parentheses",
        }
    }
    S104 {
        Variable {
            holes: [right],
            text: "In Laros, the type comes in front of the name",
            help: ["Swap the two, like this: `«right»`."],
            quick_fix: 0 => "swaps the two and takes out the `:`, and does the same with the others in the same parentheses",
        }
        VariableWithALongerType {
            holes: [],
            text: "In Laros, the type comes in front of the name",
            help: ["Swap the two, for example: `List<string> names`."],
            quick_fix: 0 => "swaps the two, where the type is also a type in Laros",
        }
        Function {
            holes: [],
            text: "In Laros, every type comes in front of its name",
            help: ["Move each one there, for example: `function number add(number a, number b)`. The one in front of `add` is what the function gives back."],
            quick_fix: 0 => "swaps each type with its name, and nothing else; none where one of them isn't a type in Laros, like `number[]`",
        }
        Twice {
            holes: [right],
            text: "The type is written twice here, in front of the name and after it",
            help: ["Keep the one in front: `«right»`."],
            quick_fix: 0 => "takes the second one out",
        }
    }
    T001 {
        TakesNone {
            holes: [name, count],
            text: "`«name»` takes no types in `< >`, and here it has «count»",
            help: ["Take the `< >` out and write just `«name»`."],
        }
        Range {
            holes: [name, expected, found],
            text: "`«name»` takes «expected» in `< >`, and here it has «found»",
            help: ["Write «expected» in `< >` after `«name»`."],
        }
        HigherKinded {
            holes: [name],
            text: "Type parameter `«name»` can't take type arguments in `< >`",
            help: ["Take the `< >` out and write just `«name»`, or name the full type directly."],
        }
        FieldIsAProp {
            holes: [],
            text: "A `Field` can only be passed to a component as a prop. Nothing else can hold one",
            help: [
                "To take a form's field, write it as a prop, for example: `component TextField(Field<string> field)`.",
                "For the value in it, write the value's own type, for example: `string title = form.title`.",
            ],
        }
        OwnedIsAPart {
            holes: [],
            text: "An `Owned` can only be a parameter, a variable or what a function gives back. Nothing else can hold one",
            help: ["Write the type in its `< >` alone, for example: `UserId` for `Owned<UserId>`."],
        }
    }
    T002 {
        AnythingElse {
            holes: [name, kind],
            text: "`«name»` is «kind», not a type",
            help: ["Write a type here instead, such as a `record`, a `union`, a `newtype`, or a built-in type."],
        }
        Interface {
            holes: [name],
            text: "`«name»` is an `interface`, not a type",
            help: ["To take any type that can do it, write a type parameter, for example: `function void show<T>(T value) where T is «name» { … }`."],
        }
        // `OrderError.Expired order`, as with a member of TypeScript's `enum`.
        Case {
            holes: [name, union],
            text: "`«name»` is a case, not a type",
            help: ["Write `«union»`, which is the type of all its cases."],
        }
        // `Money<Currency.Usd>`
        Alone {
            holes: [name, of],
            text: "`«name»` is a type by itself, so nothing goes in front of it",
            help: [
                "Write it alone: `«name»`.",
                "If any member of `«of»` may stand there, write `«of»`.",
            ],
        }
        // `User.Name`, as with TypeScript's `User["name"]`.
        NothingInIt {
            holes: [name, of],
            text: "There's no type called `«name»` in `«of»`",
            help: [
                "Write just `«of»`, which is the whole type.",
                "For the type of a field, write that type itself, for example: `string`.",
            ],
        }
        // `OrderError.Expired x => …`, `Slow x => …`
        CaseInAPattern {
            holes: [case, pattern],
            text: "`«case»` is a case, not a type, so no name goes behind it",
            help: ["Write `«pattern»`."],
        }
    }
    T003 {
        NotAnInterface {
            holes: [name],
            text: "`«name»` isn't an `interface`",
            help: ["Write the name of an `interface` here, like `Comparable`."],
        }
        LiveNotAConstraint {
            holes: [],
            text: "`Live` is built in and can't be written as a constraint or implemented by hand",
            help: ["Use a concrete live type like `Async<T>` or `Stream<T>` instead, or name one of your own interfaces."],
        }
    }
    T004 {
        holes: [interface, r#type, first],
        text: "`«type»` already implements `«interface»`",
        help: ["Move these functions into the first `impl` on line «first»."],
    }
    T005 {
        NotAType {
            holes: [name, kind],
            text: "`«name»` is «kind», so it can't have an `impl`",
            help: ["An `impl` only works on a `record`, a `union`, or a `newtype`."],
        }
        Generic {
            holes: [name],
            text: "`«name»` has type parameters, so it can't have an `impl` in this version",
            help: ["Write a generic function instead, for example: `function boolean isEmpty<T>(«name»<T> value) { … }`."],
        }
    }
    T006 {
        Field {
            holes: [r#type, name],
            text: "`«type»` already has a field called `«name»`, so a method can't use that name",
            help: ["Give the method another name."],
        }
        Method {
            holes: [r#type, name, first],
            text: "`«type»` already has a method called `«name»`",
            help: ["Give one of them another name. The first one is on line «first»."],
        }
        BuiltIn {
            holes: [r#type, name],
            text: "`«name»` is a built-in member of `«type»`, so a method can't use that name",
            help: ["Give the method another name."],
        }
        InInterface {
            holes: [interface, name],
            text: "`«interface»` already has a function called `«name»`",
            help: ["Give one of them another name."],
        }
    }
    T007 {
        holes: [name, required],
        text: "Parameter `«name»` has a default, and `«required»` after it doesn't",
        help: ["Move `«required»` before `«name»`, or give `«required»` a default too."],
    }
    T008 {
        Record {
            holes: [name],
            text: "A `«name»` always holds another `«name»`, so no value of it could ever be finished",
            help: ["Make a field nullable (like `«name»? parent`), or hold a list (like `List<«name»> children`)."],
        }
        Union {
            holes: [name],
            text: "Every case of `«name»` leads back to `«name»`, so no value of it could ever be finished",
            help: ["Add a case that doesn't hold a `«name»`, or make a case field nullable or a list."],
        }
        Newtype {
            holes: [name],
            text: "A `«name»` always holds another `«name»`, so no value of it could ever be finished",
            help: ["Wrap a type that can end, like `«name»?` or `List<«name»>`."],
        }
    }
    T009 {
        Missing {
            holes: [interface, r#type, method],
            text: "This `impl` of `«interface»` for `«type»` is missing `«method»`",
            help: ["Add the function `«method»`, with the types that `«interface»` lists."],
        }
        OtherSignature {
            holes: [interface, method, expected],
            text: "`«method»` isn't written as in `«interface»`",
            help: ["Write it like this: `«expected»`."],
        }
        NotInInterface {
            holes: [interface, r#type, method],
            text: "`«interface»` has no function called `«method»`",
            help: ["Move `«method»` into an `impl` of its own: `impl «type» { … }`."],
        }
    }
    T034 {
        FitsBoth {
            holes: [ty, union, first, second],
            text: "A `«ty»` fits both members of `«union»`, `«first»` and `«second»`, so it could go in either case",
            help: ["Remove one of them, or name the cases yourself, for example: `union Text = Plain(string text) | Rich(Markup markup)`."],
        }
        TwoAlike {
            holes: [union, member, found],
            text: "`«union»` would have two members that are both a `«member»`, so a `«found»` could go in either case",
            help: ["Use another type argument, or name the cases yourself, for example: `union OrText<T> = Value(T value) | Text(string text)`."],
        }
        SameTag {
            holes: [union, tag],
            text: "Two members of `«union»` are called `«tag»` outside the code",
            help: ["Give one of them another name there, for example: `@named(\"Staff\")`."],
        }
        SameFieldName {
            holes: [r#type, name],
            text: "Two fields of `«type»` are called `«name»` outside the code",
            help: ["Give one of them another name there, for example: `@named(\"otherName\")`."],
        }
    }
    T035 {
        NoMark {
            holes: [function],
            text: "`«function»` is in `db/`, and it has neither `@reads` nor `@writes`",
            help: [
                "Write `@reads(…)` if it only fetches data, or `@writes(…)` if it changes something.",
                "If it doesn't touch the database, move it to a file outside `db/`, for example into `lib/`.",
            ],
        }
        BothMarks {
            holes: [function],
            text: "`«function»` has both `@reads` and `@writes`",
            help: ["Keep `@writes(…)` if it changes anything, and `@reads(…)` if it only fetches data."],
        }
        CallsAService {
            holes: [function, call],
            text: "`«function»` calls `«call»`, but has neither `@reads` nor `@writes`",
            help: ["Write `@reads(…)` if its calls only fetch data, or `@writes(…)` if one of them changes something."],
        }
        // `does` is the mark of what's called, without its `@`.
        RepeatsAMark {
            holes: [function, mark, called, does],
            text: "`«function»` has `@«mark»`, but it calls no service itself",
            help: ["Take the mark out: `«function»` «does» what `«called»` «does»."],
        }
        NeedsNoMark {
            holes: [function, mark],
            text: "`«function»` has `@«mark»`, but it calls no service itself",
            help: ["Take the mark out."],
        }
    }
    T036 {
        TaskOfAnAction {
            holes: [function, action],
            text: "`«function»` is what the action `«action»` runs, so nothing else can call it or name it",
            help: ["Run the action instead: `«action».run(…)`."],
        }
        // The task of a form, or of an action that no variable holds.
        TaskElsewhere {
            holes: [function],
            text: "`«function»` is what an action or a form runs, so nothing else can call it or name it",
            help: ["Put what both need into a function of its own, and call that from each."],
        }
        ExposedAsValue {
            holes: [function],
            text: "`«function»` is an exposed function, so it can't be passed as a value",
            help: ["Call it and pass the result. For a save, pass an event and let the owner run the action."],
        }
    }
    T037 {
        SessionWithoutEnd {
            holes: [session],
            text: "`session «session»` has no `@maxAge`, so it would never end",
            help: ["Write `@maxAge(30d, renew: 1d)`."],
        }
        SourceWorkedOut {
            holes: [],
            text: "A source starts with one call of `sources`, like `sources.windowSize().width`",
            help: ["Work out anything more in a `derived`, for example: `derived boolean narrow = width < 600`."],
        }
    }
    T038 {
        Logged {
            holes: [ty, function, param],
            text: "`log` hides personal data by its type, and inside `«function»` this is a `«ty»`",
            help: ["Log it where `«function»` is called, since `«param»` is a real type there."],
        }
        Decoded {
            holes: [call, ty, function],
            text: "`«call»` reads a value by its type, and inside `«function»` this is a `«ty»`",
            help: ["Call it where `«function»` is called, and pass the value to `«function»`."],
        }
        Exposed {
            holes: [function, param],
            text: "`«function»` is exposed, so a browser can send anything, and Laros can't check it against `«param»`",
            help: ["Write a real type in place of `«param»`, for example: `expose function void save(Todo todo)`."],
        }
        Local {
            holes: [ty, param],
            text: "A `local` value is read back by its type, and here that's a `«ty»`",
            help: ["Write a real type in place of `«param»`."],
        }
        Leaves {
            holes: [ty, function, param],
            text: "This is a `«ty»`, and it can't go to a package or another service from here, because `«function»` doesn't know what `«param»` is",
            help: ["Do it where `«function»` is called, since the real type is known there."],
        }
    }
}
