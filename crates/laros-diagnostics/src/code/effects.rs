//! The code table's E rows — Effects: what code may do where it runs.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through.

macro_rules! effect_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            E001 {
                meaning: "state changed where that isn't allowed, like in an `effect`, in markup or in an action's function",
                severity: Error,
                explain: "State changes when something happens: somebody clicks, a timer runs out, a save is done. So only a handler changes it: the function of `on:click`, a timer's block, or `onDone:`. Everything else either works a value out or follows from a change, and runs whenever Laros needs it: markup, a `derived`, an `effect`, the function for `filter`. If those changed state too, a change could set off the next one, and nobody could say when it ends. A value that follows from others is a `derived`: `derived number total = price * amount`.",
            }
            E002 {
                meaning: "call started where that isn't allowed, like in markup, or a write that a handler calls without an action",
                severity: Error,
                explain: "A call of a server function starts something, so it matters where it stands. Load data in a value above the markup, like `derived Async<List<Todo>> todos = listTodos()`: it starts once, and again only when something in it changes. Markup would start it again each time it's shown. What changes data goes in an action or a form, like `Action<string, void> add = action(addTodo)`, and a handler runs it with `add.run(title)`. The action knows whether it's still running, whether it's saved and what went wrong, and a second click doesn't save twice.",
            }
            E003 {
                meaning: "call that takes time where nothing can wait for it, like `sleep` in a handler",
                severity: Error,
                explain: "A handler is over in a moment, and the page stands still until it is. So it can't wait for anything, and neither can markup, a `derived` or an `effect`. The function of an action can: put the call in there, and start it with `run`. While it runs, the action's `status` is `Pending`, and if it fails, the `status` says why. To do something later, use a timer: `after(3s) { shown = false }`.",
            }
            E004 {
                meaning: "`dom` where there's no page, like in the first value of a `mut`, on a server or in a worker",
                severity: Error,
                explain: "`dom` is the page in the visitor's browser: its window, its document, its clipboard. A server makes the first HTML and has none of that, so what a component shows can't read it. A handler, an `effect`, a `mount` and the function of an action run only in the browser, so they can. To show something that only the browser knows, use a source, like `source number width = sources.windowSize().width`. Laros shows it as soon as the browser says it, and again when it changes.",
            }
            E005 {
                meaning: "optimistic change that reads state",
                severity: Error,
                explain: "An optimistic change shows what a save will do before the server has answered. It runs at the click, and again each time the list changes before the answer comes. By then the input may be empty or hold something else, so a change that reads it would show the wrong text. Read what you sent, which never changes, or a constant above the call.",
            }
            E006 {
                meaning: "a change, a key or an `after response` block in a function that only reads",
                severity: Error,
                explain: "Laros may run a function marked `@reads` again at any time, for example after a lost connection or when somebody has saved something. And any page on the web can make a visitor's browser send a `GET`, with the cookies of your app. So neither may change anything. Mark a function that saves with `@writes(Posts)`, and let it answer `@post`, `@put`, `@patch` or `@delete`. A public `@get` that doesn't know who asks may still count its visitors. For the same reason, a function that only reads has no `Idempotency.key`, which keeps a save from being done twice, and no `after response` block, since its answer may come from a copy, and then the block wouldn't run.",
            }
            E007 {
                meaning: "code that needs something which its place doesn't have, like a key of the app read in a component",
                severity: Error,
                explain: "Where code runs depends on where it stands. What a page or a component shows runs in the visitor's browser, and on a server too, for the first HTML. A handler, an `effect` and a `mount` run only in the browser. The function in a `.server.lr` file runs only on a server, and that's where your keys are. A browser gets a variable of the config file only if it has `public` in front, and then anybody can read it. So let a server function use the key: `@public expose function number degrees() { … }`. The component calls that one, and gets only what the function gives back.",
            }
            E008 {
                meaning: "`time.zone()` where there may be no visitor whose zone it is, like in a `@schedule` function",
                severity: Error,
                explain: "`time.zone()` is the time zone of the visitor, as their browser tells it. So it's there in a component, and in a server function that your pages call. A `@schedule` function runs at night without anybody, and a public address answers other programs too, which send no zone. For one zone that's the same for everyone, write it down: `TimeZone(\"Asia/Kolkata\")`. For each person's own, save `time.zone()` with their data when they save something, or take the zone as a parameter: `TimeZone zone`.",
            }
            E009 {
                meaning: "a question to the visitor that no click has led to, like `prompt.show()` in an `effect`",
                severity: Error,
                explain: "Browsers don't let a page ask for things out of nowhere. `push.subscribe()`, which asks to send messages, and `prompt.show()`, which offers to install the app, only work right after a click, a key press or a submit. If code waits first, for example for a server, the click is over when it asks, and the browser says no without showing anything. So put the question on a button, and first in what the button does: `Action<void, PushSubscription, PushRefusal> turnOn = action(() => push.subscribe())` in the component, and `on:click=@{() => turnOn.run()}` on the button. What the page needs beside that loads with the page, or after the question.",
            }
        }
    };
}
