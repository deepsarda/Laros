//! The globals of JavaScript, where a value goes (API reference → 3.10 JavaScript globals and what
//! replaces them). Name lookup asks for them once a name is found nowhere, so a name that the file
//! declares or imports is never one of these.
//!
//! A row of two names, like `JSON.parse`, comes before the one of `JSON`.

use crate::words::Place::Name;
use crate::words::Topic::{
    self, Addresses, Browser, Config, Dates, Effects, Errors, Formatting, Http, Javascript, Json,
    Lambdas, Lists, Logging, Maps, Numbers, Records, Sharing, State, Stores, Texts, Timers, Types,
    Unions, Waiting,
};
use crate::words::WordRow;

use super::{
    COPY, COUNT, DERIVED, DOM, ELEMENT, FIELDS, HAND_ON, ITEMS, KEYS, LACKS, LONG_ID, NOT_NEEDED,
    ON_CHANGE, PRINT, REGEX, RETURN, TRUNC, UNION, WHOLE,
};

const NOT_BY_ITSELF: &str = "Laros doesn't have `«word»` by itself";
const MEASURE: &str =
    "To measure how long something takes, call `time.elapsed()` before and after it, and subtract.";
const MAKE_ID: &str = "To make an id, use `random.id`, for example: `random.id()`.";
const PANIC: &str =
    "To stop because something is badly wrong, use `panic`, for example: `panic(\"no count\")`.";
const SORT: &str = "To sort text the way people expect it in your app's language, use `text.compare`, for example: `text.compare(a, b)`.";
const PARSE: &str = "To turn text into a number, use `number.parse`, for example: `number.parse(text)`. You get `null` if the text isn't a number.";
const SLEEP: &str =
    "To wait a moment in the middle of server code, use `sleep`, for example: `sleep(3s)`.";
const KEEP_IN_ADDRESS: &str = "To keep something in the address of your page, put `url mut` in front of a variable, for example: `url mut string q = \"\"`.";
const NAVIGATE: &str =
    "To go to another page, use `navigate`, for example: `navigate(\"/settings\")`.";
const ON_WINDOW: &str = "To do something when a key is pressed or the window changes, use `<Window>`, for example: `<Window on:keydown=@{press} />`.";
const LATER: &str =
    "To run code later in the browser, use `after`, for example: `after(3s) { … }`.";
const RESPONSE: &str = "To do something on the server once the answer is out, use `after response`, for example: `after response { … }`.";

