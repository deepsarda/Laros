//! What the parser says of JavaScript's globals: behind a `new`, as a declaration's value, and in a type
//! of another language's (API reference → 3.10 JavaScript globals and what replaces them, the first
//! table). And what it says of a `self` among the parameters (Language specification → Types →
//! Interfaces, rule 2).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{COMPONENT, FILE, IN_A_COMPONENT, Piece, Place, Row, STATEMENT, VALUE, row};

pub(super) const SERVER: Place = (
    "lib/a.server.lr",
    "function void go(string s) {\n  log.info(§)\n}\n",
);
const STORE: Place = ("lib/a.store.lr", "§\n");
const COMPONENTS: Place = (COMPONENT, "§\n");

/// `S156`, for a declaration in a function, whose value's type isn't known.
const fn declared(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S156, STATEMENT, mistake, pieces)
}

/// `S104`, for a parameter in TypeScript's order that's an array of what isn't a type.
const fn array(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S104, FILE, mistake, pieces)
}

/// `S149`, for a value.
const fn value(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S149, VALUE, mistake, pieces)
}

const X: Piece = Write("… x", STATEMENT, "string x = s");
const LIST: Piece = Write(
    "List<…> d",
    FILE,
    "function void f(List<string> d) { log.info(d) }",
);
const LIST_AND_SET: [Piece; 3] = [
    Write("List.range", VALUE, "List.range(0, a)"),
    Write("Set.from", VALUE, "Set.from(xs)"),
    Write("is", VALUE, "maybe is string"),
];

const NUMBER_PARSE: Piece = Write(
    "number.parse(text)",
    FILE,
    "function number? read(string text) { return number.parse(text) }",
);

const FORMAT: Piece = Write("format.…", VALUE, "format.number(a)");

