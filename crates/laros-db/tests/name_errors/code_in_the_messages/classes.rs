//! What the parser says of JavaScript's globals in a type of another language's (API reference → 3.10
//! JavaScript globals and what replaces them, the first table). And what it says of a `self` among the
//! parameters (Language specification → Types → Interfaces, rule 2).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{COMPONENT, FILE, IN_A_COMPONENT, Piece, Place, Row, STATEMENT, VALUE, row};

pub(super) const SERVER: Place = (
    "lib/a.server.lr",
    "function void go(string s) {\n  log.info(§)\n}\n",
);
const STORE: Place = ("lib/a.store.lr", "§\n");
const COMPONENTS: Place = (COMPONENT, "§\n");

/// `S104`, for a parameter in TypeScript's order that's an array of what isn't a type.
const fn array(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S104, FILE, mistake, pieces)
}

const LIST: Piece = Write(
    "List<…> d",
    FILE,
    "function void f(List<string> d) { log.info(d) }",
);

const NUMBER_PARSE: Piece = Write(
    "number.parse(text)",
    FILE,
    "function number? read(string text) { return number.parse(text) }",
);

pub(super) const ROWS: &[Row] = &[
    // `Array`, `Number`, `Object`, `RegExp` and `URL` alone have a type in Laros, or are any value.
    array(
        "function void f(d: Array<Array.A>) { }",
        &[
            LIST,
            Theirs("Array"),
            Write("List.range", VALUE, "List.range(0, a)"),
            Write("Set.from", VALUE, "Set.from(xs)"),
            Write("is", VALUE, "maybe is string"),
        ],
    ),
    array(
        "function void f(d: Array<Date>) { }",
        &[
            LIST,
            Theirs("Date"),
            Write("time.now()", VALUE, "time.now()"),
        ],
    ),
    array(
        "function void f(d: Array<Error>) { }",
        &[
            LIST,
            Theirs("Error"),
            Write(
                "Result",
                FILE,
                "function Result<number, string> f() { return Ok(1) }",
            ),
            Write(
                "?",
                FILE,
                "function Result<number, string> f(Result<number, string> r) { return Ok(r? + 1) }",
            ),
            Write("panic", STATEMENT, "panic(\"a\")"),
        ],
    ),
    array(
        "function void f(d: Array<Intl>) { }",
        &[
            LIST,
            Theirs("Intl"),
            Write("format.…", VALUE, "format.number(a)"),
            Write("text.compare", VALUE, "text.compare(s, s)"),
            Write("text.graphemes", VALUE, "text.graphemes(s)"),
        ],
    ),
    array(
        "function void f(d: Array<JSON>) { }",
        &[
            LIST,
            Theirs("JSON"),
            Write(
                "json.parse<T>",
                FILE,
                "function T? read<T>(string s) { return json.parse<T>(s) }",
            ),
            Write("json.stringify", VALUE, "json.stringify(p)"),
        ],
    ),
    array(
        "function void f(d: Array<Math>) { }",
        &[
            LIST,
            Theirs("Math"),
            Write("math.…", VALUE, "math.max(a, b)"),
            Write("random.number()", VALUE, "random.number()"),
        ],
    ),
    array(
        "function void f(d: Array<Number.A>) { }",
        &[
            LIST,
            Theirs("Number"),
            NUMBER_PARSE,
            Write("math.…", VALUE, "math.floor(a)"),
        ],
    ),
    array(
        "function void f(d: Array<Object.A>) { }",
        &[
            LIST,
            Theirs("Object"),
            Write("keys", VALUE, "m.keys"),
            Write("entries", VALUE, "m.entries"),
            Write("values", VALUE, "m.values"),
            Write("Map.from", VALUE, "Map.from(m.entries)"),
            Write(".with(…)", VALUE, "p.with(s: s)"),
        ],
    ),
    array(
        "function void f(d: Array<Promise>) { }",
        &[
            LIST,
            Theirs("Promise"),
            Write(
                "Async",
                COMPONENTS,
                "component C(Async<number> n) { <p>a</p> }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<RegExp.A>) { }",
        &[
            LIST,
            Theirs("RegExp"),
            Write("regex(\"…\")", VALUE, "regex(\"a\")"),
            Write("Regex", FILE, "function void f(Regex r) { log.info(r) }"),
        ],
    ),
    array(
        "function void f(d: Array<TextDecoder>) { }",
        &[
            LIST,
            Theirs("TextDecoder"),
            Write("string.from(bytes)", VALUE, "string.from(bytes)"),
        ],
    ),
    array(
        "function void f(d: Array<TextEncoder>) { }",
        &[
            LIST,
            Theirs("TextEncoder"),
            Write(
                "Bytes.from(text)",
                FILE,
                "function Bytes f(string text) { return Bytes.from(text) }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<URL.A>) { }",
        &[
            LIST,
            Theirs("URL"),
            Write("Url", FILE, "function void f(Url u) { log.info(u) }"),
        ],
    ),
    array(
        "function void f(d: Array<URLSearchParams>) { }",
        &[
            LIST,
            Theirs("URLSearchParams"),
            Write("url.query", VALUE, "url.query"),
            Write("url.withQuery(…)", VALUE, "url.withQuery(m)"),
        ],
    ),
    array(
        "function void f(d: Array<atob>) { }",
        &[
            LIST,
            Theirs("atob"),
            Write("Bytes.fromBase64", VALUE, "Bytes.fromBase64(s)"),
        ],
    ),
    array(
        "function void f(d: Array<btoa>) { }",
        &[
            LIST,
            Theirs("btoa"),
            Write("bytes.toBase64()", VALUE, "bytes.toBase64()"),
        ],
    ),
    array(
        "function void f(d: Array<fetch>) { }",
        &[
            LIST,
            Theirs("fetch"),
            Write("http", SERVER, "http.get<string>(\"https://a.b\")"),
            Write(
                "http.browser",
                IN_A_COMPONENT,
                "effect { log.info(http.browser.get<string>(\"https://a.b\")) }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<performance>) { }",
        &[
            LIST,
            Theirs("performance"),
            Write("time.elapsed()", VALUE, "time.elapsed()"),
        ],
    ),
    array(
        "function void f(d: Array<console>) { }",
        &[
            LIST,
            Theirs("console"),
            Write("log.…", STATEMENT, "log.warn(\"a\")"),
        ],
    ),
    array(
        "function void f(d: Array<requestAnimationFrame>) { }",
        &[
            LIST,
            Theirs("requestAnimationFrame"),
            Write(
                "everyFrame (Duration step) { ... }",
                IN_A_COMPONENT,
                "effect { everyFrame (Duration step) { log.info(step) } }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<setInterval>) { }",
        &[
            LIST,
            Theirs("setInterval"),
            Write(
                "every(...) { ... }",
                IN_A_COMPONENT,
                "effect { every(5s) { log.info(a) } }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<setTimeout>) { }",
        &[
            LIST,
            Theirs("setTimeout"),
            Write(
                "after(500ms) { ... }",
                IN_A_COMPONENT,
                "effect { after(500ms) { log.info(a) } }",
            ),
            Write(
                "every(...)",
                IN_A_COMPONENT,
                "effect { every(5s) { log.info(a) } }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<decodeURIComponent>) { }",
        &[
            LIST,
            Theirs("decodeURIComponent"),
            Write("Url.decode", VALUE, "Url.decode(s)"),
        ],
    ),
    array(
        "function void f(d: Array<encodeURIComponent>) { }",
        &[
            LIST,
            Theirs("encodeURIComponent"),
            Write("Url.encode", VALUE, "Url.encode(s)"),
        ],
    ),
    array(
        "function void f(d: Array<document>) { }",
        &[
            LIST,
            Theirs("document"),
            Write("dom.document", VALUE, "dom.document.title"),
        ],
    ),
    array(
        "function void f(d: Array<window>) { }",
        &[
            LIST,
            Theirs("window"),
            Write("dom.window", VALUE, "dom.window.scrollY"),
        ],
    ),
    array(
        "function void f(d: Array<navigator>) { }",
        &[
            LIST,
            Theirs("navigator"),
            Write("dom.navigator", VALUE, "dom.navigator.language"),
        ],
    ),
    array(
        "function void f(d: Array<localStorage>) { }",
        &[
            LIST,
            Theirs("localStorage"),
            Write(
                "local mut",
                STORE,
                "store Prefs { local mut number size = 1 }",
            ),
        ],
    ),
    array(
        "function void f(d: Array<isFinite>) { }",
        &[
            LIST,
            Theirs("isFinite"),
            Write("math.isFinite", VALUE, "math.isFinite(a)"),
        ],
    ),
    array(
        "function void f(d: Array<isNaN>) { }",
        &[
            LIST,
            Theirs("isNaN"),
            Write("math.isNaN", VALUE, "math.isNaN(a)"),
        ],
    ),
    array(
        "function void f(d: Array<parseInt>) { }",
        &[
            LIST,
            Theirs("parseInt"),
            NUMBER_PARSE,
            Write(
                "Money.of(text, currency)",
                FILE,
                "function Money? f(string text, Currency currency) { return Money.of(text, currency) }",
            ),
        ],
    ),
    // A `self` where a parameter goes.
    row(
        Code::S188,
        FILE,
        "function void f(self) { }",
        &[
            Write(
                "impl",
                FILE,
                "record R { string s }\nimpl R { function string t() { return self.s } }",
            ),
            Write(
                "self",
                FILE,
                "record R { string s }\nimpl R { function string t() { return self.s } }",
            ),
            Write(
                "Todo todo",
                FILE,
                "record Todo { string s }\nfunction void f(Todo todo) { log.info(todo) }",
            ),
        ],
    ),
];
