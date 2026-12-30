//! Calls: the arguments, and the types that a call works out from them.

messages! {
    T013 {
        NoOneType {
            holes: [callee, param, first, second],
            text: "`«callee»` needs one type for `«param»`, and this call gives it a `«first»` and a `«second»`",
            help: ["Pass values of one type.", "If both belong to a union of yours, name it in `< >`, for example: `«callee»<Account>(...)`."],
        }
        NoOneTypeInATag {
            holes: [tag, param, first, second],
            text: "`«tag»` needs one type for `«param»`, and this tag gives it a `«first»` and a `«second»`",
            help: ["Pass values of one type.", "If both belong to a union of yours, give one of them that type first, for example: `Account first = user`."],
        }
        UninferredTypeParam {
            holes: [callee, param],
            text: "`«callee»`'s `«param»` isn't worked out by this call",
            help: ["Write it in `< >` after `«callee»`, for example: `«callee»<Type>(...)`."],
        }
        OpenTypeArg {
            holes: [param, of, code],
            text: "Nothing here says what `«param»` is in this `«of»`",
            help: ["Put it in a variable first, with a type of your own for `«param»`: `«of» value = «code»`."],
        }
        OpenTypeArgs {
            holes: [params, of, code],
            text: "Nothing here says what «params» are in this `«of»`",
            help: ["Put it in a variable first, with types of your own for «params»: `«of» value = «code»`."],
        }
        WrongTypeArgCount {
            holes: [callee, expected, found],
            text: "`«callee»` takes «expected» in `< >`, and here it has «found»",
            help: ["Write «expected» inside `< >` after `«callee»`."],
        }
        ConstraintNotMet {
            holes: [ty, interface],
            text: "`«ty»` doesn't implement `«interface»`",
            help: ["Use a type that implements `«interface»`, or add `impl «interface» for «ty»`."],
        }
        // `titles.sortedBy(slug)`, where `slug` can fail.
        ResultForValue {
            holes: [ty, interface, example],
            text: "A `«ty»` can be an error, so it doesn't implement `«interface»`",
            help: ["Say what counts when it fails, for example: `«example»`."],
        }
        NoOrder {
            holes: [callee, ty, by, item, field],
            text: "`«callee»` needs items that have an order, and a `«ty»` has none",
            help: [
                "Say what to go by, for example: `«by»((«ty» «item») => «item».«field»)`.",
                "Or say which of two comes first, for example: `«callee»With((«ty» a, «ty» b) => a.«field».compare(b.«field»))`.",
                "Or give a `«ty»` an order of its own, with `impl Comparable for «ty»`.",
            ],
        }
        // `min` and `max`, which have no form for two items.
        NoOrderToPick {
            holes: [callee, ty, by, item, field],
            text: "`«callee»` needs items that have an order, and a `«ty»` has none",
            help: [
                "Say what to go by, for example: `«by»((«ty» «item») => «item».«field»)`.",
                "Or give a `«ty»` an order of its own, with `impl Comparable for «ty»`.",
            ],
        }
        AmountsWithoutOrder {
            holes: [],
            text: "These amounts may be in different currencies, so nothing says which is larger",
            help: [
                "If they're all in one, say which, for example: `List<Money<Inr>>`.",
                "Otherwise sort by a converted amount, for example: `amounts.sortedBy((Money<Currency> a) => a.converted(to: Inr, rate: rateOf(a.currency), rounding: Nearest))`.",
            ],
        }
    }
    T015 {
        PatternNotWritten {
            holes: [],
            text: "`regex` needs its pattern written right here, in quotes",
            help: [
                "Laros checks a pattern when it builds your app, so it can't come from somewhere else, and it can't have `@{ }` in it. Write it like this: `regex(\"^[a-z]+$\")`.",
                "To look for a text that's only known later, you don't need a pattern, for example: `title.includes(search)`.",
            ],
        }
        ReasonNotWritten {
            holes: [callee],
            text: "`«callee»` needs a reason written right here, in quotes",
            help: ["Say why it's fine here, for example: `\"only the owner sees this page\"`. It can't be empty or come from a variable, because `laros inspect` lists every reason in your app."],
        }
        FlagNotWritten {
            holes: [name],
            text: "`«name»` needs `true` or `false` written right here",
            help: ["Laros checks a pattern when it builds your app. To have both, write two patterns and choose between them, for example: `if (isOn) regex(\"^a\", «name»: true) else regex(\"^a\")`."],
        }
        OnlyInTests {
            holes: [function],
            text: "Only a test can call `«function»`",
            help: [
                "To test with it, call it in a `test` block, or in a file that ends in `.test.lr`.",
                "In your app, take what a person gives you, like a field of a form.",
            ],
        }
        NotCallable {
            holes: [found],
            text: "This is a `«found»`, so it can't be called",
            help: ["Remove the `( )`, or call a function or method instead."],
        }
        ClassNotCallable {
            holes: [name],
            text: "The class `«name»` doesn't let you make one by calling it",
            help: [
                "If it's `abstract`, call a class that extends it.",
                "If its constructor is `private`, call the function that the class has for making one.",
            ],
        }
        JsValueCall {
            holes: [],
            text: "Laros doesn't know what a `JsValue` is, so it can't be called",
            help: ["Hold it as a type of yours first, for example: `Order order = answer`."],
        }
        WrongArgCount {
            holes: [callee, expected, found],
            text: "`«callee»` takes «expected», and here it has «found»",
            help: ["Pass «expected» to `«callee»`."],
        }
        UnknownArgName {
            holes: [callee, name, left],
            text: "`«callee»` has no parameter called `«name»`",
            help: ["You can still pass «left»."],
        }
        // Each has a value already, or it has none with a name, like `Async.all` and a function in a value.
        NothingByName {
            holes: [callee, name],
            text: "`«callee»` has no parameter called `«name»`",
            help: ["There's nothing left that you can pass by name."],
        }
        NearArgName {
            holes: [callee, name, near],
            text: "`«callee»` has no parameter called `«name»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        OptionByPosition {
            holes: [name, callee],
            text: "`«name»` is an option of `«callee»`, so it's passed by name",
            help: ["Write `«name»:` in front of the value."],
            quick_fix: 0 => "writes it, for a function on a value",
        }
        OptionOfModule {
            holes: [name, callee, form],
            text: "`«name»` is an option of `«callee»`, so it's passed by name",
            help: ["It's written `«form»`."],
        }
        SeveralOptions {
            holes: [callee, names],
            text: "`«callee»` takes its values by name: «names»",
            help: ["Write the one that you mean in front of the value."],
        }
        PositionalBehindNamed {
            holes: [],
            text: "An argument without a name goes in front of the ones with a name",
            help: ["Move it to the front, or give it its name too, for example: `greet(name: \"Asha\", greeting: \"Hi\")`."],
        }
        GivenTwice {
            holes: [name, callee],
            text: "`«callee»` gets `«name»` twice here",
            help: [
                "Take one of the two out. Values without a name fill the parameters in their order, so one of those can be the first.",
            ],
        }
        MissingArg {
            holes: [callee, name],
            text: "Missing required argument `«name»` for `«callee»`",
            help: ["Pass a value for `«name»`."],
        }
        // `math.max(prices)`.
        AskTheList {
            holes: [callee],
            text: "`«callee»` takes its values one by one, and this is a list of them",
            help: ["Ask the list itself, for example: `prices.«callee»()`."],
        }
        MissingChoice {
            holes: [callee, name, case],
            text: "`«callee»` has no default for `«name»`, so you have to choose one",
            help: ["Add it to the call, for example: `«name»: «case»`."],
        }
        NoLength {
            holes: [],
            text: "`@length` doesn't say how long it may be",
            help: ["Write the least, the most or both, for example: `@length(min: 1, max: 100)`."],
        }
        CheckOfAnotherType {
            holes: [name, found, types],
            text: "`@«name»` can't check a `«found»`",
            help: [
                "`@«name»` goes on a field of the type «types».",
                "To check a `«found»`, write a function with `@validate` in front, in an `impl` of its record.",
            ],
        }
        NoTags {
            holes: [callee],
            text: "`«callee»` doesn't say which data it's about",
            help: ["Name it with its tags, for example: `«callee»(Todos)`. For data without a tag, write `«callee»()`."],
        }
        RecordCall {
            holes: [],
            text: "Records are built with `{ }`, not `( )`",
            help: ["Write the record's fields in braces, for example: `Point { x: 1, y: 2 }`."],
        }
        FieldlessCaseCall {
            holes: [case],
            text: "`«case»` has no fields, so write it without `( )`",
            help: ["Remove the empty parentheses and write just `«case»`."],
        }
        WrongValueCount {
            holes: [case, holds, found, example],
            text: "`«case»` holds «holds», and this pattern has «found»",
            help: ["Write a name for each, in their order, and `_` for one you don't need, for example: `«example»`."],
        }
        // `User() => …` for the case of a member that's a type.
        UnnamedMember {
            holes: [case, found, example],
            text: "`«case»` holds 1 value, and this pattern has «found»",
            help: [
                "Give the value a name, for example: `«example»`.",
                "If you don't need it, write just `«case»`.",
            ],
        }
        MapCall {
            holes: [],
            text: "Maps are written with `{ }`, not `Map()`",
            help: ["Write `{}` for an empty map, or `{ \"key\": value }` with entries."],
        }
        SplitAtNothing {
            holes: [],
            text: "`split` needs a text to split at, and this one is empty",
            help: ["To get each character, write `.characters` instead, for example: `name.characters`."],
        }
        // `Money(19.99, Usd)`
        PriceForAmount {
            holes: [number, coins, currency],
            text: "`Money` takes a whole number of the smallest coin, like cents or paise, and `«number»` isn't one",
            help: ["For «number», write `Money(«coins», «currency»)`."],
        }
        // `Money(19.99, currency)`, and `Money(19.999, Usd)`
        PartOfACoin {
            holes: [number],
            text: "`Money` takes a whole number of the smallest coin, like cents or paise, and `«number»` isn't one",
            help: ["Write how many of them it is, for example: `Money(1999, Usd)` for 19.99 dollars."],
        }
        // `Money(19.99, Jpy)`
        AmountWithoutCoins {
            holes: [number, currency],
            text: "`Money` takes a whole number, and `«number»` isn't one",
            help: ["`«currency»` has no coin smaller than 1, so write the amount without a fraction, for example: `Money(1500, «currency»)`."],
        }
        AmountTooLarge {
            holes: [],
            text: "This number is too large for `Money`, which counts exactly up to 9007199254740991",
            help: ["Check whether it has too many digits. It counts the smallest coin, so `Money(1999, Usd)` is 19.99 dollars."],
        }
        // `Money("19.99", Usd)`
        TextForAmount {
            holes: [text, currency],
            text: "This is a `string`, and `Money` takes a number, which counts the smallest coin, like cents or paise",
            help: ["Write `Money.of(«text», «currency»)` instead. It reads an amount like `19.99`, and gives `null` when the text isn't one."],
        }
        MessageNotWritten {
            holes: [call],
            text: "`«call»` needs its message written right here, in quotes and without `@{ }`",
            help: ["Put the value behind a name, for example: `«call»(\"signed up\", plan: user.plan)`. All lines of one kind then have the same message, and you can search for it."],
        }
        LogUnnamedArg {
            holes: [],
            text: "`log` calls take named fields after the message",
            help: ["Give each value after the message a name, for example: `log.info(\"saved\", id: user.id)`."],
        }
        InvalidTaskArg {
            holes: [name],
            text: "`«name»` takes a task function: a local function or an exposed server function",
            help: ["Pass a function declared in this file or an exposed server function."],
        }
        TaskTakesOne {
            holes: [name, task, count],
            text: "`«name»` takes a function with one parameter at most, and «task» takes «count»",
            help: ["Make «task» take one record that holds them all."],
        }
        // `scores.sorted((number a, number b) => b - a)`.
        FunctionForAnother {
            holes: [callee, other, count],
            text: "A function of «count» goes to `«other»`, not to `«callee»`",
            help: ["Write `«other»` instead of `«callee»`."],
            quick_fix: 0 => "writes `«other»`",
        }
        ReduceOrder {
            holes: [],
            text: "`reduce` takes the start first, and then the function",
            help: ["Write it like this: `items.reduce(0, (number sum, number item) => sum + item)`."],
        }
        OwnNameOfForm {
            holes: [record, field, what, own],
            text: "`«record»` has a field called `«field»`, and a «what» has a `«field»` of its own",
            help: ["Rename the field. The names that a «what» has itself are «own»."],
        }
        NoFieldOfCase {
            holes: [case, field, record, near],
            text: "`«case»` puts its message on the field `«field»`, and `«record»`, which this form fills in, has none",
            help: ["In front of `«case»`, name a field that `«record»` has, for example: `@field(«near», …)`."],
        }
        ItemOfNoList {
            holes: [field],
            text: "`«field»` isn't a list, so there's no item of it to point at",
            help: ["Write only `field: «field»`, and the message."],
        }
        ItemFieldWithoutItem {
            holes: [],
            text: "`itemField:` names a field of one item, and nothing here says which item",
            help: ["Say which one with `item:`. The first item is `item: 0`."],
        }
        LocalTaskExclusivity {
            holes: [name],
            text: "A local task function can be passed to `action` or `formFor` only once",
            help: ["Reuse the `action` or `formFor` result instead of passing `«name»` a second time."],
        }
        NeedsMutReceiver {
            holes: [name, twin],
            text: "Calling `«name»` changes the value, and this variable isn't `mut`",
            help: ["Make the variable `mut`, or use `.«twin»(...)` to get a new value."],
        }
        MissingField {
            holes: [record, field],
            text: "`«record»` is missing required field `«field»`",
            help: ["Add `«field»: ...` inside the braces."],
        }
        BracesForCall {
            holes: [name],
            text: "`«name»` can't be made with braces",
            help: ["Write what it's made from in parentheses: `«name»(…)`."],
        }
        BracesForUnion {
            holes: [name, cases],
            text: "`«name»` can't be made with braces",
            help: ["Write one of its cases. It has «cases»."],
        }
        UnknownField {
            holes: [record, field, fields],
            text: "`«record»` has no field called `«field»`",
            help: ["It has «fields»."],
        }
        NearField {
            holes: [record, field, near],
            text: "`«record»` has no field called `«field»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
    }
}
