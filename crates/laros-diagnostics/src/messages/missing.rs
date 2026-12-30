//! Something that's missing. What Laros expects where something else stands, or nothing.

messages! {
    S020 {
        Bracket {
            holes: [missing, place],
            text: "There should be a `«missing»` «place»",
            help: ["Add it there."],
            quick_fix: 0 => "writes it",
        }
        Comma {
            holes: [place],
            text: "There should be a comma «place»",
            help: ["Add a `,` between the two."],
            quick_fix: 0 => "writes `,`",
        }
        CommaOrNewLine {
            holes: [place],
            text: "There should be a comma «place»",
            help: ["Add a `,` between the two, or put the second one on a line of its own."],
            quick_fix: 0 => "writes `,`",
        }
        Colon {
            holes: [place],
            text: "There should be a `:` «place»",
            help: ["Add it between the two."],
            quick_fix: 0 => "writes `:`",
        }
        Arrow {
            holes: [place],
            text: "There should be an arrow «place»",
            help: ["Write `=>` between the case and what it gives back, for example: `1 => \"one\"`."],
            quick_fix: 0 => "writes `=>`",
        }
        Word {
            holes: [word, place],
            text: "The word `«word»` is missing «place»",
            help: ["Add it there."],
            quick_fix: 0 => "writes `«word»`",
        }
        Instead {
            holes: [right, wrong],
            text: "This should be `«right»`, not `«wrong»`",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "writes `«right»`",
        }
        Name {
            holes: [kind, example],
            text: "This `«kind»` doesn't have a name",
            help: ["Write one, for example: `«example»`."],
        }
        NameForEverything {
            holes: [],
            text: "This `*` needs a name",
            help: ["To import everything, give it a name, for example: `import * as api from \"~/lib/api\"`."],
        }
        NameAfterAType {
            holes: [kind],
            text: "This «kind» only has a type, and no name",
            help: ["Write a name after the type, for example: `string title`."],
        }
        NameInFrontOfAColon {
            holes: [],
            text: "There should be a name in front of this `:`",
            help: [
                "If you haven't finished the line, write the name, for example: `count: 1`.",
                "If the `:` is left over, take it out.",
            ],
        }
        AfterADot {
            holes: [before],
            text: "Something is missing after this `.`",
            help: [
                "To use something that «before» has, write its name after the dot, for example: `user.name`.",
                "If you don't need the dot, take it out.",
            ],
        }
        Path {
            holes: [],
            text: "This `import` doesn't say where to get it from",
            help: [
                "To import from a file of your own, write its path in quotes, for example: `import { greet } from \"~/lib/greetings\"`.",
                "To import from a package, write the package's name in quotes, for example: `import { nanoid } from \"nanoid\"`.",
            ],
        }
        ContentPath {
            holes: [],
            text: "This `collection` doesn't say where its files are",
            help: ["Write that in quotes after its name, for example: `collection Posts from \"posts/*.md\"`."],
        }
        Leftover {
            holes: [found],
            text: "«found» doesn't fit here",
            help: [
                "If it's left over, take it out.",
                "If something is missing in front of it, write that first.",
            ],
            quick_fix: 0 => "takes it out",
        }
        MutInFrontOfAParameter {
            holes: [],
            text: "You can't change a parameter, so it can't have a `mut`",
            help: [
                "If it stays the same, take the `mut` out.",
                "To change it in the function, copy it into a variable first, for example: `mut number total = price`.",
            ],
            quick_fix: 0 => "takes it out",
        }
        AttributeOnAParameter {
            holes: [],
            text: "A parameter can't have an attribute",
            help: [
                "To check a value, put it in a record, whose fields can have them, for example: `record NewUser { @length(max: 50) string name }`. Then take a `NewUser` here.",
                "If you don't need it, take it out.",
            ],
            quick_fix: 1 => "takes it out",
        }
    }
    S065 {
        Value {
            holes: [sign, what],
            text: "There should be a «what» after this `«sign»`",
            help: [
                "If you haven't finished the line, write the «what».",
                "If the `«sign»` is left over, take it out.",
            ],
        }
        // `List<string> => …` in a pattern, where only `List` can stand alone.
        NameBehindAType {
            holes: [ty, case],
            text: "There should be a name after this `«ty»`",
            help: [
                "Give the value a name, for example: `«ty» value`.",
                "If you don't need it, write just `«case»`.",
            ],
        }
        Percentage {
            holes: [digits],
            text: "There should be a value after this `%`",
            help: [
                "To write a percentage, use `pct`: `«digits»pct`.",
                "To get the rest of a division, write the second number, for example: `count % 2`.",
            ],
            quick_fix: 0 => "writes `«digits»pct`",
        }
        Test {
            holes: [word, example],
            text: "There's nothing in the parentheses of this `«word»`",
            help: ["Write its test there, for example: `«example»`."],
        }
        Index {
            holes: [],
            text: "There's nothing in these square brackets",
            help: ["Write the position of the item you want, for example: `items[0]`."],
        }
        ValueOfAMatch {
            holes: [],
            text: "There's nothing in the parentheses of this `match`",
            help: ["Write the value there that it should look at, for example: `match (count) { … }`."],
        }
        ValueOfAnIf {
            holes: [],
            text: "This `if` gives you a value, but there's none after its test",
            help: ["Write it there, for example: `if (done) \"yes\" else \"no\"`."],
        }
        ValueInPage {
            holes: [],
            text: "There's nothing in this `@{ }`",
            help: [
                "To insert a value, write it between the braces, for example: `@{name}`.",
                "If you don't need it, take it out.",
            ],
            quick_fix: 1 => "takes it out",
        }
        NameInQuotes {
            holes: [],
            text: "There's nothing in these quotes",
            help: ["Write the name of what you want to import, for example: `import { \"$t\" as translate } from \"some-package\"`."],
        }
        Mock {
            holes: [],
            text: "This `mock` doesn't say which function it stands in for",
            help: ["Write its name, and what it gives back, for example: `mock api.fetch => \"done\"`."],
        }
    }
    S067 {
        BlockBehindACall {
            holes: [],
            text: "A function can't take a block like this",
            help: [
                "Give it the block as a lambda, as the last thing between its parentheses, for example: `retry(3, () => { save() })`.",
                "If you meant a word of Laros that takes a block, like `if` or `every`, check its spelling.",
            ],
        }
        CommaBetweenValues {
            holes: [],
            text: "A comma can't join two values here",
            help: [
                "To keep both, put them in a list, for example: `[width, height]`.",
                "To keep two different things, like a text and a number, put them in a record.",
                "If you only need one, take out the other one and the comma.",
            ],
        }
        TwoThings {
            holes: [],
            text: "There are two things on this line, with nothing between them",
            help: [
                "If they have nothing to do with each other, move this one to the next line, or write a `;` between the two.",
                "If they're meant to be one value, something is missing between them, like a `+`, or the parentheses of a call, for example: `log.info(\"saved\")`.",
            ],
            quick_fix: 0 => "starts a new line there",
        }
        // The same among the cases of a `match`, where it can only be the next one.
        TwoCases {
            holes: [],
            text: "There are two cases on this line, with nothing between them",
            help: ["Put each case on a line of its own, or write a `;` between them."],
            quick_fix: 0 => "starts a new line there",
        }
        Comma {
            holes: [],
            text: "A comma can't join two things to do",
            help: ["Write each one on a line of its own, or put a `;` in place of the comma."],
        }
    }
    // The rows differ in what the line has already: a `mut`, or a type with a `?`.
    S085 {
        Plain {
            holes: [name, example],
            text: "`«name»` doesn't have a value yet",
            help: [
                "To make it now, give it a value to start with, for example: `«example»`.",
                "If the value comes later, write `mut` as well, so that it can change, for example: `mut number count = 0`.",
                "If there may be no value at all, put a `?` behind the type, for example: `string? label = null`.",
            ],
            quick_fix: 0 => "writes the empty value of its type: `0`, `\"\"`, `false`, `[]`, `null` and so on; none for a type that has no empty one",
        }
        // Or no `mut` can stand there, as at the top of a file or behind a `mount`.
        Mut {
            holes: [name, example],
            text: "`«name»` doesn't have a value yet",
            help: [
                "To make it now, give it a value to start with, for example: `«example»`.",
                "If there may be no value at all, put a `?` behind the type, for example: `string? label = null`.",
            ],
            quick_fix: 0 => "writes the empty value of its type: `0`, `\"\"`, `false`, `[]`, `null` and so on; none for a type that has no empty one",
        }
        Nullable {
            holes: [name, example],
            text: "`«name»` doesn't have a value yet",
            help: [
                "To make it now, give it a value to start with, for example: `«example»`.",
                "If the value comes later, write `mut` as well, so that it can change, for example: `mut number count = 0`.",
            ],
            quick_fix: 0 => "writes `null`",
        }
        MutAndNullable {
            holes: [name, example],
            text: "`«name»` doesn't have a value yet",
            help: ["To make it now, give it a value to start with, for example: `«example»`."],
            quick_fix: 0 => "writes `null`",
        }
    }
    S194 {
        BracesAroundABlock {
            holes: [word, example],
            text: "`«word»` always needs braces, even around a single line",
            help: ["Put them around what it runs, for example: `«example»`."],
            quick_fix: 0 => "writes both braces, where the block is the rest of the line",
        }
        ParenthesesAroundATest {
            holes: [word],
            text: "`«word»` needs parentheses around its test",
            help: ["Put them around the test, for example: `«word» (count > 1) { … }`."],
            quick_fix: 0 => "writes both parentheses",
        }
        ParenthesesAroundAValue {
            holes: [word],
            text: "`«word»` needs parentheses around its value",
            help: ["Put them there, for example: `«word» (count) { … }`."],
            quick_fix: 0 => "writes both parentheses",
        }
        PartlyInParentheses {
            holes: [word],
            text: "`«word»` needs parentheses around its whole test, not only around a part of it",
            help: ["Put a second pair around all of it, for example: `«word» ((open || ready) && count > 1) { … }`."],
            quick_fix: 0 => "writes the second pair",
        }
        BracesAroundFields {
            holes: [],
            text: "A `record` has its fields in braces, not in parentheses",
            help: ["Write each one with its type in front, for example: `record Point { number x; number y }`."],
        }
    }
}
