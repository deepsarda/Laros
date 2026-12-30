//! A value of one type where another is expected.

messages! {
    T010 {
        LambdaParam {
            holes: [name, written, given],
            text: "`«name»` is a `«given»` here, not a `«written»`",
            help: ["Write `«given»` as its type instead."],
        }
        LambdaParamCount {
            holes: [found, given],
            text: "This function takes «found», and it's called with «given»",
            help: ["List each one with its type, also one that you don't use, for example: `(string name) => 1`."],
        }
        Mismatch {
            holes: [found, expected],
            text: "Expected `«expected»`, and this is a `«found»`",
            help: [],
        }
        ItemsIntoCases {
            holes: [found, expected, value, item, name, r#union],
            text: "A `«found»` isn't a `«expected»`, because each item has to be put in its case",
            help: ["Write `«value».map((«item» «name») => «union»(«name»))`."],
        }
        ListWithNulls {
            holes: [found, expected, value],
            text: "A `«found»` may hold a `null`, and a `«expected»` can't",
            help: ["Write `«value».withoutNulls()`."],
        }
        UnionForUnion {
            holes: [found, expected, value],
            text: "Expected `«expected»`, and this is a `«found»`",
            help: ["Write a `match` on `«value»` that says for each of its cases which `«expected»` it becomes."],
        }
        ReadsOfTwoTypes {
            holes: [first, second],
            text: "`Async.all` would give a list of a `«first»` and a `«second»`, and a list holds one type",
            help: ["Load them together on the server, in one read."],
        }
        CallsOfTwoTypes {
            holes: [first, second],
            text: "`Async.all` would give a list of a `«first»` and a `«second»`, and a list holds one type",
            help: ["Use calls of one result type, or write the `Async.all` on a line of its own and don't keep its value."],
        }
        SettledOfTwoTypes {
            holes: [first, second],
            text: "`Async.settled` would give a list of a `«first»` and a `«second»`, and a list holds one type",
            help: ["Use calls of one result type."],
        }
        CallsOfTwoErrors {
            holes: [callee, first, second],
            text: "`«callee»` has one error type, and these calls fail with a `«first»` and a `«second»`",
            help: ["Let the functions that you call return the same error type."],
        }
        MaybeNull {
            holes: [found],
            text: "This is a `«found»`, so it may be `null` here",
            help: [
                "Test it first, for example: `if (name != null) { … }`. An entry like `ages[name]` goes into a variable for that.",
                "Or say what counts instead of `null`, for example: `name ?? \"nobody\"`.",
            ],
        }
        NullNotTaken {
            holes: [expected],
            text: "`null` isn't a `«expected»`",
            help: ["If there may be nothing here, write the type with a `?`: `«expected»?`."],
        }
        // `(T, T) => number? compare = null`
        NullForAFunction {
            holes: [expected, nullable],
            text: "`null` isn't a `«expected»`",
            help: ["If there may be nothing here, put `( )` around the type and a `?` behind: `«nullable»`. Without the `( )`, the `?` is for what the function gives."],
        }
        TextForNumber {
            holes: [],
            text: "This is a `string`, and a `number` is expected",
            help: [
                "`number.parse(…)` reads a number from a text, and gives `null` when there's none in it.",
                "If `null` can't go here, add `??` and what counts instead, for example: `number.parse(…) ?? 0`.",
            ],
        }
        NumberForText {
            holes: [],
            text: "This is a `number`, and a `string` is expected",
            help: ["Put it in a text, for example: `\"@{count}\"`."],
        }
        // `return input.trim`: the call is forgotten.
        NotCalled {
            holes: [value],
            text: "`«value»` is a function, and what it gives is wanted here",
            help: ["Call it, for example: `«value»()`."],
        }
        NumberForTextFallback {
            holes: [value],
            text: "This may be a `number`, and a `string` is expected",
            help: ["Put the whole of it in a text: `\"@{«value»}\"`."],
        }
        // A list of a union where a list of one of its members goes.
        ItemsToKeep {
            holes: [found, expected, item, member],
            text: "Expected `«expected»`, and this is a `«found»`",
            help: ["To keep only each `«member»`, write for example: `items.map((«item» x) => if (x is «member») x else null).withoutNulls()`."],
        }
        CaseAsText {
            holes: [case, r#union],
            text: "`«case»` is a case of `«union»`, not a text",
            help: ["Write it without the quotes: `«case»`."],
            quick_fix: 0 => "takes the quotes away",
        }
        FieldNameNotBare {
            holes: [name],
            text: "This takes the name of a field, which has no quotes and no `self.`",
            help: ["Write just the name: `«name»`."],
            quick_fix: 0 => "writes `«name»`",
        }
        MissingOk {
            holes: [],
            text: "This has to be a `Result`, and it's only the value",
            help: ["Put it in `Ok( )`, for example: `return Ok(count)`."],
        }
        MissingErr {
            holes: [],
            text: "This has to be a `Result`, and it's only the error",
            help: ["Put it in `Err( )`, for example: `return Err(NotFound)`."],
        }
        OneStepAway {
            holes: [found, expected, before, value, after, why],
            text: "Expected `«expected»`, and `«value»` has the type `«found»`",
            help: ["Write `«before»«value»«after»`«why»."],
        }
        StringForLink {
            holes: [found],
            text: "This is a `«found»`, and a `Link` is expected",
            help: [
                "For a path in this app, write `Link.parse(…)`, which is `null` when it isn't one.",
                "If `null` can't go here, add `??` and what counts instead, for example: `Link.parse(…) ?? \"/\"`.",
                "For another site, write `Link.from(…)` with a `Url`.",
            ],
        }
        StringForText {
            holes: [found, expected],
            text: "This is a `«found»`, and a `«expected»` is expected",
            help: [
                "Write `«expected».parse(…)` around it, which is `null` when the text isn't one.",
                "If `null` can't go here, add `??` and what counts instead.",
            ],
        }
        HiddenError {
            holes: [expected, right, example],
            text: "A JavaScript function can fail, and the type `«expected»` doesn't say so",
            help: [
                "If that type is yours, write the `Result` into it: `«right»`. Then you decide what happens when a call fails.",
                "If it isn't, write a function here that calls this one, for example: `«example»`.",
            ],
        }
        // `ids.map(load)`, where `load` gives a promise.
        NobodyWaits {
            holes: [example],
            text: "A JavaScript function that takes a while can't be handed on by its name, because nothing would wait for it",
            help: ["Write a function here that calls it, for example: `«example»`."],
        }
        FnReturnUnion {
            holes: [found, expected, r#union],
            text: "`«found»` isn't a `«expected»` inside a function type. Putting it into `«union»` builds a case, so the function can't be used as it is",
            help: ["Write the conversion where it happens, with a lambda that calls `«union»(...)`."],
        }
        PkgTypeArgUnion {
            holes: [found, expected],
            text: "A `«found»` can't be passed where a package takes a `«expected»`: putting each value into a union is a conversion",
            help: ["Convert each item first, for example with `.map(...)`."],
        }
        LabelNeedsReveal {
            holes: [inner],
            text: "This is a `Pii<«inner»>`, and a `«inner»` is expected. A label comes off only with `reveal`",
            help: ["Keep the type as `Pii<«inner»>`, or call `reveal` where you have a reason to remove the label."],
        }
        LabelBehindNull {
            holes: [inner],
            text: "This is a `Pii<«inner»>?`, and a `«inner»?` is expected. A label comes off only with `reveal`",
            help: ["Keep the type as `Pii<«inner»>?`, or call `?.reveal` where you have a reason to remove the label."],
        }
        // In front of a `??`, the value may be `null`, though neither type is written with a `?`.
        LabelBeforeFallback {
            holes: [inner],
            text: "This is a `Pii<«inner»>`, and a `«inner»` is expected. A label comes off only with `reveal`",
            help: ["Keep the type as `Pii<«inner»>`, or call `?.reveal` where you have a reason to remove the label."],
        }
        LabelInside {
            holes: [ty, label, field],
            text: "`«ty»` has a `«label»` in `«field»`, which can't leave your app without a reason",
            help: [
                "Pass the values one by one, and reveal the labeled ones, for example: `user.name, user.email.reveal(\"…\")`.",
                "To send a record, make one with only what's needed, for example: `Contact { email: user.email.reveal(\"…\") }`.",
            ],
        }
        PasswordLeaves {
            holes: [],
            text: "A `Password` can't leave your app as it is",
            help: [
                "To store it, keep its hash: `crypto.hashPassword(password)`.",
                "To pass it on, say why: `password.reveal(\"…\")`.",
            ],
        }
        PasswordInside {
            holes: [ty, field, password],
            text: "`«ty»` has a `Password` in `«field»`, which can't leave your app as it is",
            help: [
                "To store it, make a record with its hash, for example: `Account { hash: crypto.hashPassword(«password») }`.",
                "To pass it on, make one with its text right in the call, and say why: `SignIn { password: «password».reveal(\"…\") }`.",
            ],
        }
        PasswordRevealed {
            holes: [password],
            text: "The text of a `Password` can only go straight into a call of a package or of `http`",
            help: [
                "Reveal it right in that call, for example: `auth.signIn(«password».reveal(\"…\"))`.",
                "To store it, keep its hash: `crypto.hashPassword(«password»)`. To check it later, use `crypto.checkPassword`.",
                "To compare two, no `reveal` is needed: `password == confirm`.",
            ],
        }
        FieldDiffers {
            holes: [from, field, found, to, expected],
            text: "`«from»`'s `«field»` is a `«found»`, and `«to»`'s `«field»` is a `«expected»`",
            help: [
                "Build the `«to»` field by field, and convert `«field»` there.",
                "Or give `«field»` the other type in your own record.",
            ],
        }
        ItemDiffers {
            holes: [record, tuple, field, item, written],
            text: "The fields of `«record»` go by the order of the items in `«tuple»`, so `«field»` should be a `«item»`, and it's a `«written»`",
            help: ["Write the fields of `«record»` in the same order as the items, each with the type of its item."],
        }
        // A package's texts where a union of yours is expected, whose cases are those words in other letters.
        TextsNotNamed {
            holes: [found, expected, line],
            text: "Expected `«expected»`, and this is a `«found»`",
            help: ["Say in your union which text each case is: `«line»`."],
        }
        FieldTextsNotNamed {
            holes: [from, field, found, to, expected, line],
            text: "`«from»`'s `«field»` is a `«found»`, and `«to»`'s `«field»` is a `«expected»`",
            help: ["Say in your union which text each case is: `«line»`."],
        }
        FieldNotReceived {
            holes: [to, field, from],
            text: "`«to»` needs `«field»`, and `«from»` has no such field",
            help: ["If it may be missing, write a `?` behind its type in `«to»`, or give it a default there."],
        }
        FieldNotGiven {
            holes: [to, field, from],
            text: "`«to»` needs `«field»`, and `«from»` has no such field",
            help: ["Add it to `«from»`, or write the package's object here in braces: `{ «field»: … }`."],
        }
        FieldNotTaken {
            holes: [to, field, from],
            text: "`«to»` takes no `«field»`, and `«from»` has one",
            help: ["Write the package's object here in braces, with only the fields that it takes."],
        }
        UnreadableNull {
            holes: [],
            text: "`null` doesn't say what type it is, and nothing here expects one",
            help: ["Declare it with a nullable type first, for example: `string? name = null`."],
        }
        UnreadableEmptyList {
            holes: [],
            text: "`[]` doesn't say what it holds, and nothing here expects a type",
            help: ["Declare it with its type first, for example: `List<number> none = []`."],
        }
        UnreadableEmptyMap {
            holes: [],
            text: "`{}` doesn't say what it holds, and nothing here expects a type",
            help: ["Declare it with its type first, for example: `Map<string, number> counts = {}`."],
        }
        UnreadableBareCase {
            holes: [case],
            text: "`«case»` is a bare case here, and nothing says which union it belongs to",
            help: ["Write it with its union's name, for example: `UnionName.«case»`."],
        }
        CurrencyNotExpected {
            holes: [name],
            text: "`«name»` is a currency only where one is expected, and nothing here expects one",
            help: [
                "For the currency, write `Currency.«name»`.",
                "For a case of a union of your own, write that union's name in front of it.",
            ],
            quick_fix: 0 => "writes `Currency.«name»`",
        }
        RecordForAValue {
            holes: [name],
            text: "`«name»` is a type, and a value goes here",
            help: [
                "To make one, write its fields in braces: `«name» { … }`.",
                "To ask whether a value is one, write `is «name»`.",
                "To get one from a provider, a function needs `uses «name»` behind its parameters.",
            ],
        }
        NewtypeForAValue {
            holes: [name],
            text: "`«name»` is a type, and a value goes here",
            help: [
                "To make one, write what it holds in parentheses: `«name»(…)`.",
                "To ask whether a value is one, write `is «name»`.",
            ],
        }
        UnionForAValue {
            holes: [name, cases],
            text: "`«name»` is a type, and a value goes here",
            help: ["Write one of its cases. It has «cases»."],
        }
        TypeForAValue {
            holes: [name],
            text: "`«name»` is a type, and a value goes here",
            help: ["Write a value of this type, for example a variable that holds one."],
        }
        // `record Labels { string route }` in `metric Counter<Labels> visits`
        NotALabel {
            holes: [labels, field, ty],
            text: "`«labels»` can't be the labels of a metric, because its field `«field»` is a `«ty»`",
            help: [
                "A label is a `boolean`, a `Currency` or a union whose cases hold nothing, so it only has a few values.",
                "Write a union in place of a text, for example: `union Route = Home | Shop | Other`.",
            ],
        }
        ModuleForAValue {
            holes: [name],
            text: "`«name»` is a module, and a value goes here",
            help: ["Write a `.` behind it and what you need from it, for example: `math.round(2.5)`."],
        }
        BareKey {
            holes: [name],
            text: "`«name»` is only a name here, and a map's key has to be a value",
            help: [
                "For the text, put it in quotes: `\"«name»\"`.",
                "For what's in your variable `«name»`, put it in parentheses: `(«name»)`.",
                "For a record, write its type in front, for example: `User { name: \"Asha\" }`.",
            ],
        }
        BareCaseKey {
            holes: [name],
            text: "`«name»` is only a name here, and a map's key has to be a value",
            help: [
                "For the text, put it in quotes: `\"«name»\"`.",
                "For a case, write its union in front, for example: `UnionName.«name»`.",
                "For a record, write its type in front, for example: `User { name: \"Asha\" }`.",
            ],
        }
        ListJoinMismatch {
            holes: [first, second],
            text: "This list holds a `«first»` and a `«second»`, and neither fits the other, so the list has no one item type",
            help: ["Declare the list's type in front so both items fit it."],
        }
        BranchJoinMismatch {
            holes: [first, second],
            text: "These branches give a `«first»` and a `«second»`, and neither fits the other",
            help: ["Return the same type from every branch, or declare the expected type in front."],
        }
        MapKeyJoinMismatch {
            holes: [first, second],
            text: "This map's keys are a `«first»` and a `«second»`, and neither fits the other",
            help: ["Use keys of one type, or declare the map's type in front."],
        }
        MapValueJoinMismatch {
            holes: [first, second],
            text: "This map's values are a `«first»` and a `«second»`, and neither fits the other",
            help: ["Use values of one type, or declare the map's type in front."],
        }
    }
    T045 {
        holes: [],
        text: "This type is too large: it has more than 10,000 parts",
        help: ["Take a type parameter out of the types that it's made of."],
    }
}