const fn name(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Name, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    name(&["Array"], LACKS, Lists, &[
        "To make a list, write its items in square brackets, for example: `[1, 2, 3]`.",
        "To make a list of a certain length, start with `List.range`, for example: `List.range(0, 3).map((number i) => \"\")`.",
    ]),
    name(&["Array.from"], LACKS, Lists, &[
        COUNT,
        ITEMS,
        "If you already have a list, you can use it as it is.",
    ]),
    name(&["Array.isArray"], LACKS, Types, &[
        "Check the type with `is`, for example: `value is List<string>`.",
    ]),
    name(&["Date"], LACKS, Dates, &[
        "To get the current time, use `time.now()`.",
        "To read a moment from a text, use `Instant.parse`, for example: `Instant.parse(text)`.",
        "To write down a certain day, use `PlainDate`, for example: `PlainDate(\"2026-10-03\")`.",
        "To read a day that someone typed in, use `PlainDate.parse`, for example: `PlainDate.parse(text)`.",
        "To write down a certain moment, use `Instant`, for example: `Instant(\"2026-10-03T04:00:00Z\")`.",
        "To show a date, use `format`, for example: `format.date(day)`.",
    ]),
    // It gives an `Instant`, not a number.
    name(&["Date.now"], LACKS, Dates, &[
        "To get the current time, write `time.now` instead. It gives you a moment, not a number of milliseconds.",
        MEASURE,
        MAKE_ID,
    ]),
    name(&["Error"], LACKS, Errors, &[
        "To say that something went wrong, give the error back, for example: `return Err(NotFound)`. `NotFound` is a name you choose yourself, in a `union` with your errors.",
        HAND_ON,
        PANIC,
    ]),
    name(&["Intl"], LACKS, Formatting, &[
        "To show numbers, money or dates in your app's language, use `format`, for example: `format.money(total)`.",
        SORT,
        "To split a text into its characters, use `text.graphemes`, for example: `text.graphemes(name)`.",
    ]),
    name(&["Intl.Collator"], LACKS, Formatting, &[SORT]),
    name(&["Intl.Segmenter"], LACKS, Texts, &[
        "To split a text into its characters, use `text.graphemes`, for example: `text.graphemes(name)`. An emoji counts as one.",
    ]),
    name(&["JSON"], LACKS, Json, &[
        "To read JSON, use `json.parse` and say which type you expect, for example: `json.parse<Todo>(text)`.",
        "To turn a value into JSON, use `json.stringify`, for example: `json.stringify(todo)`.",
    ]),
    name(&["JSON.parse"], LACKS, Json, &[
        "Use `json.parse` and say which type you expect, for example: `json.parse<Todo>(text)`. It checks the text for you, so you get either a `Todo` or an error.",
        "If the JSON could be anything, use the type `Json`, for example: `json.parse<Json>(text)`.",
    ]),
    // A second value has a name in Laros, so name lookup writes it for a call with one.
    name(&["JSON.stringify"], LACKS, Json, &[
        "Write `json.stringify` instead, all in lowercase. To write it over several lines, add `indent`, for example: `json.stringify(todo, indent: 2)`.",
    ]).own_fix(),
    name(&["Boolean"], LACKS, Types, &[
        "Write the test itself, for example: `name != \"\"`.",
    ]),
    name(&["Some"], LACKS, Unions, &[
        "A value goes where a `string?` is expected as it is, so write it without `Some( )`.",
    ]),
    name(&["String"], LACKS, Texts, &[
        "To put a value in a text, write it in `@{ }`, for example: `\"@{count}\"`.",
    ]),
    name(&["Math"], LACKS, Numbers, &["Write `math` instead, in lowercase."]).swap("math"),
    name(&["Math.E"], LACKS, Numbers, &[
        "Write `math.e` instead, all in lowercase.",
    ]).swap("math.e"),
    name(&["Math.PI"], LACKS, Numbers, &[
        "Write `math.pi` instead, all in lowercase.",
    ]).swap("math.pi"),
    // No quick fix: most uses are better as one of the others.
    name(&["Math.random"], LACKS, Numbers, &[
        "To get a number between 0 and 1, write `random.number` instead.",
        "To get a whole number, use `random.whole`, for example: `random.whole(1, 6)`. That's like rolling a die.",
        "To pick something from a list, use `random.pick`, for example: `random.pick(names)`.",
        MAKE_ID,
    ]),
    // A tie is rounded another way.
    name(&["Math.round"], LACKS, Numbers, &[
        "Write `math.round` instead. There's one difference: a negative number that's halfway, like -2.5, becomes -3 and not -2.",
    ]),
    name(&["Number", "Number.parseFloat", "parseFloat"], LACKS, Numbers, &[
        PARSE,
        "For money, use `Money.of`, for example: `Money.of(text, Inr)`.",
    ]),
    name(&["Number.parseInt", "parseInt"], LACKS, Numbers, &[
        PARSE,
        TRUNC,
    ]),
    name(&["Number.MAX_SAFE_INTEGER"], LACKS, Numbers, &[
        "Write `math.maxSafeWhole` instead.",
    ]).swap("math.maxSafeWhole"),
    name(&["Number.isFinite", "isFinite"], LACKS, Numbers, &[
        "Write `math.isFinite` instead.",
    ]).swap("math.isFinite"),
    name(&["Number.isInteger"], LACKS, Numbers, &[
        "Write `math.isWhole` instead.",
    ]).swap("math.isWhole"),
    // No quick fix: most uses are about a text, which `number.parse` never makes a `NaN` of.
    name(&["Number.isNaN", "isNaN"], LACKS, Numbers, &[
        "To find out if a text is a number, check what `number.parse` gives you, for example: `number.parse(text) == null`.",
        "To check a number, write `math.isNaN` instead.",
    ]),
    name(&["Object"], LACKS, Maps, &[
        "To see what's in a map, ask the map itself, for example: `prices.keys`. It has `values` and `entries`, too.",
        COPY,
    ]),
    name(&["Object.assign"], LACKS, Records, &[
        COPY,
        "To change an entry of a map, use `set`, for example: `prices.set(\"tea\", 3)`.",
    ]),
    name(&["Object.entries"], LACKS, Maps, &[
        "For a map, ask the map itself, for example: `prices.entries`.",
        FIELDS,
    ]),
    name(&["Object.freeze"], NOT_NEEDED, State, &[
        "Take it out and keep what's in the parentheses. A value can't change anyway, unless you put `mut` in front of it.",
    ]),
    name(&["Object.fromEntries"], LACKS, Maps, &[
        "To make a map from a list of entries, use `Map.from`, for example: `Map.from(entries)`.",
    ]),
    name(&["Object.groupBy"], LACKS, Lists, &[
        "To sort a list into groups, use `groupedBy`, for example: `todos.groupedBy((Todo t) => t.done)`.",
    ]),
    name(&["Object.keys"], LACKS, Maps, &[
        KEYS,
        FIELDS,
    ]),
    name(&["Object.values"], LACKS, Maps, &[
        "For a map, ask the map itself, for example: `prices.values`.",
        FIELDS,
    ]),
    name(&["Promise"], NOT_NEEDED, Waiting, &[
        "In server code, just call the function and use what it gives you. Laros waits for the result by itself.",
        "In a component, the call gives you an `Async`, and with a `match` you say what to show while it's loading.",
        "To do something when someone clicks, run the function as an action, for example: `Action<void, void> save = action(saveAll)`.",
        SLEEP,
    ]),
    name(&["Promise.all"], LACKS, Waiting, &[
        "To do several things at the same time, use `Async.all`, for example: `Async.all(first(), second())`. You don't need a list around them.",
        "In server code, you can also do the same with each item of a list, for example: `Async.all(ids, (string id) => load(id))`.",
    ]),
    name(&["Promise.allSettled"], LACKS, Waiting, &[
        "In server code, use `Async.settled`, for example: `Async.settled(first(), second())`. You get every result, the failed ones too.",
        "In a component, call each one by itself. Then you can show with a `match` which of them failed.",
    ]),
    name(&["RegExp"], LACKS, Texts, &[REGEX]),
    name(&["TextDecoder"], LACKS, Texts, &[
        "To turn bytes into text, use `string.from`, for example: `string.from(bytes)`.",
    ]),
    name(&["TextEncoder"], LACKS, Texts, &[
        "To turn text into bytes, use `Bytes.from`, for example: `Bytes.from(text)`.",
    ]),
    name(&["URL"], LACKS, Addresses, &[
        "To read an address from a text, use `Url.parse`, for example: `Url.parse(text)`. You get `null` if the text isn't an address.",
        "To write down an address you know, use `Url`, for example: `Url(\"https://example.com\")`.",
    ]),
    name(&["URLSearchParams"], LACKS, Addresses, &[
        KEEP_IN_ADDRESS,
        "To read what's behind the `?` of an address, ask the address, for example: `url.query`.",
        "To add something there, use `withQuery`, for example: `url.withQuery(\"page\", \"2\")`.",
    ]),
    name(&["atob"], LACKS, Texts, &[
        "Write `Bytes.fromBase64` instead. It gives you bytes, or `null` if the text isn't base64. `string.from` turns bytes into text.",
    ]),
    name(&["btoa"], LACKS, Texts, &[
        "Turn the text into bytes first, and then call `toBase64`, for example: `Bytes.from(text).toBase64()`.",
    ]),
    name(&["console"], LACKS, Logging, &[
        PRINT,
        MEASURE,
    ]),
    // Only a text is a message by itself, so name lookup writes it for a call with nothing else.
    name(&["console.error"], LACKS, Logging, &[
        "To print an error, use `log.error`, for example: `log.error(\"no answer\")`. To print a value, give it a name after the text, for example: `log.error(\"count\", count: count)`.",
    ]).own_fix(),
    name(&["console.info", "console.log"], LACKS, Logging, &[PRINT]).own_fix(),
    name(&["console.warn"], LACKS, Logging, &[
        "To print a warning, use `log.warn`, for example: `log.warn(\"no answer\")`. To print a value, give it a name after the text, for example: `log.warn(\"count\", count: count)`.",
    ]).own_fix(),
    name(&["decodeURIComponent"], LACKS, Addresses, &[
        "Write `Url.decode` instead.",
    ]).swap("Url.decode"),
    // No quick fix: most uses are in an address, which would be encoded twice.
    name(&["encodeURIComponent"], LACKS, Addresses, &[
        "In a link or a `Url`, you don't need it. Put the value right in, for example: `Url(\"https://example.com/search?q=@{text}\")`.",
        "Anywhere else, write `Url.encode` instead.",
    ]),
    name(&["document"], NOT_BY_ITSELF, Browser, &[
        "To work with the whole page, write `dom.«word»` instead. Everything that only a browser has starts with `dom.`.",
        ELEMENT,
        "To do something when someone clicks or types anywhere on the page, use `<Document>`, for example: `<Document on:click=@{close} />`.",
        "To set the title of a page, use `head`, for example: `head { title: \"About us\" }`.",
    ]).swap("dom.document"),
    name(&["navigator"], NOT_BY_ITSELF, Browser, &[DOM]).swap("dom.navigator"),
    name(&["window"], NOT_BY_ITSELF, Browser, &[
        DOM,
        NAVIGATE,
        ON_WINDOW,
        "To know how wide the window is, use a source, for example: `source number width = sources.windowSize().width`.",
    ]).swap("dom.window"),
    name(&["alert", "confirm", "prompt"], NOT_BY_ITSELF, Browser, &[
        "Write `dom.window.«word»` instead. Everything that only a browser has starts with `dom.`.",
    ]).swap("dom.window.«word»"),
    name(&["history"], NOT_BY_ITSELF, Browser, &[
        NAVIGATE,
        "To go back, write `dom.history.back()`. Everything that only a browser has starts with `dom.`.",
    ]),
    name(&["location"], NOT_BY_ITSELF, Browser, &[
        NAVIGATE,
        "To read the address, write `dom.window.location` instead. Everything that only a browser has starts with `dom.`.",
        KEEP_IN_ADDRESS,
    ]),
    name(&["addEventListener", "removeEventListener"], LACKS, Browser, &[
        "For a tag, write `on:` and the event's name, for example: `on:click=@{save}`.",
        ON_WINDOW,
    ]),
    name(&["exports", "module.exports"], NOT_NEEDED, Sharing, &[
        "Take this line out. Other files import what they need by its name.",
        "In a server, client or worker file, put `export` in front of each function they need, for example: `export function void save() { … }`.",
    ]),
    name(&["fetch"], LACKS, Http, &[
        "To call another service from the server, use `http`, for example: `http.get<string>(\"https://example.com\")`.",
        "To do the same from the browser, use `http.browser`.",
        "To call your own server, you need neither: put `@public expose` in front of the function there, and just call it. If only some people may call it, use `expose` with `requires` instead.",
    ]),
    name(&["localStorage", "sessionStorage"], LACKS, State, &[
        "To remember something in the browser, put `local mut` in front of a variable, for example: `local mut string theme = \"light\"`.",
    ]),
    name(&["performance"], LACKS, Dates, &[MEASURE]),
    name(&["performance.now"], LACKS, Dates, &[
        "Write `time.elapsed` instead. It gives you a `Duration`, not a number of milliseconds.",
    ]).swap("time.elapsed"),
    // By itself, `process` may well be a function of the reader's own that an import is missing for.
    name(&["process.env"], LACKS, Config, &[
        "List the variable in the `env` block of `app.config.lr`. Then you can read it by its name, for example: `env.apiKey`. If it's a secret, like a key, put `@masked` in front of it there. If the browser needs it, put `public` in front.",
    ]),
    name(&["requestAnimationFrame"], LACKS, Timers, &[
        "Use `everyFrame`, for example: `everyFrame (Duration step) { … }`. It runs again before each new frame, so you don't have to ask for the next one.",
    ]),
    name(&["setInterval"], LACKS, Timers, &[
        "To run code again and again, use `every`, for example: `every(5s) { … }`. It stops by itself when the component goes away.",
        "To show a clock, use `sources.clock`, for example: `source Instant now = sources.clock(every: 1s)`.",
        "To load something again and again, use `poll`, for example: `load(id).poll(5s)`.",
        "To run a function on the server at certain times, put `@schedule` in front of it, for example: `@schedule(\"0 9 * * *\")`.",
    ]),
    name(&["clearInterval", "clearTimeout"], LACKS, Timers, &[
        "Keep the timer in a variable, and call `cancel` on it, for example: `hide?.cancel()`. When the component goes away, its timers stop by themselves.",
    ]),
    name(&["setTimeout"], LACKS, Timers, &[
        LATER,
        SLEEP,
        RESPONSE,
    ]),
    name(&["structuredClone"], NOT_NEEDED, State, &[
        "Take it out and use the value itself. A value can't change behind your back, so you never have to copy it.",
    ]),
    name(&["BigInt"], LACKS, Numbers, &[
        "For money, use `Money`. It's always exact, for example: `Money(19999, Inr)`.",
        WHOLE,
        LONG_ID,
    ]),
    name(&["Function"], LACKS, Lambdas, &[
        "To make a function without a name, write its parameters, an arrow and the result, for example: `(number v) => v + 1`.",
        "To run code that's in a text, there's no way: write it as normal code instead.",
    ]),
    name(&["Proxy"], LACKS, Effects, &[
        ON_CHANGE,
        DERIVED,
    ]),
    name(&["Reflect"], LACKS, Records, &[
        KEYS,
        FIELDS,
    ]),
    name(&["Symbol"], LACKS, Unions, &[
        UNION,
        "For an id that nothing else has, use `random.id`, for example: `random.id()`.",
    ]),
    name(&["WeakMap"], LACKS, Maps, &[
        "Use a normal map, for example: `mut Map<string, number> seen = {}`. When you don't need an entry any more, take it out with `remove`.",
    ]),
    name(&["WeakRef"], NOT_NEEDED, State, &[
        "Take it out and use the value itself. Laros frees it as soon as nothing uses it any more.",
    ]),
    name(&["eval"], "Laros can't run code that's in a text", Javascript, &[
        "To choose what to do from a text, use a `match`, for example: `match (name) { \"save\" => save(); _ => cancel() }`.",
        "To read data from a text, use `json.parse`, for example: `json.parse<Todo>(text)`.",
    ]),
    name(&["globalThis"], LACKS, Stores, &[
        "To use something that only a browser has, write `dom.window` instead.",
        "To share something between components, put it in a store, for example: `store Theme { … }`.",
        "To share a value that never changes, write it outside of any component, and import it where you need it.",
    ]),
    name(&["process.argv"], LACKS, Config, &[
        "To give your app a setting from outside, list a variable in the `env` block of `app.config.lr`. Then you can read it by its name, for example: `env.apiKey`. If it's a secret, like a key, put `@masked` in front of it there.",
    ]),
    name(&["process.cwd"], LACKS, Sharing, &[
        "To use a picture, a video or a PDF of your project, import it, for example: `import hero from \"./hero.png\"`.",
        "To use a folder of Markdown files, make a `collection`, for example: `collection BlogPost from \"content/blog/*.md\" { string title }`.",
        "To get the folder the server runs in, import `cwd` in a server file: `import { cwd } from \"node:process\"`.",
    ]),
    name(&["process.exit"], LACKS, Errors, &[
        RETURN,
        PANIC,
    ]),
    name(&["process.on"], NOT_NEEDED, Errors, &[
        "Take it out. Errors that nobody handled end up in your log by themselves, and the server lets running requests finish before it stops.",
    ]),
    name(&["process.stdout"], LACKS, Logging, &[PRINT]),
    name(&["process.nextTick", "queueMicrotask"], NOT_NEEDED, Timers, &[
        "To run something after this line, just write it in the next line.",
        LATER,
        RESPONSE,
    ]),
];
