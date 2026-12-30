//! Signs between values, `[ ]`, what a `for` loops over, and `None` and `True`.

messages! {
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
                "To see if two names hold the same function or object, use `same(a, b)`.",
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
        NotOfNoBool {
            holes: [found],
            text: "`!` takes a `boolean`, and this is a `«found»`",
            help: ["Say what you mean, for example: `name == null`, `names.isEmpty` or `count == 0`."],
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
    T024 {
        // `counts[word] += 1`
        NothingToStartWith {
            holes: [entry, sign, start, value],
            text: "There may be no `«entry»` yet, so `«sign»=` has nothing to start with",
            help: ["Say what to start with: `«entry» = («entry» ?? «start») «sign» «value»`."],
        }
        // `users[id].name = "Asha"`
        PartOfARecord {
            holes: [entry],
            text: "There may be no `«entry»`, so a part of it can't change on its own",
            help: ["Put it in a variable first, and then set the whole entry, for example: `User? user = «entry»`, then `if (user != null) { «entry» = user.with(age: 1) }`."],
        }
        // `groups[key].append(item)`
        PartOfAList {
            holes: [entry],
            text: "There may be no `«entry»` yet, and so no list to change",
            help: ["Say what to start with, for example: `«entry» = («entry» ?? []).appended(item)`."],
        }
        // `grid[row][column] = 1`
        PartOfAMap {
            holes: [entry],
            text: "There may be no `«entry»` yet, and so no map to change",
            help: ["Say what to start with, for example: `«entry» = («entry» ?? {}).with(key, value)`."],
        }
        // `prices[name] = 1`
        MaybeNull {
            holes: [found],
            text: "This is a `«found»`, so it may be `null`, and then there's nothing to change",
            help: ["Test it first, for example: `if (prices != null) { prices[name] = 1 }`."],
        }
        NotIndexable {
            holes: [found],
            text: "Can't index a `«found»` with `[ ]`",
            help: ["Use `[ ]` only on a `List` or a `Map`."],
        }
        ItemOfTuple {
            holes: [found],
            text: "This is a `«found»`, and Laros has no tuples, so `[ ]` can't read one item of it",
            help: ["Hold it as a record of yours with a field for each item, in the same order, for example: `record Counted { string name; number count }`."],
        }
        IndexNotNumber {
            holes: [found],
            text: "A list index must be a `number`, and this is a `«found»`",
            help: ["Pass a `number` inside `[ ]`."],
        }
    }
}
