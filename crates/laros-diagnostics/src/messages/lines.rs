//! Lines. What stands on one, and where one may stand.

messages! {
    F040 {
        holes: [call, whose, fix],
        text: "a file's top level runs only setup statements, and «call» is «whose», not a package's",
        help: ["«fix»."],
    }
    F041 {
        holes: [file],
        text: "«file» takes no setup statements",
        help: ["Write it in the function that needs it."],
    }
    S024 {
        holes: [text, fix],
        unsaid: "«text» «fix»",
        text: "This looks like text for the page, but only code can stand here",
        help: [
            "To show it on the page, put it in a tag, for example: `<p>Hello there</p>`.",
            "To show it without a tag, put it in quotes: `\"Hello there\"`.",
        ],
    }
    S026 {
        holes: [],
        text: "this @else doesn't follow an @if block, so there's nothing for it to continue",
        help: ["Write `else` after the closing } of an @if, with no text between them. To show the text \"@else\", write `\\@else`."],
    }
    S031 {
        holes: [found],
        text: "a @{ } block holds constants and then its value, so `«found»` can't stand here. Code inside markup can't change variables",
        help: ["Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}."],
    }
    S072 {
        holes: [found, fix],
        text: "a file's top level holds declarations and setup statements, so `«found»` can't stand here",
        help: ["«fix»"],
    }
    S075 {
        holes: [],
        text: "This `else` doesn't belong to an `if`",
        help: ["Write it right after the `}` of its `if`, with nothing in between."],
    }
    S092 {
        holes: [found],
        text: "a @{ } block holds constants and then its value, so `«found»` can't stand here",
        help: ["Leave only constants in the block, then the value it inserts."],
    }
    S130 {
        holes: [],
        text: "this else follows the last else of its @if, so there's nothing for it to continue",
        help: ["Put its block before the last `else { … }`, or remove it. To show the text \"else\", write `@{\"else\"}`."],
    }
    S157 {
        holes: [word],
        text: "`«word»` can't stand in a body: only a file's top level holds it",
        help: ["Move it out of the body, to the file's top level."],
    }
    S180 {
        holes: [whose, fix],
        text: "«whose»'s body has no `return`: its markup stands in it",
        help: ["«fix»"],
    }
    S182 {
        holes: [fix],
        unsaid: "«fix»",
        text: "You can only make one variable at a time",
        help: ["Write a line for each, with its own type, for example: `number width = 5` and below it `number height = 3`."],
    }
    S184 {
        holes: [fix],
        text: "an `after response` block has no `return`: it runs once the answer has gone",
        help: ["«fix»"],
    }
    S195 {
        Counter {
            holes: [],
            text: "Laros doesn't have this kind of loop",
            help: [
                "To go through a list, take one item at a time, for example: `for (string name of names) { … }`.",
                "To count, go through the numbers, for example: `for (number i of List.range(0, 10)) { … }`. That gives you 0 to 9. For 9 to 0, write `List.range(0, 10).reversed()`.",
                "For anything else, use a `while` and change the number yourself, for example: `while (i < 10) { i += 2 }`. Above it, write `mut number i = 0`.",
            ],
        }
        CounterInPageText {
            holes: [word],
            text: "Laros doesn't have this kind of loop",
            help: [
                "To go through a list, take one item at a time, for example: `«word» (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }`.",
                "To count, go through the numbers, for example: `«word» (number i of List.range(0, 10); key i) { <li>@{i}</li> }`. That gives you 0 to 9.",
            ],
        }
        In {
            holes: [],
            text: "A loop needs parentheses, a type for each item and the word `of`",
            help: [
                "To go through a list, take one item at a time, for example: `for (string name of names) { … }`.",
                "To go through the keys of a map, for example: `for (string key of prices.keys) { … }`.",
                "To count, for example: `for (number i of List.range(0, 3)) { … }`. That gives you 0, 1 and 2.",
            ],
            quick_fix: 0 => "writes `of`, where only that is wrong",
        }
        InPageText {
            holes: [word],
            text: "A loop that shows tags needs parentheses, a type for each item, the word `of` and a `key`",
            help: [
                "To go through a list, for example: `«word» (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }`.",
                "To count, for example: `«word» (number i of List.range(0, 3); key i) { <li>@{i}</li> }`. That gives you 0, 1 and 2.",
            ],
        }
        ItemWithConst {
            holes: [word],
            text: "Each item of a loop needs a type in front of its name",
            help: ["Put it there in place of `«word»`, for example: `for (string name of names) { … }`."],
        }
        ItemWithoutAType {
            holes: [],
            text: "Each item of a loop needs a type in front of its name",
            help: ["Put it there, for example: `for (string name of names) { … }`."],
        }
    }
}
