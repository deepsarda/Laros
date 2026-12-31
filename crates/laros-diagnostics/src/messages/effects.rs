//! Effects: what code may do where it runs. `«who»` is the piece of code, and `«does»` what it does there, each from
//! the notes. So another place or another thing to do is a note, and no new sentence.

messages! {
    E001 {
        Effect {
            holes: [who, does],
            text: "«who» can't change state, but this one «does»",
            help: [
                "To work a value out from others, use `derived`, for example: `derived number total = price * amount`.",
                "To load something, use `derived` too, for example: `derived Async<List<Todo>> todos = listTodos()`.",
                "Otherwise change it where it happens, for example: `on:click=@{() => count += 1}`.",
            ],
        }
        Task {
            holes: [who, does],
            text: "«who» can't change state, but this one «does»",
            help: ["It's still running when the click is long over. Change it once it's done, for example: `action(addTodo, onDone: () => title = \"\")`."],
        }
        ByItself {
            holes: [who, does],
            text: "«who» can't change state, but this one «does»",
            help: ["Laros runs it whenever it has to, and not when somebody does something. Change state in a handler, for example: `on:click=@{() => count += 1}`."],
        }
        Question {
            holes: [who, does],
            text: "«who» can't change state, but this one «does»",
            help: ["It only answers a question, and may run any number of times. Take that line out of it. To count, use `count`, for example: `todos.count((Todo t) => !t.done)`."],
        }
        Log {
            holes: [does],
            text: "A field of a `log` line can't change state, but this one «does»",
            help: ["The finished app may leave a `log` line out, with everything in it. Do it on a line above, and log the value."],
        }
        Kept {
            holes: [does],
            text: "A function that's kept can't change state, but this one «does»",
            help: ["Nothing says where a function in a list, in a record or behind a `return` will be called. Write it straight where it's used, for example: `on:click=@{() => size += 10}`."],
        }
    }
    E002 {
        Markup {
            holes: [does],
            text: "A piece of markup can't start a call, but this one «does»",
            help: [
                "Markup runs again whenever something in it changes, and the call would start again with it. Put it above the markup, for example: `derived Async<List<Review>> reviews = getReviews(id)`.",
                "If it needs something from an `if` or a `for` around it, make that part a component, and call it there.",
            ],
        }
        Value {
            holes: [who, does],
            text: "«who» can't start a call, but this one «does»",
            help: ["Load it in a value of its own, for example: `derived Async<List<Todo>> todos = listTodos()`."],
        }
        Run {
            holes: [who, does],
            text: "«who» can't run an action or send a form, but this one «does»",
            help: [
                "Start it when somebody does something, for example: `on:click=@{() => save.run(input)}`.",
                "If it only loads something, call the function itself, without an action.",
            ],
        }
        Write {
            holes: [who, does],
            text: "«who» can't change data by itself, but this one «does»",
            help: ["Put it in an action, which knows when it's saved and what went wrong, for example: `Action<string, void> add = action(addTodo)`. Then write `add.run(title)` here."],
        }
        WriteByItself {
            holes: [who, does],
            text: "«who» can't change data by itself, but this one «does»",
            help: ["Put it in an action, for example: `Action<string, void> add = action(addTodo)`. Then start it when somebody does something, for example: `on:click=@{() => add.run(title)}`."],
        }
        Log {
            holes: [does],
            text: "A field of a `log` line can't start a call, but this one «does»",
            help: ["Put what you need in a constant above, and log that, for example: `log.debug(\"loaded\", count: todos.length)`."],
        }
        Kept {
            holes: [does],
            text: "A function that's kept can't start a call, but this one «does»",
            help: ["Nothing says where a function in a list, in a record or behind a `return` will be called. Write it straight where it's used, for example: `on:click=@{() => save.run(input)}`."],
        }
        Question {
            holes: [who, does],
            text: "«who» can't start a call, but this one «does»",
            help: ["It only answers a question, and may run any number of times. Load what it needs before, and use that in it."],
        }
    }
    E003 {
        Markup {
            holes: [does],
            text: "A piece of markup can't wait, but this one «does»",
            help: ["Put it above the markup, for example: `derived Async<string, JsError> text = file.text()`. Then show it with a `match`."],
        }
        Waits {
            holes: [who, does],
            text: "«who» can't wait, but this one «does»",
            help: [
                "To do something later, use a timer, for example: `after(3s) { shown = false }`.",
                "To wait for something, put it in an action, for example: `Action<Upload, string, JsError> read = action((Upload file) => file.text())`.",
            ],
        }
        Question {
            holes: [who, does],
            text: "«who» can't wait, but this one «does»",
            help: ["It only answers a question, and may run any number of times. Load what it needs before, and use that in it."],
        }
        ForAServer {
            holes: [who, name, server],
            text: "«who» can't wait, but this one calls `«name»`, which calls the server function `«server»`",
            help: ["Call `«server»` here, where it gives you an `Async`, and give what's in it to `«name»`."],
        }
        OfAnAction {
            holes: [name, action],
            text: "`«name»` is what the action `«action»` runs, so nothing else can call it",
            help: ["Run the action: `«action».run()`."],
        }
    }
    E004 {
        Shown {
            holes: [who, does],
            text: "«who» can't use the page, but this one «does»",
            help: [
                "A server runs this too, and has no page. To show something that only the browser knows, use a source, for example: `source number width = sources.windowSize().width`.",
                "To do something with the page, use an `effect` or a handler.",
            ],
        }
        Server {
            holes: [does],
            text: "A function on a server can't use the page, but this one «does»",
            help: ["There's no page on a server. Read it in the browser, and send it along."],
        }
        Worker {
            holes: [does],
            text: "A worker can't use the page, but this one «does»",
            help: ["Only the browser's window has a page. Give the value back, and change the page where the worker is called."],
        }
    }
    E005 {
        Reads {
            holes: [name],
            text: "`«name»` may have changed when this runs again, so an optimistic change can't read it",
            help: [
                "Take it from what you sent, for example: `added.text`.",
                "Or copy it into a constant above, and read that.",
            ],
        }
        Through {
            holes: [does],
            text: "An optimistic change can't read state, but this one «does»",
            help: ["It runs again later, and state may have changed by then. Give the function what you sent, for example: `shown(added.text)`."],
        }
    }
    E006 {
        MarkedReads {
            holes: [name, does, mark],
            text: "`«name»` is marked `@reads`, but it «does»",
            help: [
                "If it's meant to change something, mark it `@writes`, for example: `«mark»`. Laros may run a function that only reads again at any time, and each time it would change something.",
                "If it should only read, take this out. A function that saves something can call both, one after the other.",
            ],
        }
        KeyOfASave {
            holes: [name, does],
            text: "`«name»` only reads, but it «does»",
            help: [
                "Only a save has a key. It keeps the save from being done twice when it's sent again. Asking twice does no harm, so leave it out.",
                "If the call does change something, say so with `@writes` in front of the function that makes it, for example: `@writes(parcels)`.",
            ],
        }
        AfterResponseInARead {
            holes: [name],
            text: "`«name»` only reads, so it can't have an `after response` block",
            help: [
                "A read's answer may come from a copy, and then neither the function nor its block runs.",
                "If that's fine, as for a line in the log, write it in front of the `return`.",
                "If the block sends something to a service, say so with `@writes` and the service's name in front of the function, for example: `@writes(stripe)`.",
                "What has to run each time goes into a function that saves something.",
            ],
        }
        AnswersAGet {
            holes: [name, value, does],
            text: "`«name»` answers a `GET` and gets `«value»` from a cookie, but it «does»",
            help: [
                "Any other site can make a visitor's browser send a `GET`, and the cookie goes with it. Write `@post` instead of `@get`, or `@put`, `@patch` or `@delete`.",
                "If it has to stay a `@get`, it can only read. Change something in another function, with `@post`.",
            ],
        }
    }
    E007 {
        Env {
            holes: [who, does, name],
            text: "`«who»` can't read what only the server knows, but it «does»",
            help: [
                "It runs in the browser, where anybody could read it. If that's fine, write `public` at the start of its line in `app.config.lr`, for example: `public string «name»`.",
                "To keep it secret, use it in a server function, and call that function here. Give back what the page needs, and not the key itself.",
            ],
        }
        MaskedEnv {
            holes: [who, does, name],
            text: "`«who»` can't read what only the server knows, but it «does»",
            help: [
                "Use it in a server function, and call that function here. Give back what the page needs, and not the key itself.",
                "Some keys are made for the browser, like the one of a map. For such a key, write `public string «name»` in `app.config.lr`, in place of `@masked`.",
            ],
        }
        Database {
            holes: [who, does],
            text: "`«who»` can't use the database, but it «does»",
            help: ["Only a server has the database. Read it in a server function, and call that function here, for example: `derived Async<List<Todo>> todos = listTodos()`."],
        }
        // One that saves something, mostly in a handler.
        DatabaseSave {
            holes: [who, does],
            text: "`«who»` can't use the database, but it «does»",
            help: ["Only a server has the database. Save it in a server function, and run that one as an action here, for example: `Action<void, void> adding = action(() => addTodo(title))`."],
        }
        ServerFunction {
            holes: [who, does],
            text: "`«who»` can't run code that stays on the server, but it «does»",
            help: [
                "To ask the server for the answer, write `expose` in front of that function in place of `export`, and say who may call it, for example: `@public expose function number countTodos() { … }`.",
                "If it needs nothing that only a server has, move it to a file without `.server` in its name. Then it runs anywhere.",
            ],
        }
        // A constant, or a method of a type. Neither can be exposed.
        ServerValue {
            holes: [who, does],
            text: "`«who»` can't use what stays on the server, but it «does»",
            help: [
                "Use it in a function that the browser may call, and call that one here, for example: `@public expose function number countTodos() { … }`.",
                "If it needs nothing that only a server has, move it to a file without `.server` in its name. Then it runs anywhere.",
            ],
        }
        Package {
            holes: [who, package, needs, does],
            text: "`«who»` runs in the browser, where `«package»` can't, but it «does»",
            help: ["`«package»` needs `«needs»`, which only a server has. Call it in a server function, and call that function here."],
        }
        // Its files don't tell, or the config file has the last word.
        PackageByFiles {
            holes: [who, package, does],
            text: "`«who»` runs in the browser, where `«package»` can't, but it «does»",
            help: [
                "Call it in a server function, and call that function here.",
                "As far as Laros knows, it only runs on a server. If it runs in the browser too, say so in `app.config.lr`: `packagePlaces { \"«package»\": [Server, Browser] }`.",
            ],
        }
        Http {
            holes: [who, does],
            text: "`«who»` runs in the browser, where `http` doesn't work, but it «does»",
            help: [
                "For a service that anyone may ask, write `http.browser` instead, for example: `http.browser.get<Rates>(\"https://api.example.com/rates\")`.",
                "For one that needs a key, call it in a server function, and call that function here.",
            ],
        }
        // A function of the library: `crypto.hashPassword`.
        InBrowser {
            holes: [who, does],
            text: "`«who»` runs in the browser, but it «does», which only works on a server",
            help: ["Call it in a server function, and call that function here. Give back only what the page needs."],
        }
        // `navigate`.
        OnServer {
            holes: [who, does],
            text: "`«who»` runs on a server, but it «does», which only works in the browser",
            help: ["A server only gives an answer, and the page does the rest. So take it out here, and do it in the component that calls `«who»`, for example in the action's `onDone:`."],
        }
        // In a server function, or in a worker.
        Store {
            holes: [who, does],
            text: "A store lives in the visitor's page, so `«who»` can't use it, but it «does»",
            help: [
                "To use what the store holds, take it as a parameter, and give it from the component, for example: `placeOrder(Cart.items)`.",
                "To change the store, do it in the component when `«who»` has given its answer, for example in the action's `onDone:`.",
            ],
        }
        // A function of a `.client.lr` file, in a server function.
        ClientFile {
            holes: [who, does],
            text: "`«who»` runs on a server, but it «does», which stands in a `.client.lr` file and only runs in the browser",
            help: [
                "Call it in the component that calls `«who»`, and hand over what comes out.",
                "If it needs nothing of the browser, move it to a file without `.client` in its name. Then it runs anywhere.",
            ],
        }
        // The same of a `.worker.lr` file.
        WorkerFile {
            holes: [who, does],
            text: "`«who»` runs on a server, but it «does», which stands in a `.worker.lr` file and only runs in the browser",
            help: [
                "Call it in the component that calls `«who»`, and hand over what comes out.",
                "If it needs nothing of the browser, move it to a file without `.worker` in its name. Then it runs anywhere.",
            ],
        }
        // `html.sanitize`, or a function that needs a server.
        InWorker {
            holes: [who, does],
            text: "`«who»` runs in a worker, but it «does», which doesn't work there",
            help: ["A worker has no page and no server. Do this where you call the worker, and give it only what it has to work with."],
        }
    }
    // The visitor's time zone, in a function that no browser may have called.
    E008 {
        Schedule {
            holes: [function, does],
            text: "`«function»` runs without a visitor, so it can't ask for a time zone, but it «does»",
            help: [
                "To use one zone for everyone, write it down, for example: `TimeZone(\"Asia/Kolkata\")`.",
                "To use each person's own, save `time.zone()` with their data when they save something, and read that here.",
            ],
        }
        PublicAddress {
            holes: [function, does],
            text: "Any program can call `«function»`, not only a browser, so it can't ask for a time zone, but it «does»",
            help: ["Take the zone as a parameter, for example: `TimeZone zone`."],
        }
        // One without `requires` or `uses` of the value that says who is signed in.
        RawRoute {
            holes: [function, does],
            text: "Any program can call `«function»`, not only a browser, so it can't ask for a time zone, but it «does»",
            help: [
                "To use one zone for everyone, write it down, for example: `TimeZone(\"Asia/Kolkata\")`.",
                "If only people who are signed in may call it, say so with `requires`, for example: `requires Viewer`. Then the zone is there.",
            ],
        }
    }
    // What a browser asks, or shows, only right after a click.
    E009 {
        // `prompt.show()`. For `push.subscribe()` it's `E003`, since that one takes time too.
        Prompt {
            holes: [who],
            text: "«who» runs by itself, and a browser only shows this prompt right after a click",
            help: ["Call `prompt.show()` in an `on:click`, for example: `<button on:click=@{() => prompt.show()}>Install</button>`."],
        }
        // In the function of an action, which may have to wait for the run before it.
        PromptInARun {
            holes: [who],
            text: "«who» may run later, and a browser only shows this prompt right after a click",
            help: ["Call `prompt.show()` in the `on:click` itself, for example: `<button on:click=@{() => prompt.show()}>Install</button>`."],
        }
        // `event` is one like `on:change`.
        PromptInAnotherEvent {
            holes: [event],
            text: "A browser only shows this prompt right after a click, and `«event»` isn't one",
            help: ["Call `prompt.show()` in an `on:click`, for example: `<button on:click=@{() => prompt.show()}>Install</button>`."],
        }
        // `action` is run there, and its function calls `push.subscribe()`.
        NotAClick {
            holes: [action, event],
            text: "A browser only asks this right after a click, and `«event»` isn't one",
            help: ["Start it from a button, for example: `<button on:click=@{() => «action».run()}>Turn on</button>`."],
        }
        // `before` is what's called in front of `push.subscribe()`.
        AfterWaiting {
            holes: [before],
            text: "A browser only asks this right after a click, and `«before»` takes time first",
            help: [
                "Call `push.subscribe()` first, and do the rest after it.",
                "Or load the rest with the page, for example: `derived Settings settings = await loadSettings()`.",
            ],
        }
    }
}
