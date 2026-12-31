//! Where code runs: what works only in a loop, in an event handler, on the server or in a stream.

messages! {
    T018 {
        BreakOutsideLoop {
            holes: [],
            text: "`break` only works inside a `while`, or a `for` that doesn't show markup",
            help: [
                "Remove `break`, or move it inside a loop.",
                "To show fewer items, shorten the list in the `for`, for example: `todos.take(10)`.",
            ],
        }
        ContinueOutsideLoop {
            holes: [],
            text: "`continue` only works inside a `while`, or a `for` that doesn't show markup",
            help: [
                "Remove `continue`, or move it inside a loop.",
                "To leave items out, filter the list in the `for`, for example: `todos.filter((Todo todo) => !todo.done)`.",
            ],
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
            holes: [call, action, params, code],
            text: "`«call»` returns a promise, and nothing here can wait for it",
            help: [
                "Run it as an action, for example: `«action» start = action(«params» => «code»)`.",
                "If the call needs something from the code around it, like the item of a `@for`, the action takes that, for example: `action((Todo todo) => load(todo.id))`.",
                "To show what it gives in a component, load it in a `mount` instead. That gives an `Async`.",
            ],
        }
        RaiseOutsideComponent {
            holes: [],
            text: "`raise`, `notFound` and `redirect` work only in components, pages, and layouts",
            help: ["Return a `Result` instead in a function."],
        }
        RaiseInEffect {
            holes: [],
            text: "`raise` ends a part of the page, so it doesn't work in an `effect`",
            help: ["Write it in the markup, in a `match` on the same value, for example: `Failed => raise`."],
        }
        // Or in the function of an action.
        RaiseInHandler {
            holes: [],
            text: "`raise` ends a part of the page, and this code only runs later, for example on a click",
            help: ["Run the call as an action, and show what went wrong in a `match` on its status, for example: `Failed => raise`."],
        }
        NotFoundInEffect {
            holes: [],
            text: "`notFound` ends a page, so it doesn't work in an `effect`",
            help: ["Write it in the component itself, for example: `if (post == null) { notFound }`."],
        }
        // Or in the function of an action.
        NotFoundInHandler {
            holes: [],
            text: "`notFound` ends a page, and this code only runs later, for example on a click",
            help: [
                "To go to another page, write `navigate`, for example: `navigate(\"/posts\")`.",
                "To show that something doesn't exist, write it in the component itself, for example: `if (post == null) { notFound }`.",
            ],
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
}
