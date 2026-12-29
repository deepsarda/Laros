//! Lines. What stands on one, and where one may stand.

messages! {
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
        ToDo {
            holes: [],
            text: "This stands outside of any function, so Laros wouldn't know when to run it",
            help: [
                "To run it when something happens, put it in a function, for example: `function void start() { … }`, and call that one.",
                "To run it when a component shows up on the page, put it in an `effect` there, for example: `effect { … }`. It runs again whenever something it uses changes.",
            ],
        }
        ToDoOnTheServer {
            holes: [],
            text: "This stands outside of any function, so Laros wouldn't know when to run it",
            help: [
                "To run it when something happens, put it in a function, for example: `function void start() { … }`, and call that one.",
                "To run it at certain times, put it in a function with `@schedule` in a server file, for example: `@schedule(\"0 2 * * *\") function void cleanUp() { … }`. That one runs every night at 2.",
            ],
        }
        Package {
            holes: [],
            text: "You can't set up a package at the top of this kind of file",
            help: [
                "To set it up for the browser, move the line to the top of the file of a component, a page, a layout or a store, or of a file that ends in `.client.lr`.",
                "To use the package here, put the line in the function that needs it.",
            ],
        }
        Tag {
            holes: [],
            text: "Tags can't stand on their own in a file. They go inside a component or a page",
            help: [
                "To make a part that you can use on several pages, write a component, in a file that ends in `.component.lr`, for example: `component Card() { <p>Hello</p> }`.",
                "To make a page of your site, write it in a file called `page.lr`, for example: `page Home() { <h1>Hello</h1> }`.",
            ],
        }
        VariableThatChanges {
            holes: [],
            text: "A variable at the top of a file can't change, so it can't have a `mut`",
            help: [
                "If it always stays the same, take the `mut` out.",
                "If one component or one function uses it, move it in there.",
                "If several components share it, put it in a store, in a file that ends in `.store.lr`, for example: `store Cart { mut number count = 0 }`. Then put `<Cart>` around these components, and write `uses Cart` behind the parentheses of each, for example: `component Total() uses Cart { … }`.",
            ],
            quick_fix: 0 => "takes it out",
        }
        VariableThatChangesOnTheServer {
            holes: [],
            text: "A variable at the top of a file can't change, so it can't have a `mut`",
            help: [
                "If it always stays the same, take the `mut` out.",
                "If one function uses it, move it in there.",
                "To remember it from one call to the next, save it in your database. A server can start again at any time, and there may be several.",
            ],
            quick_fix: 0 => "takes it out",
        }
        Derived {
            holes: [word],
            text: "`«word»` doesn't work at the top of a file",
            help: ["Move this into the component that uses it."],
        }
        ChangedVariable {
            holes: [name],
            text: "`«name»` can't change at the top of a file",
            help: [
                "To give it another value, change the line that makes it.",
                "If it changes while your app runs, move it into the component or the function that uses it, with `mut` in front, for example: `mut number «name» = 0`.",
                "If several components share it, put it in a store, in a file that ends in `.store.lr`, for example: `store Cart { mut number count = 0 }`. Then put `<Cart>` around these components, and write `uses Cart` behind the parentheses of each, for example: `component Total() uses Cart { … }`.",
            ],
        }
        // Like `F007.new-variable`, for all of the file.
        Variable {
            holes: [name, r#type, value],
            text: "There's no variable called `«name»` yet",
            help: ["To make one, put its type in front, for example: `«type» «name» = «value»`. At the top of a file it can't change later."],
            quick_fix: 0 => "writes the type in front, where the value shows it",
        }
        // Words or signs that are no statement either, like `foo bar`.
        Unfinished {
            holes: [],
            text: "Laros can't tell what this line is",
            help: [
                "To make something at the top of a file, start with its word or its type, for example: `function void load() { … }`.",
                "If the line is left over from something else, take it out.",
            ],
        }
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
        Last {
            holes: [kind],
            text: "A «kind» doesn't need a `return`",
            help: ["Take it out, and the parentheses around the tags as well. Everything between the braces shows up by itself."],
            quick_fix: 0 => "takes out the `return` and its parentheses, and writes braces behind an `if` that has none; none in a loop, which the word left at its first item",
        }
        Early {
            holes: [kind],
            text: "A «kind» doesn't have a `return`, so what's below would show up as well",
            help: ["Take the `return` out, and put everything below in an `else`, for example: `if (loading) { <p>Loading</p> } else { <p>Done</p> }`."],
        }
        Nothing {
            holes: [kind],
            text: "A «kind» doesn't need a `return` to show nothing",
            help: ["Put what you want to show in an `if` that says when, for example: `if (open) { <p>Hi</p> }`."],
        }
        Choice {
            holes: [kind],
            text: "A «kind» doesn't need a `return` to choose what it shows",
            help: ["Use `if` and `else`, for example: `if (open) { <p>Open</p> } else { <p>Closed</p> }`."],
        }
        AfterResponse {
            holes: [],
            text: "`after response` can't give anything back, because the answer has gone out already",
            help: ["Take the `return` out."],
            quick_fix: 0 => "takes the `return` out",
        }
        AfterResponseEarly {
            holes: [],
            text: "`after response` has no `return` to leave it early",
            help: ["Turn the test around, and put the rest inside, for example: `if (count > 0) { sendMail() }`."],
        }
    }
    S182 {
        holes: [],
        text: "You can only make one variable at a time",
        help: ["Write a line for each, with its own type, for example: `number width = 5` and below it `number height = 3`."],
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
                "For a list and its positions, go through the numbers, for example: `«word» (number i of List.range(0, names.length); key i) { … }`. You get each item with `names[i] ?? \"\"`, because a list may have none at that position.",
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
    S197 {
        StatementsInBraces {
            holes: [],
            text: "These braces make a map, not something to do",
            help: ["Write an arrow in front, for example: `() => { open = true }`."],
            quick_fix: 0 => "writes `() =>` in front of the inner brace",
        }
        // Behind a `=`, where an arrow would make the variable a function.
        StepsOfAValue {
            holes: [],
            text: "These braces make a map, not steps that work something out",
            help: ["Put the steps in a function and call it, for example: `derived number total = sum(prices)`."],
        }
    }
}