pub(super) const ROWS: &[Row] = &[
    value("new Date(1)", &[Write("time.now()", VALUE, "time.now()")]),
    value(
        "new Error(\"a\")",
        &[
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
    value(
        "new Intl.PluralRules()",
        &[
            FORMAT,
            Write("text.compare", VALUE, "text.compare(s, s)"),
            Write("text.graphemes", VALUE, "text.graphemes(s)"),
        ],
    ),
    value(
        "new JSON.other(1)",
        &[
            Write(
                "json.parse<T>",
                FILE,
                "function T? read<T>(string s) { return json.parse<T>(s) }",
            ),
            Write("json.stringify", VALUE, "json.stringify(p)"),
        ],
    ),
    value(
        "new Math.PI",
        &[
            Write("math.…", VALUE, "math.max(a, b)"),
            Write("random.number()", VALUE, "random.number()"),
        ],
    ),
    value(
        "new Number(\"1\")",
        &[NUMBER_PARSE, Write("math.…", VALUE, "math.floor(a)")],
    ),
    value(
        "new Promise.all(xs)",
        &[Write(
            "Async",
            COMPONENTS,
            "component C(Async<number> n) { <p>a</p> }",
        )],
    ),
    value(
        "new TextDecoder()",
        &[Write("string.from(bytes)", VALUE, "string.from(bytes)")],
    ),
    value(
        "new TextEncoder()",
        &[Write(
            "Bytes.from(text)",
            FILE,
            "function Bytes f(string text) { return Bytes.from(text) }",
        )],
    ),
    value(
        "new URL(\"a\")",
        &[Write("Url", FILE, "function void f(Url u) { log.info(u) }")],
    ),
    value(
        "new URLSearchParams(\"a\")",
        &[
            Write("url.query", VALUE, "url.query"),
            Write("url.withQuery(…)", VALUE, "url.withQuery(m)"),
        ],
    ),
    // One member of a global, where the table names it apart.
    value(
        "new Math.max(a, b)",
        &[Write("math.max", VALUE, "math.max(a, b)")],
    ),
    value(
        "new Math.round(a)",
        &[
            Write(
                "math.round(x)",
                FILE,
                "function number f(number x) { return math.round(x) }",
            ),
            Write(
                "rounding: Nearest",
                VALUE,
                "math.round(a, rounding: Nearest)",
            ),
        ],
    ),
    value(
        "new Math.random()",
        &[
            Write("random.number()", VALUE, "random.number()"),
            Write("random.whole", VALUE, "random.whole(1, 6)"),
            Write("random.pick", VALUE, "random.pick(xs)"),
        ],
    ),
    value(
        "new Number.isInteger(a)",
        &[Write("math.isWhole", VALUE, "math.isWhole(a)")],
    ),
    value(
        "new Number.MAX_SAFE_INTEGER",
        &[Write("math.maxSafeWhole", VALUE, "math.maxSafeWhole")],
    ),
    value(
        "new Date.now()",
        &[Write("time.now()", VALUE, "time.now()")],
    ),
    value(
        "new JSON.parse(s)",
        &[Write(
            "json.parse<T>",
            FILE,
            "function T? read<T>(string s) { return json.parse<T>(s) }",
        )],
    ),
    value(
        "new JSON.stringify(p)",
        &[Write("json.stringify", VALUE, "json.stringify(p)")],
    ),
    value(
        "new Intl.Collator()",
        &[Write("text.compare(a, b)", VALUE, "text.compare(a, b)")],
    ),
    value(
        "new Intl.Segmenter()",
        &[Write("text.graphemes(s)", VALUE, "text.graphemes(s)")],
    ),
    value("new Intl.NumberFormat()", &[FORMAT]),
    // An array of a size, as in Java and C#.
    value("new int[5]", &LIST_AND_SET),
    declared(
        "const x = RegExp(s)",
        &[
            X,
            Write("regex(\"…\")", VALUE, "regex(\"a+\")"),
            Write("Regex", FILE, "function void f(Regex r) { log.info(r) }"),
        ],
    ),
    declared(
        "const x = Object.keys(m)",
        &[
            X,
            Write("keys", VALUE, "m.keys"),
            Write("entries", VALUE, "m.entries"),
            Write("values", VALUE, "m.values"),
            Write("Map.from", VALUE, "Map.from(m.entries)"),
            Write(".with(…)", VALUE, "p.with(x: 1)"),
        ],
    ),
    declared(
        "const x = atob(s)",
        &[X, Write("Bytes.fromBase64", VALUE, "Bytes.fromBase64(s)")],
    ),
    declared(
        "const x = btoa(s)",
        &[X, Write("bytes.toBase64()", VALUE, "bytes.toBase64()")],
    ),
    declared(
        "const x = fetch(s)",
        &[
            X,
            Write("http", SERVER, "http.get<string>(\"https://a.b\")"),
            Write(
                "http.browser",
                IN_A_COMPONENT,
                "effect { log.info(http.browser.get<string>(\"https://a.b\")) }",
            ),
        ],
    ),
    declared(
        "const x = performance.mark(s)",
        &[X, Write("time.elapsed()", VALUE, "time.elapsed()")],
    ),
    // One that gives nothing.
    declared(
        "const x = console.warn(s)",
        &[Write("log.…", STATEMENT, "log.warn(\"a\")")],
    ),
    declared(
        "const x = requestAnimationFrame(1)",
        &[Write(
            "everyFrame (Duration step) { ... }",
            IN_A_COMPONENT,
            "effect { everyFrame (Duration step) { log.info(step) } }",
        )],
    ),
    declared(
        "const x = setInterval(1)",
        &[Write(
            "every(...) { ... }",
            IN_A_COMPONENT,
            "effect { every(5s) { log.info(a) } }",
        )],
    ),
    declared(
        "const x = setTimeout(1)",
        &[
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
    // React's `Fragment` as a tag's name, which has no code in its advice.
    row(
        Code::S121,
        IN_A_COMPONENT,
        "<React.Fragment><p>a</p></React.Fragment>",
        &[],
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
