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
        holes: [],
        text: "This looks like text for the page, but only code can stand here",
        help: [
            "To show it on the page, put it in a tag, for example: `<p>Hello there</p>`.",
            "To show it without a tag, put it in quotes: `\"Hello there\"`.",
        ],
    }
    S031 {
        Change {
            holes: [],
            text: "You can't change a variable while the page is being shown",
            help: [
                "To change it on a click or while someone types, write an arrow in front, for example: `on:click=@{() => open = true}`.",
                "To work something out, do it above the tags, and show only the result here, for example: `@{total}`.",
            ],
        }
        ChangeInAnEvent {
            holes: [event],
            text: "This would change the variable right away, and not wait for `«event»`",
            help: ["Write an arrow in front, for example: `«event»=@{() => open = true}`."],
        }
        Loop {
            holes: [],
            text: "An `@{ }` shows a value, so it can't hold a loop",
            help: ["To repeat something for each item, use `@for`, for example: `@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }`."],
        }
        Other {
            holes: [],
            text: "An `@{ }` shows a value, so it can't hold this",
            help: ["To work something out, do it above the tags, and show only the result here, for example: `@{total}`."],
        }
    }
    S072 {
        holes: [found, fix],
        text: "a file's top level holds declarations and setup statements, so `«found»` can't stand here",
        help: ["«fix»"],
    }
    S075 {
        Alone {
            holes: [],
            text: "This `else` doesn't belong to an `if`",
            help: ["Write it right after the `}` of its `if`, with nothing in between."],
        }
        Second {
            holes: [],
            text: "There's an `else` in front of this one already, and an `if` can only have one",
            help: [
                "To test something else, write `else if` with its test, and put it above the last `else`, for example: `else if (count > 1) { … }`.",
                "If it belongs to another `if`, write it right after the `}` of that one.",
            ],
        }
        SecondInPageText {
            holes: [],
            text: "There's an `else` in front of this one already, and an `@if` can only have one",
            help: [
                "To test something else, write `else if` with its test, and put it above the last `else`, for example: `else if (count > 1) { … }`.",
                "To show the word itself on the page, write `@{\"else\"}`.",
            ],
        }
        WithAnAtSign {
            holes: [],
            text: "This `@else` doesn't belong to an `@if`",
            help: [
                "If it goes with an `@if`, write `else` right after that one's `}`, with nothing in between and no `@`.",
                "To show it on the page as it is, put a `\\` in front of it, and of each brace behind it: `\\@else`, `\\{` and `\\}`.",
            ],
        }
    }
    S157 {
        Declaration {
            holes: [word],
            text: "`«word»` only works at the top level of a file, not inside something else",
            help: ["Move it out, above or below what it's in now."],
        }
        Import {
            holes: [],
            text: "`import` only works at the top level of a file, not inside something else",
            help: ["Move it to the top of the file."],
        }
        Export {
            holes: [word],
            text: "`«word»` only works at the top level of a file, not inside something else",
            help: ["Take it out."],
            quick_fix: 0 => "takes it out",
        }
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
