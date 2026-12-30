//! Type inference, `fits`, member lookup, control flow, and call diagnostics (`T010`–`T027`).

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
            help: ["Pass a value of type `«expected»`, or change the expected type."],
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
                "Test it first, for example: `if (name != null) { … }`.",
                "Or say what counts instead of `null`, for example: `name ?? \"nobody\"`.",
            ],
        }
        NullNotTaken {
            holes: [expected],
            text: "`null` isn't a `«expected»`",
            help: ["If there may be nothing here, write the type with a `?`: `«expected»?`."],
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
    T011 {
        StringPlus {
            holes: [],
            text: "In Laros, `+` adds numbers and doesn't join text",
            help: ["Use string interpolation instead, for example: `\"Hello, @{name}\"`."],
        }
        Arithmetic {
            holes: [op, found],
            text: "`«op»` works on numbers, and this is a `«found»`",
            help: ["Convert the value to a `number` first, or use a different operator."],
        }
        NoResult {
            holes: [op, left, right],
            text: "`«op»` doesn't work on a `«left»` and a `«right»`",
            help: [
                "To add or subtract, use the same unit on both sides, for example: `1s + 500ms`.",
                "To multiply or divide, use a `number` on the other side, for example: `1s * 3`.",
                "For the time between two dates, use `until`, for example: `start.until(end)`.",
            ],
        }
        TwoCurrencies {
            holes: [op, left, right],
            text: "`«op»` needs two amounts in one currency, and these are in `«left»` and `«right»`",
            help: ["Convert one of them first, for example: `fee.converted(to: Inr, rate: 88.62, rounding: Nearest)`."],
        }
        OpenCurrency {
            holes: [op, method],
            text: "`«op»` needs two amounts in one currency, and a `Money<Currency>` has one that's known only while the app runs",
            help: [
                "Use `.«method»(...)`, which gives `Err(CurrencyMismatch)` when they differ.",
                "Or get the amount in a known currency first, for example: `shipping.inCurrency(Inr)`.",
            ],
        }
        MoneyDivided {
            holes: [],
            text: "Dividing an amount of money by a number can leave a part of its smallest coin",
            help: [
                "To share it out, use `.split`, whose parts add up to the whole, for example: `total.split(3)`.",
                "To take a part of it, say how it rounds, for example: `total.times(0.5, rounding: Nearest)`.",
            ],
        }
        MoneyTimesAFraction {
            holes: [amount, factor],
            text: "`*` multiplies an amount of money by a whole number, and `«factor»` isn't one",
            help: ["To take a part of it, say how it rounds, for example: `«amount».times(«factor», rounding: Nearest)`."],
        }
        // `"plans/@{plan}"`, where a `Plan` has only cases without values.
        CaseInText {
            holes: [found],
            text: "`@{ }` takes a `string`, a `number`, or a newtype of one, and this is a `«found»`",
            help: ["Write a text for each case, for example: `string name = match (plan) { Free => \"free\"; Pro => \"pro\" }`."],
        }
        CalendarMove {
            holes: [calendar, method],
            text: "A `«calendar»` moves with `.«method»(...)`, so a calendar day and 24 hours can't be mixed up",
            help: [
                "Name the unit, for example: `meeting.«method»(days: 1)`, which keeps the time of day.",
                "For an exact length of time, use an `Instant`, for example: `meeting.instant + 24h`.",
            ],
        }
        Comparison {
            holes: [op, left, right],
            text: "Can't compare a `«left»` and a `«right»` with `«op»`",
            help: ["Compare values of the same comparable type."],
        }
        EqualsInside {
            holes: [op, ty, field, inner],
            text: "`«op»` can't compare two `«ty»` values, because the field `«field»` is «inner»",
            help: ["Compare the fields you need, for example: `a.name == b.name`."],
        }
        EqualsTypeParam {
            holes: [op, param],
            text: "`«op»` can't compare two `«param»` values, because `«param»` can be any type, a function too",
            help: [
                "Take a function that compares them, for example: `boolean matches(«param» a, «param» b)`.",
                "If its values have an order, write `where «param» is Comparable`, and compare with `a.compare(b) == 0`.",
            ],
        }
        EqualsNever {
            holes: [op, what],
            text: "`«op»` can't compare «what»",
            help: [
                "Compare something that they hold, like a name or an id.",
                "To see if two names hold the same function, use `same(a, b)`.",
            ],
        }
        EqualsCase {
            holes: [op, case, value, before, after],
            text: "`«case»` holds a value, so `«op»` can't test for it",
            help: ["Write `is`, for example: `«before»«value» is «case»«after»`."],
        }
        MapKey {
            holes: [what],
            text: "A `Map` compares its keys with `==`, which can't compare «what»",
            help: ["Use something that they hold as the key, like a name or an id."],
        }
        SetItem {
            holes: [what],
            text: "A `Set` compares its items with `==`, which can't compare «what»",
            help: ["Keep them in a `List` instead."],
        }
        ConditionNotBool {
            holes: [found],
            text: "A condition must be a `boolean`, and this is a `«found»`",
            help: ["Write a comparison that gives `true` or `false`, such as `!= null` or `.length > 0`."],
        }
        LogicNotBool {
            holes: [op, found],
            text: "`«op»` takes a `boolean`, and this is a `«found»`",
            help: ["Compare the value explicitly so both sides of `«op»` are `boolean`."],
        }
        MaybeNullInText {
            holes: [shown, ty],
            text: "`«shown»` is a `«ty»`, so it may be `null`, and a text can't hold `null`",
            help: ["Say what stands there then, for example: `@{nickname ?? \"\"}`."],
        }
        OrForNull {
            holes: [found],
            text: "`||` takes booleans, and this is a `«found»`",
            help: ["For a value in place of `null`, write `??`, for example: `name ?? \"nobody\"`."],
            quick_fix: 0 => "writes `??`",
        }
        AndForIf {
            holes: [],
            text: "`&&` takes booleans, and this is a tag",
            help: ["To show it only sometimes, write for example: `if (open) <b>New</b> else nothing`."],
        }
        NotTextInterp {
            holes: [found],
            text: "`@{ }` takes a `string`, a `number`, or a newtype of one, and this is a `«found»`",
            help: ["Format the value into a `string` first."],
        }
    }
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
        ValueOnRight {
            holes: [name],
            text: "`«name»` is a value, not a type or union case",
            help: ["Use `==` to compare against a value, or write a type or union case after `is`."],
        }
    }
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
        WrongTypeArgCount {
            holes: [callee, expected, found],
            text: "`«callee»` takes «expected» in `< >`, and «found» were given",
            help: ["Write «expected» inside `< >` after `«callee»`."],
        }
        ConstraintNotMet {
            holes: [ty, interface],
            text: "`«ty»` doesn't implement `«interface»`",
            help: ["Use a type that implements `«interface»`, or add `impl «interface» for «ty»`."],
        }
        NoOrder {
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
        FieldNotOnUnion {
            holes: [r#type, name],
            text: "`«name»` isn't a member of `«type»`",
            help: ["Check which case of `«type»` you meant with `is` or `match` first."],
        }
        // `photo.value` behind `photo is Done`, where `photo` is an `Async`.
        FieldNotOnLive {
            holes: [r#type, name],
            text: "`«name»` isn't a member of `«type»`",
            help: ["Use a `match` to get what's in it, with the case `Done(value)`. An `is` only tells you which case it is."],
        }
        NoSuchCase {
            holes: [r#type, name, cases],
            text: "`«type»` has no case called `«name»`",
            help: ["It has «cases»."],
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
        JsValueCall {
            holes: [],
            text: "Laros doesn't know what a `JsValue` is, so it can't be called",
            help: ["Hold it as a type of yours first, for example: `Order order = answer`."],
        }
        WrongArgCount {
            holes: [callee, expected, found],
            text: "`«callee»` takes «expected», and «found» were given",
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
        // `User => …` for the case of a member that's a type.
        UnnamedMember {
            holes: [case, found, example],
            text: "`«case»` holds 1 value, and this pattern has «found»",
            help: [
                "Give the value a name, for example: `«example»`.",
                "If you don't need it, write `«case»(_)`.",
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
    T016 {
        NotMutable {
            holes: [name],
            text: "`«name»` isn't `mut`, so it can't change",
            help: [
                "To let it change, declare it with `mut`.",
                "If it's a parameter, copy it into a `mut` variable first, for example: `mut number left = count`.",
            ],
        }
        // `count = 1` and `names.append(name)`, where the variable is one of the file.
        AtTheTopOfAFile {
            holes: [name],
            text: "`«name»` can't change, because it's at the top of a file",
            help: [
                "For a changed copy, put it in a variable first, for example: `mut number left = count`.",
                "If one component or one function uses it, move it in there, with `mut` in front.",
                "If several components share it, put it in a store, in a file that ends in `.store.lr`, for example: `store Cart { mut number count = 0 }`.",
                "To remember it from one call to the server to the next, save it in your database.",
            ],
        }
        Prop {
            holes: [name, component],
            text: "`«name»` is a prop, so `«component»` can't change it",
            help: ["Call an event, for example `toggle(«name»)`, and let the parent change it."],
        }
        Steered {
            holes: [name, method, component],
            text: "`«name»` is a prop, so `«component»` can't call `«method»` on it",
            help: [
                "Let the parent do it: give `«component»` a prop `void «method»()`, and call `«method»()` here.",
                "Where you use `«component»`, say what it does, for example: `on:«method»=@{() => posts.«method»()}`.",
            ],
        }
        OwnedOutside {
            holes: [name, owner, here],
            text: "`«name»` belongs to «owner», so «here» can't assign it",
            help: ["Use a `for` loop, or return a value and assign it in «owner»."],
        }
        Store {
            holes: [name],
            text: "`«name»` is a store, so only its own functions can change it",
            help: ["Give `«name»` a function that makes the change, and call it here, for example: `Theme.toggle()`."],
        }
        NotAField {
            holes: [name],
            text: "`«name»` isn't a field, so nothing can be assigned to it",
            help: [
                "Assign the variable itself, for example: `names = []`.",
                "If it has a function that changes it, call that, for example: `currency.set(Usd)`.",
            ],
        }
        NarrowingEndedByLoop {
            holes: [name],
            text: "`«name»` is assigned inside a loop here, so its narrowing ended where the loop started",
            help: ["Copy `«name»` into a constant before or after the loop and test that constant."],
        }
        NarrowingEndedByHandler {
            holes: [name],
            text: "`«name»` may have changed by the time this code runs, so it has its wider type again",
            help: ["Unpack it with `match`, or copy it into a constant and test the constant."],
        }
    }
    T017 {
        DroppedResult {
            holes: [],
            text: "This `Result` isn't used or handled",
            help: [
                "To pass the error up, write `?` behind it. The function around it has to return a `Result` too.",
                "To handle the error here, use `match`, for example: `match (save(note)) { Ok(_) => {}; Err(_) => { problem = \"It wasn't saved\" } }`.",
            ],
        }
        // In the handler of an event, an `effect` or a test, which return nothing to anybody.
        DroppedWithoutCaller {
            holes: [],
            text: "This `Result` isn't used or handled, so nobody would notice an error",
            help: [
                "Say what happens then, with `match`, for example: `match (save(note)) { Ok(_) => {}; Err(_) => { problem = \"It wasn't saved\" } }`.",
                "If it can't go wrong here, as in a test, say why, for example: `save(note).orBug(\"the test's own note is right\")`.",
            ],
        }
        DroppedSettled {
            holes: [],
            text: "Nothing looks at the list that `Async.settled` gives, so nobody would notice a failure",
            help: [
                "To look at each `Result`, keep the list in a variable.",
                "To leave when a call fails, use `Async.all`, with a `?` behind each call.",
            ],
        }
        UnusedValue {
            holes: [found],
            text: "This `«found»` isn't used",
            help: ["Save it in a variable, return it, or remove the expression if it isn't needed."],
        }
        MissingReturn {
            holes: [expected],
            text: "This function returns `«expected»`, and not every path gives one",
            help: ["Return a value of type `«expected»` on every path through the function."],
        }
        VoidReturnsValue {
            holes: [],
            text: "This function returns `void`, so `return` can't give a value",
            help: ["Write just `return`, or change the function's return type."],
        }
        ReturnMissingValue {
            holes: [expected],
            text: "This function returns `«expected»`, so `return` needs a value",
            help: ["Write a value of type `«expected»` after `return`."],
        }
    }
    T018 {
        BreakOutsideLoop {
            holes: [],
            text: "`break` only works inside a `for` or `while` loop",
            help: ["Remove `break`, or move it inside a loop."],
        }
        ContinueOutsideLoop {
            holes: [],
            text: "`continue` only works inside a `for` or `while` loop",
            help: ["Remove `continue`, or move it inside a loop."],
        }
        AwaitNotAsync {
            holes: [found],
            text: "`await` takes an `Async`, and this is a `«found»`",
            help: ["Remove `await` if this is already the value you want."],
        }
        AwaitStream {
            holes: [],
            text: "A `Stream` can't be awaited, because its end might never come",
            help: ["Use `match`, and show `p.partial` while it's open."],
        }
        NotHereYet {
            holes: [value],
            text: "This is an `Async`, so its `«value»` isn't here yet",
            help: [
                "To wait for it, declare it with `derived` and `await`, for example: `derived «value» loaded = await listNotes()`.",
                "To show something else in the meantime, keep the `Async` and use `match`, with the arms `Pending`, `Failed(e)` and `Done(value)`.",
            ],
        }
        SettledInComponent {
            holes: [],
            text: "`Async.settled` waits for its calls, and nothing waits in a component",
            help: ["Keep each read as an `Async` of its own, and use `match` on each one."],
        }
        AllOfListInComponent {
            holes: [],
            text: "`Async.all` can't run a function for each item here, because nothing waits in a component",
            help: ["Load the values for the whole list on the server, in one read."],
        }
        SendWithoutStream {
            holes: [function, returns],
            text: "`send` sends one chunk of a `Stream`, and `«function»` returns `«returns»`",
            help: [
                "To send many values over time, let `«function»` return a `Stream`, for example: `Stream<string, LoadError>`.",
                "To give back one value, write `return` instead of `send`.",
            ],
        }
        SendOutsideStream {
            holes: [],
            text: "`send` only works right in the body of a server function that returns a `Stream`",
            help: [
                "In a lambda, use a `for` instead, for example: `for (string word of words) { send(word) }`.",
                "On a page or in a component, call a server function that returns a `Stream`.",
            ],
        }
        ReportWithoutClause {
            holes: [],
            text: "`report` only works right in the body of a function that says what it `reports`",
            help: [
                "Name the record for the progress behind the parameters, for example: `@public expose function void importAll() reports ImportProgress { … }`.",
                "In a lambda, use a `for` instead, for example: `for (Row row of rows) { report(ImportProgress { done: row.line }) }`.",
            ],
        }
        FieldErrorOutsideValidate {
            holes: [field],
            text: "Only a `@validate` method makes a `FieldError`, and its `field:` names a field of its own record",
            help: [
                "To check a field's value, write the method in an `impl` of the record.",
                "To mark a field when a save fails, put `@field(«field», \"…\")` in front of the error's case.",
            ],
        }
        SendTogether {
            holes: [callee],
            text: "Chunks sent from calls started together would arrive in whatever order they finish",
            help: ["Send them after the `«callee»`."],
        }
        PromiseWhereNothingWaits {
            holes: [],
            text: "This call returns a promise, and nothing here can wait for it",
            help: [
                "In a component, load it in a `mount` instead. That gives an `Async`.",
                "Anywhere else, make the call in the function that needs it.",
            ],
        }
        PromiseInHandler {
            holes: [call],
            text: "`«call»` returns a promise, and nothing here can wait for it",
            help: ["Run it as an action, for example: `Action<void, void, JsError> start = action(() => «call»())`."],
        }
        RaiseOutsideComponent {
            holes: [],
            text: "`raise`, `notFound` and `redirect` work only in components, pages, and layouts",
            help: ["Return a `Result` instead in a function."],
        }
        RedirectInHandler {
            holes: [],
            text: "`redirect` ends a page, and this code only runs later, for example on a click",
            help: ["Write `navigate` instead, for example: `navigate(\"/posts\")`."],
        }
        RedirectInTask {
            holes: [],
            text: "`redirect` ends a page, so it doesn't work in the function of an action or a form",
            help: ["Write it in a `match` on the status instead, for example: `Done => redirect(\"/posts\")`."],
        }
        RedirectInEffect {
            holes: [],
            text: "`redirect` ends a page, so it doesn't work in an `effect`",
            help: ["Write it in the component itself, for example: `if (expired) { redirect(\"/login\") }`."],
        }
        RedirectOnServer {
            holes: [],
            text: "`redirect` ends a page, so it doesn't work in a function on the server",
            help: [
                "To go to another page after a save, write it in the page, in a `match` on the save's status, for example: `Done => redirect(\"/posts\")`.",
                "To go there for another reason, return an error here, and write the `redirect` in the page, in the arm for that error.",
                "To send away a visitor who may not see a page, do it in the `@provides` function that the page requires, for example: `return Err(Redirect(\"/welcome\"))`.",
            ],
        }
        RedirectInRawRoute {
            holes: [],
            text: "`redirect` ends a page, and this function answers a request itself",
            help: ["Return `Response.redirect` instead, for example: `return Response.redirect(\"/account\")`."],
        }
        HttpInBrowser {
            holes: [],
            text: "`http` only works on a server, and this code runs in the browser",
            help: [
                "For a service that anyone may ask, write `http.browser` instead, for example: `http.browser.get<Rates>(\"https://api.example.com/rates\")`.",
                "For one that needs a key, call it in a server function, and call that function here.",
            ],
        }
        RaiseOutsideFailed {
            holes: [],
            text: "`raise` on its own passes on the failure of a `Failed` arm, and this isn't in one",
            help: ["Write what to raise, for example: `raise e`."],
        }
        RaiseWrongType {
            holes: [found],
            text: "`raise` takes a `RequestError`, and this is a `«found»`",
            help: ["Pass a `RequestError` such as `App(err)`."],
        }
    }
    T019 {
        OnNullable {
            holes: [inner],
            text: "`?` passes on failures, not `null`. This is a `«inner»?`",
            help: ["Turn the `null` into an error with `.orError(e)?`, or give a default with `??`."],
        }
        OnField {
            holes: [],
            text: "`?` works on a `Result` or a call that can fail, not a field",
            help: ["Remove `?` if the field is plain, or handle a nullable field with `??` or `.orError(e)?`."],
        }
        OnPlainValue {
            holes: [found],
            text: "`?` works on a `Result` or a call that can fail, and this is a `«found»`",
            help: ["Remove the `?`."],
        }
        OutsideResultFn {
            holes: [],
            text: "`?` on a `Result` works only in a function or lambda that returns a `Result`",
            help: ["Handle the `Result` with `match`, or change the function's return type to `Result<T, E>`."],
        }
        InTest {
            holes: [],
            text: "A `test` returns nothing, so its `?` has nowhere to pass the error",
            help: [
                "If it has to work for this test, write `.orBug(\"why it works\")`.",
                "If the error is what you're testing, compare it, for example: `assert openNote(\"1\") == Err(App(Empty))`.",
            ],
        }
        OnAsync {
            holes: [],
            text: "`?` can't pass this failure up, because an `Async` fails later, when its answer comes",
            help: [
                "To wait for the value, use `await` in a `derived` instead of the `?`.",
                "To handle the failure, use `match`, with a `Failed(e)` arm.",
            ],
        }
        // `getUser(id)?.name`, where it's a `Result`, and `load()?[0]`.
        GoesOnBehind {
            holes: [],
            text: "`?.` is only for a value that may be `null`, and nothing can follow a `?` that passes an error up",
            help: [
                "To pass the error up and go on with the value, write parentheses, for example: `(getUser(id)?).name`.",
                "Or give the value a name first, for example: `User user = getUser(id)?`.",
                "Where a call to the database, a package or the server is in front, write the `?` at the end, for example: `db.habits.of(owner).count()?`.",
            ],
        }
        NeverNull {
            holes: [found],
            text: "`?.` is only for a value that may be `null`, and this is a `«found»`",
            help: [
                "Write a `.` instead.",
                "If the call in front can fail, its `?` goes at the end, for example: `db.habits.of(owner).count()?`.",
            ],
            quick_fix: 0 => "writes `.`",
        }
        // `user ?? guest`, where the `user` is a `User`.
        NeverUsed {
            holes: [found],
            text: "`??` is only for a value that may be `null`, and this is a `«found»`",
            help: [
                "Leave the `??` out, and what's behind it: it's never used.",
                "If the value can be missing, its type needs a `?`, for example: `string? nickname`.",
            ],
            quick_fix: 0 => "takes it out, with what's behind it",
        }
        InSettled {
            holes: [],
            text: "`Async.settled` keeps every failure in its list, and this `?` would leave at the first one",
            help: ["Remove the `?`. A call that fails is an `Err` in the list."],
        }
        BehindAll {
            holes: [],
            text: "`Async.all` doesn't fail itself, only the calls in it do",
            help: ["Write a `?` behind each call instead, for example: `Async.all(charge(a)?, charge(b)?)`."],
        }
        StillInResult {
            holes: [value],
            text: "This is a `Result`, so it holds a `«value»` or an error",
            help: [
                "To pass the error up, write `?` behind it.",
                "To handle the error here, use `match`, with the arms `Ok(value)` and `Err(e)`.",
                "If it can't fail here, say why: `.orBug(\"…\")`.",
            ],
        }
        ErrMismatch {
            holes: [found, expected],
            text: "This `?` can return a `«found»`, and this function's error type is `«expected»`",
            help: ["Convert the error with `.mapError(...)`, or change this function's error type."],
        }
        LambdaMixedResult {
            holes: [ok],
            text: "This lambda's value is a `«ok»`, and its `?` can return an `Err`, so it has no one return type",
            help: ["Wrap the value in `Ok(...)`, or remove `?` to return the `Result` itself."],
        }
    }
    T020 {
        ForOnMap {
            holes: [],
            text: "Can't loop straight over a `Map`. Loop over `.entries`, `.keys`, or `.values`",
            help: ["Write `for (MapEntry<K, V> e of map.entries)` or loop over `.keys` or `.values`."],
        }
        NotIterable {
            holes: [found],
            text: "`for` loops over a `List`, `Set`, `Stream`, or `Map` view, and this is a `«found»`",
            help: ["Pass a collection or stream to `for`."],
        }
        ElementMismatch {
            holes: [declared, actual],
            text: "This `for` says `«declared»`, and the collection holds `«actual»`",
            help: ["Change the loop variable's type to `«actual»`."],
        }
    }
    T021 {
        SetupReturnType {
            holes: [found],
            text: "A `setup` statement shouldn't leave an unused `«found»`",
            help: ["Use a setup call that returns `void`, or assign the result to a package setting."],
        }
    }
    T022 {
        NoneOnNullable {
            holes: [],
            text: "`None` isn't a Laros value. Use `null` to check for a missing value",
            help: ["Replace `None` with `null`."],
        }
        TrueCapitalized {
            holes: [],
            text: "Booleans are lowercase in Laros: `true` and `false`",
            help: ["Write `true` instead of `True`."],
        }
    }
    T023 {
        UnknownProp {
            holes: [component, prop, left],
            text: "`«component»` has no prop called `«prop»`",
            help: ["You can still pass «left»."],
        }
        NoPropLeft {
            holes: [component, prop],
            text: "`«component»` has no prop called `«prop»`",
            help: ["There's nothing left that you can pass as an attribute."],
        }
        // As in React, where the prop is `onSave`, and the tag here writes `on:save`.
        EventIsCalled {
            holes: [component, event, prop],
            text: "`«component»` calls this event `«prop»`",
            help: [
                "Call the prop `«event»` in `«component»`, and `on:«event»` is right.",
                "Or write `on:«prop»` here.",
            ],
        }
        // As in React, where an event is a prop like any other.
        EventWithoutOn {
            holes: [component, event],
            text: "`«event»` is an event of `«component»`, so it's written with `on:`",
            help: ["Write `on:«event»=@{…}`."],
            quick_fix: 0 => "writes `on:«event»`",
        }
        // As in Vue and Svelte, where a component passes it on by itself, or can.
        NotPassedOn {
            holes: [component, event],
            text: "`«component»` has no prop called `«event»`",
            help: ["A component passes no `«event»` on by itself. Give `«component»` a prop for it, `void «event»()`, and call it from its own `on:«event»`."],
        }
        // As in Svelte's `class:done`, which only an element has there too.
        OnlyOnAnElement {
            holes: [component, binding],
            text: "`«binding»` only works on an element, and `«component»` is a component",
            help: [
                "To give it a class, pass one as a prop, for example: `class=@{if (done) \"done\" else null}`. A component of yours needs a `string? class` for that, and `class=@{class}` on its outer element.",
                "To give it a color or a size, set a CSS variable on an element around it, for example: `<div style:--card-color=@{color}>`. The component uses it in its styles, as `var(--card-color, blue)`.",
            ],
        }
        BuiltInTakesOnlyEvents {
            holes: [component, prop],
            text: "`«component»` has no prop called `«prop»`",
            help: ["`«component»` takes no props, only events, for example: `<«component» on:keydown=@{…} />`."],
        }
        BuiltInTakesNoContent {
            holes: [component],
            text: "`«component»` takes no content between its tags",
            help: ["Write it as `<«component» … />`, without anything between the tags."],
        }
        NearProp {
            holes: [component, prop, near],
            text: "`«component»` has no prop called `«prop»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        NotAStartingValue {
            holes: [store, name],
            text: "`«store»` has no plain `mut` called `«name»`, so an attribute can't set it",
            help: [
                "An attribute gives a `mut` of the store its first value, for example: `<Theme mode=\"dark\">`.",
                "To give the store something else, add a `mut` for it to the store.",
            ],
        }
        MissingProp {
            holes: [component, prop],
            text: "`«component»` requires prop `«prop»`",
            help: ["Pass `«prop»=@{...}` on the `<«component»>` tag."],
        }
        MissingChildren {
            holes: [component],
            text: "`«component»` needs `children`, and this tag has none",
            help: [
                "Put content between `<«component»>` and `</«component»>`.",
                "If it may be empty, declare the prop as `Markup? children`.",
            ],
        }
        BuiltInNeedsContent {
            holes: [component],
            text: "`«component»` needs `children`, and this tag has none",
            help: ["Put content between `<«component»>` and `</«component»>`."],
        }
        PropIsNoText {
            holes: [component, prop, expected],
            text: "`«prop»` of `«component»` is a `«expected»`, and a value in quotes is always text",
            help: ["Put the value in `@{ }` instead, for example: `«prop»=@{…}`."],
        }
    }
    T024 {
        MapIndex {
            holes: [],
            text: "Maps are read with `.get(key)`, not `[key]`",
            help: ["Write `map.get(key)` instead of `map[key]`."],
        }
        NotIndexable {
            holes: [found],
            text: "Can't index a `«found»` with `[ ]`",
            help: ["Use `[ ]` only on a `List`."],
        }
        IndexNotNumber {
            holes: [found],
            text: "A list index must be a `number`, and this is a `«found»`",
            help: ["Pass a `number` inside `[ ]`."],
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
    T026 {
        BooleanAsText {
            holes: [attribute],
            text: "`«attribute»` takes a text, and this is a `boolean`",
            help: [
                "To have one text or another, write both, for example: `«attribute»=@{if (open) \"yes\" else \"no\"}`.",
                "To leave it out sometimes, use `null`, for example: `«attribute»=@{if (open) \"yes\" else null}`.",
            ],
        }
        Class {
            holes: [found],
            text: "`class` takes a text, and this is a `«found»`",
            help: [
                "To add a class only sometimes, write `class:` and its name, for example: `class:open=@{open}`.",
                "To put several together, write one text, for example: `class=\"card @{size}\"`.",
            ],
        }
        NotAText {
            holes: [attribute, found],
            text: "`«attribute»` takes a text or a number, and this is a `«found»`",
            help: [
                "To use one part of it, name that part, for example: `user.name`.",
                "For a date or an amount of money, use `format`, for example: `format.money(price)`.",
                "For one of several cases, say the text for each with `match`.",
            ],
        }
        NotASource {
            holes: [attribute, found],
            text: "`«attribute»` takes an address, an imported file or an `Upload`, and this is a `«found»`",
            help: [
                "For a file of your project, import it, for example: `import hero from \"./hero.jpg\"`, then write `«attribute»=@{hero}`.",
                "For a path of your app, write it as text, for example: `«attribute»=\"/photos/@{id}.jpg\"`.",
            ],
        }
        FormAction {
            holes: [found],
            text: "`action` on a `<form>` takes the form that `formFor` gives, and this is a `«found»`",
            help: ["Make the form first, for example: `Form<NewTodo, Todo, AddError> form = formFor(addTodo)`, then write `action=@{form}`."],
        }
        Private {
            holes: [attribute, found],
            text: "`«attribute»` ends up in the page's HTML, and this is a `«found»`",
            help: [
                "To show it to the person it belongs to, say why, for example: `@{user.email.reveal(\"shown on their own profile\")}`.",
                "To let someone type it, bind it to an input, for example: `<input type=\"password\" field=@{form.password} />`.",
            ],
        }
        NotAFunction {
            holes: [event, found],
            text: "`«event»` takes a function, and this is a `«found»`",
            help: [
                "A call like `add()` runs right away, not when it's clicked. Write it without the `( )`, for example: `«event»=@{add}`.",
                "With a value to pass, write an arrow in front, for example: `«event»=@{() => add(1)}`.",
            ],
        }
        HandlerParameters {
            holes: [found],
            text: "A handler takes the event or nothing, and this one takes «found»",
            help: ["Call it from a lambda, for example: `on:click=@{() => move(1, 2)}`."],
        }
        NothingChosen {
            holes: [expected],
            text: "`value=\"\"` stands for nothing chosen, and `«expected»` has no `null`",
            help: [
                "Write the variable's type with a `?`: `«expected»?`.",
                "Or give this option a value, for example: `value=@{Red}`.",
            ],
        }
        NotARef {
            holes: [],
            text: "`ref` takes the name of a `ref` that this component declares",
            help: ["Declare one at the top of the component, for example: `ref dom.HTMLInputElement box`. Then write `ref=@{box}`."],
        }
        SetByLaros {
            holes: [attribute],
            text: "Laros sets `«attribute»` by itself while a newer value is on its way, so you can't write it",
            help: ["To style the wait, use it in your styles, for example: `[«attribute»] { opacity: 0.6 }`."],
        }
        FromTheSettings {
            holes: [attribute],
            text: "Laros writes the `«attribute»` of `<html>` by itself, from the language of your app",
            help: [
                "Take this one out.",
                "To choose the language, write it in the `config` of `app.config.lr`, for example: `locales { default: \"hi\" }`.",
            ],
        }
        OffInQuotes {
            holes: [attribute],
            text: "`«attribute»` is on as soon as it's there, also with `\"false\"`",
            help: ["Take it out, or give it a value, for example: `«attribute»=@{saving}`."],
        }
    }
    T027 {
        OtherType {
            holes: [control, expected, found],
            text: "`field` on `«control»` needs a `«expected»`, and this is a `«found»`",
            help: ["Change the variable's type to `«expected»`, or use a control that gives a `«found»`."],
        }
        PasswordInTheOpen {
            holes: [],
            text: "This box shows what's typed, and `field` holds a `Password`",
            help: [
                "To hide it, write `type=\"password\"`.",
                "For a one-time code, write `autocomplete=\"one-time-code\"`.",
            ],
        }
        NotAControl {
            holes: [tag],
            text: "`field` goes on an `<input>`, a `<select>` or a `<textarea>`, and this is a `<«tag»>`",
            help: ["Move it to the control inside."],
        }
        NoVariable {
            holes: [],
            text: "`field` needs a variable that it can change",
            help: ["Write its name in `@{ }`, for example: `field=@{title}`."],
        }
    }
    T028 {
        NotShown {
            holes: [found],
            text: "`@{ }` can't show a `«found»`",
            help: ["Show a part of it that's a text or a number, for example: `@{user.name}`."],
        }
        HasText {
            holes: [found, shown],
            text: "`@{ }` can't show a `«found»`",
            help: ["Show its text: `@{«shown».text}`."],
        }
        MaybeNull {
            holes: [shown, ty, instead],
            text: "`«shown»` is a `«ty»`, so it may be `null`, and `@{ }` can't show `null`",
            help: [
                "To show nothing then, add `?? «instead»`, for example: `@{user.nickname ?? «instead»}`.",
                "To show something else, test it first, for example: `@if (nickname != null) { … }`.",
            ],
        }
        MaybeNullToTest {
            holes: [shown, ty],
            text: "`«shown»` is a `«ty»`, so it may be `null`, and `@{ }` can't show `null`",
            help: ["Test it first, for example: `@if (nickname != null) { … }`."],
        }
        NeedsFormat {
            holes: [found, function],
            text: "`@{ }` can't show a `«found»` by itself",
            help: ["Say how it should look: `@{format.«function»(…)}`."],
        }
        BooleanShown {
            holes: [],
            text: "`@{ }` can't show a `boolean`",
            help: ["Write what each means, for example: `@{if (done) \"yes\" else \"no\"}`."],
        }
        FunctionShown {
            holes: [],
            text: "`@{ }` can't show a function",
            help: ["Call it, for example: `@{total()}`."],
        }
        CaseShown {
            holes: [found],
            text: "`@{ }` can't show a `«found»`",
            help: ["Write a text for each case, for example: `@{if (plan is Free) \"Free\" else \"Pro\"}`."],
        }
        ListOfTags {
            holes: [],
            text: "`@{ }` can't show a list of tags",
            help: ["Write a loop in the markup, for example: `@for (Item item of items; key item.id) { <li>@{item.name}</li> }`."],
        }
        NotOnItsOwn {
            holes: [found],
            text: "A `«found»` on a line of its own isn't shown",
            help: [
                "To show it, put it in a tag, for example: `<p>@{count}</p>`.",
                "Otherwise take it out.",
            ],
        }
        TagNotUsed {
            holes: [],
            text: "Nothing shows this tag",
            help: ["A function gives only its last value. Put both in one `<div>`, or take this one out."],
        }
    }
    T029 {
        NearElement {
            holes: [tag, near],
            text: "There's no element called `<«tag»>`",
            help: ["Did you mean `<«near»>`?", "An element of your own has a `-` in its name."],
        }
        ComponentInLowercase {
            holes: [tag, component],
            text: "There's no element called `<«tag»>`",
            help: [
                "A component starts with a capital letter: `<«component»>`.",
                "An element of your own has a `-` in its name.",
            ],
        }
        // `kind` has its article: a record, a union.
        NotAComponent {
            holes: [name, kind],
            text: "`«name»` is «kind», not a component",
            help: [
                "To show something with a tag, make a component for it, for example: `component «name»Card(string title) { … }`.",
                "To use an element of HTML, write it in lowercase, for example: `<p>`.",
            ],
        }
        NoSuchElement {
            holes: [tag],
            text: "There's no element called `<«tag»>`",
            help: ["An element of your own has a `-` in its name."],
        }
        FromAPackage {
            holes: [tag, from],
            text: "`«tag»` comes from `«from»`, and a tag takes only a component written in Laros",
            help: [
                "Components of React and Vue don't run in Laros. Write one of your own instead, for example: `component «tag»() { … }`.",
                "A plain JavaScript library does run, in a component of your own: `ref dom.HTMLCanvasElement canvas` is the element, `mount Chart chart = Chart(canvas, options)` makes the chart, and an `effect { … }` gives it new data.",
            ],
        }
        Script {
            holes: [],
            text: "Markup can't hold a `<script>`",
            help: [
                "Run browser code in a `mount`, an `effect` or an `on:` handler.",
                "For another company's script, use its npm package.",
            ],
        }
        Style {
            holes: [],
            text: "Markup can't hold a `<style>`",
            help: ["Move these rules into the `style` block of this component."],
        }
        Stylesheet {
            holes: [],
            text: "Markup can't hold a stylesheet `<link>`",
            help: ["Import the CSS in this file, for example: `import \"leaflet/dist/leaflet.css\"`."],
        }
        OnlyInTheRootLayout {
            holes: [tag],
            text: "`<«tag»>` only works in the layout around every page, `routes/layout.lr`",
            help: [
                "Laros writes it by itself, so take this one out.",
                "To give it an attribute, write it in that layout, for example: `<«tag» data-theme=@{theme}>`.",
            ],
        }
        NoSuchEvent {
            holes: [event, near],
            text: "There's no event called `«event»`",
            help: ["Did you mean `on:«near»`?"],
        }
        // An action and a form have it.
        DoneIsNoEvent {
            holes: [],
            text: "There's no event called `done`",
            help: ["To run code when a save succeeds, give the action or the form an `onDone:`, for example: `formFor(addNote, onDone: (Note note) => last = note.id)`."],
        }
    }
    T032 {
        GoesStale {
            holes: [name, read, line],
            text: "`«name»` reads `«read»`, which can change, so it would go stale",
            help: ["Declare it with `derived`: `derived «line» = …`."],
        }
        UrlDefault {
            holes: [name, read],
            text: "The first value of `«name»` can't come from `«read»`, which can change",
            help: [
                "Write a fixed value, for example: `url mut string q = \"\"`.",
                "Or leave it out, and put a `?` behind the type, for example: `url mut string? q`.",
            ],
        }
    }
    T039 {
        LeadsNowhere {
            holes: [address, path],
            text: "`«address»` doesn't say where it leads from",
            help: [
                "For a page of your app, begin with a `/`, for example: `/«path»`.",
                "For another site, write all of it, for example: `https://example.com`.",
            ],
        }
        OneValue {
            holes: [],
            text: "This address is one value, so it doesn't go in quotes",
            help: [
                "Write it without them, for example: `href=@{link}`.",
                "If it's a text, make a `Link` of it first, for example: `Link.parse(text)`.",
            ],
        }
        RunsCode {
            holes: [],
            text: "A link can't run code",
            help: ["To do something on a click, use a button: `<button on:click=@{save}>`."],
        }
        PersonalData {
            holes: [],
            text: "This address would have personal data in it, and everyone who sees the link can read it",
            help: [
                "Use something that says nothing about the person, like an id, for example: `/members/@{user.id}`.",
                "If it has to be in there, say why, for example: `@{user.email.reveal(\"…\")}`.",
            ],
        }
    }
    T040 {
        Unreadable {
            holes: [text, r#type, example],
            text: "Laros can't read `«text»` as the `«type»` that goes here",
            help: ["Write it like this: `\"«example»\"`."],
        }
        PathForUrl {
            holes: [path],
            text: "`«path»` is a path, and a `Url` is the whole address of a site",
            help: [
                "For another site, write all of it, for example: `https://example.com«path»`.",
                "For a file or a page of your app, a `Link` holds the path. `http.browser` takes one, and `http` on a server doesn't.",
            ],
        }
        UrlScheme {
            holes: [scheme],
            text: "A `Url` starts with `https://` or `http://`, and this one with `«scheme»:`",
            help: [
                "Write the whole address of a website, for example: `https://example.com`.",
                "For an address like `mailto:hi@example.com`, use a `Link` instead of a `Url`.",
            ],
        }
        UrlFromValue {
            holes: [],
            text: "A `Url` in quotes starts with `https://` or `http://` written out, and not with a value",
            help: [
                "To add a path to an address that you have, use `with`, for example: `base.with(path: \"/v1/orders\")`.",
                "To read a whole address from a text, write `Url.parse(text)`, which is `null` when it isn't one.",
            ],
        }
        NearRole {
            holes: [name, near],
            text: "There's no role called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        NoRole {
            holes: [name],
            text: "There's no role called `«name»`",
            help: [
                "Write the role that the element has, for example: `button`, `link` or `heading`.",
                "An `<input>` for text is a `textbox`, a `<select>` is a `combobox`, and an `<img>` is an `img`.",
            ],
        }
        NearZone {
            holes: [name, near],
            text: "There's no time zone called `«name»`",
            help: [
                "Did you mean `«near»`?",
                "If your city has none of its own, write the one that its clocks follow, for example: `Asia/Kolkata` for Mumbai.",
            ],
        }
        NoZone {
            holes: [name],
            text: "There's no time zone called `«name»`",
            help: [
                "Write its area and a big city in it, for example: `America/New_York` or `Asia/Kolkata`.",
                "For the time that servers use, write `UTC`.",
            ],
        }
        Month {
            holes: [month],
            text: "There's no month «month»",
            help: ["The year comes first, then the month, then the day, for example: `2026-10-03` is 3 October."],
        }
        Day {
            holes: [date, days],
            text: "`«date»` doesn't exist, because that month has «days» days",
            help: ["Write a day from 01 to «days»."],
        }
        Time {
            holes: [time],
            text: "There's no time «time»",
            help: ["Hours go from 00 to 23, and minutes and seconds from 00 to 59, for example: `09:30`."],
        }
        PatternSetOpen {
            holes: [],
            text: "The `[` in this pattern is never closed",
            help: [
                "If it starts a set of characters, write `]` where the set ends, for example: `regex(\"^[a-z]+$\")`.",
                "To look for a `[` itself, write `\\\\[`.",
            ],
        }
        PatternGroupOpen {
            holes: [],
            text: "The `(` in this pattern is never closed",
            help: [
                "If it starts a group, write `)` where the group ends, for example: `regex(\"^(ab)+$\")`.",
                "To look for a `(` itself, write `\\\\(`.",
            ],
        }
        PatternClosesNothing {
            holes: [sign],
            text: "This pattern has a `«sign»` that closes nothing",
            help: [
                "If it's left over, take it out.",
                "To look for a `«sign»` itself, write `\\\\«sign»`.",
            ],
        }
        PatternNothingToRepeat {
            holes: [sign],
            text: "The `«sign»` in this pattern has nothing in front of it that can repeat",
            help: [
                "To allow any text there, write a `.` in front: `.«sign»`.",
                "To look for a `«sign»` itself, write `\\\\«sign»`.",
            ],
        }
        PatternBrace {
            holes: [],
            text: "A `{` in a pattern needs the number of times that something repeats",
            help: [
                "For exactly four digits, for example, write: `regex(\"^\\\\d{4}$\")`.",
                "To look for a `{` itself, write `\\\\{`, and `\\\\}` for the other one.",
            ],
        }
        PatternBackslash {
            holes: [behind],
            text: "`\\\\«behind»` doesn't mean anything in a pattern",
            help: ["To look for a `«behind»` itself, write it without the backslashes."],
        }
        PatternRangeWithSet {
            holes: [set],
            text: "`«set»` stands for many characters, so a `-` next to it can't make a range",
            help: ["To look for a `-` itself, put it last in the `[ ]`, for example: `[\\\\w.-]`."],
        }
        // `[a-Z]`.
        PatternLetters {
            holes: [range],
            text: "`«range»` doesn't work in a pattern, because capital letters come before small ones",
            help: ["For all letters, write both: `a-zA-Z`."],
        }
        PatternRangeBackwards {
            holes: [range, turned],
            text: "`«range»` is the wrong way round in a pattern",
            help: [
                "If you mean everything from one to the other, start with the one that comes first: `«turned»`.",
                "To look for a `-` itself, write `\\\\-`.",
            ],
        }
        PatternUnreadable {
            holes: [rest],
            text: "Laros can't read this pattern from `«rest»` on",
            help: [
                "If it comes from another language, look up how JavaScript writes that part. Patterns in Laros are the same as in JavaScript.",
                "To look for a sign itself, write `\\\\` in front of it, for example: `\\\\(`.",
            ],
        }
    }
    T041 {
        holes: [currency],
        text: "`«currency»` isn't used any more, and this makes a new amount in it",
        help: [
            "To make an amount in today's money, use a currency that's still used, for example: `Money(500, Eur)`.",
            "If you do need the old one, say why, in front of the function or the constant that this is in: `@allow(withdrawnCurrency, \"your reason\")`.",
        ],
    }
    T042 {
        Json {
            holes: [what, verb],
            text: "«what» can't be «verb»",
            help: ["Only data can, like a `string`, a `number`, a date, a record or a list of those."],
        }
        JsonField {
            holes: [ty, verb, field, inner],
            text: "`«ty»` can't be «verb», because the field `«field»` is «inner»",
            help: ["Leave `«field»` out, for example with a record that has only the fields you need."],
        }
        Text {
            holes: [what, place],
            text: "«what» has no text form, so it can't be «place»",
            help: ["Use what can be written as one text, like an id, a `number`, a date or a union whose cases hold nothing."],
        }
        Amount {
            holes: [place],
            text: "An amount of money has no text form, so it can't be «place»",
            help: ["Take the amount as a `string`, and make it with `Money.of`, for example: `Money.of(input.price, Inr)`."],
        }
        ListInAForm {
            holes: [field, item],
            text: "The field `«field»` of a form can't be a list",
            help: ["For a group of checkboxes, use a `Set`, for example: `Set<«item»> «field»`."],
        }
    }
    T043 {
        Kept {
            holes: [name, what, field],
            text: "`«name»` is «what», and its type holds a `Password`, which lives only in a form until it's sent",
            help: ["Bind the input to a form field instead: `field=@{form.«field»}`."],
        }
        KeptByATag {
            holes: [component, name, param, what],
            text: "`«component»` keeps `«name»` as state, and here `«param»` is «what», which lives only in a form until it's sent",
            help: ["Pass `«component»` a value that isn't a `Password`, or bind the input to a form field."],
        }
    }
    T045 {
        holes: [],
        text: "This type is too large: it has more than 10,000 parts",
        help: ["Take a type parameter out of the types that it's made of."],
    }
}
