//! JavaScript's globals (API reference → 3.10 JavaScript globals and what replaces them, the first
//! table).

use laros_diagnostics::Code;

use super::Piece::Write;
use super::{COMPONENT, FILE, IN_A_COMPONENT, Place, Row, STATEMENT, VALUE, row};

pub(super) const SERVER: Place = (
    "lib/a.server.lr",
    "function void go(string s) {\n  log.info(§)\n}\n",
);
const STORE: Place = ("lib/a.store.lr", "§\n");
const COMPONENTS: Place = (COMPONENT, "§\n");

/// `F008`, for a value.
const fn value(mistake: &'static str, pieces: &'static [super::Piece]) -> Row {
    row(Code::F008, VALUE, mistake, pieces)
}

const NUMBER_PARSE: super::Piece = Write(
    "number.parse(text)",
    FILE,
    "function number? read(string text) { return number.parse(text) }",
);

const FORMAT: super::Piece = Write("format.…", VALUE, "format.number(a)");

pub(super) const ROWS: &[Row] = &[
    value(
        "Array.from(xs)",
        &[
            Write("List.range", VALUE, "List.range(0, a)"),
            Write("Set.from", VALUE, "Set.from(xs)"),
            Write("is", VALUE, "maybe is string"),
        ],
    ),
    value("Date(1)", &[Write("time.now()", VALUE, "time.now()")]),
    value(
        "Error(\"a\")",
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
        "Intl.PluralRules()",
        &[
            FORMAT,
            Write("text.compare", VALUE, "text.compare(s, s)"),
            Write("text.graphemes", VALUE, "text.graphemes(s)"),
        ],
    ),
    value(
        "JSON.other(1)",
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
        "Math.PI",
        &[
            Write("math.…", VALUE, "math.max(a, b)"),
            Write("random.number()", VALUE, "random.number()"),
        ],
    ),
    value(
        "Number(\"1\")",
        &[NUMBER_PARSE, Write("math.…", VALUE, "math.floor(a)")],
    ),
    value(
        "Object.keys(m)",
        &[
            Write("keys", VALUE, "m.keys"),
            Write("entries", VALUE, "m.entries"),
            Write("values", VALUE, "m.values"),
            Write("Map.from", VALUE, "Map.from(m.entries)"),
            Write(".with(…)", VALUE, "p.with(x: 1)"),
        ],
    ),
    value(
        "Promise.all(xs)",
        &[Write(
            "Async",
            COMPONENTS,
            "component C(Async<number> n) { <p>a</p> }",
        )],
    ),
    value(
        "TextDecoder()",
        &[Write("string.from(bytes)", VALUE, "string.from(bytes)")],
    ),
    value(
        "TextEncoder()",
        &[Write(
            "Bytes.from(text)",
            FILE,
            "function Bytes f(string text) { return Bytes.from(text) }",
        )],
    ),
    value(
        "URL(\"a\")",
        &[Write("Url", FILE, "function void f(Url u) { log.info(u) }")],
    ),
    value(
        "URLSearchParams(\"a\")",
        &[
            Write("url.query", VALUE, "url.query"),
            Write("url.withQuery(…)", VALUE, "url.withQuery(m)"),
        ],
    ),
    value(
        "RegExp(\"a\")",
        &[
            Write("regex(\"…\")", VALUE, "regex(\"a+\")"),
            Write("Regex", FILE, "function void f(Regex r) { log.info(r) }"),
        ],
    ),
    value(
        "atob(s)",
        &[Write("Bytes.fromBase64", VALUE, "Bytes.fromBase64(s)")],
    ),
    value(
        "btoa(s)",
        &[Write("bytes.toBase64()", VALUE, "bytes.toBase64()")],
    ),
    row(
        Code::F008,
        STATEMENT,
        "console.log(1)",
        &[Write("log.…", STATEMENT, "log.warn(\"a\")")],
    ),
    value(
        "decodeURIComponent(s)",
        &[Write("Url.decode", VALUE, "Url.decode(s)")],
    ),
    value(
        "encodeURIComponent(s)",
        &[Write("Url.encode", VALUE, "Url.encode(s)")],
    ),
    value(
        "document.title",
        &[Write("dom.document", VALUE, "dom.document.title")],
    ),
    value(
        "window.scrollY",
        &[Write("dom.window", VALUE, "dom.window.scrollY")],
    ),
    value(
        "navigator.language",
        &[Write("dom.navigator", VALUE, "dom.navigator.language")],
    ),
    value(
        "fetch(\"https://a.b\")",
        &[
            Write("http", SERVER, "http.get<string>(\"https://a.b\")"),
            Write(
                "http.browser",
                IN_A_COMPONENT,
                "effect { log.info(http.browser.get<string>(\"https://a.b\")) }",
            ),
        ],
    ),
    value(
        "isFinite(a)",
        &[Write("math.isFinite", VALUE, "math.isFinite(a)")],
    ),
    value("isNaN(a)", &[Write("math.isNaN", VALUE, "math.isNaN(a)")]),
    value(
        "localStorage.getItem(\"a\")",
        &[Write(
            "local mut",
            STORE,
            "store Prefs { local mut number size = 1 }",
        )],
    ),
    value(
        "parseInt(\"1\")",
        &[
            NUMBER_PARSE,
            Write(
                "Money.of(text, currency)",
                FILE,
                "function Money? f(string text, Currency currency) { return Money.of(text, currency) }",
            ),
        ],
    ),
    value(
        "performance.now()",
        &[Write("time.elapsed()", VALUE, "time.elapsed()")],
    ),
    value(
        "requestAnimationFrame(1)",
        &[Write(
            "everyFrame (Duration step) { ... }",
            IN_A_COMPONENT,
            "effect { everyFrame (Duration step) { log.info(step) } }",
        )],
    ),
    value(
        "setInterval(1)",
        &[Write(
            "every(...) { ... }",
            IN_A_COMPONENT,
            "effect { every(5s) { log.info(a) } }",
        )],
    ),
    value(
        "setTimeout(1)",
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
    // One member of a global, where the table names it apart.
    value(
        "Math.max(a, b)",
        &[Write("math.max", VALUE, "math.max(a, b)")],
    ),
    value(
        "Math.round(a)",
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
        "Math.random()",
        &[
            Write("random.number()", VALUE, "random.number()"),
            Write("random.whole", VALUE, "random.whole(1, 6)"),
            Write("random.pick", VALUE, "random.pick(xs)"),
        ],
    ),
    value(
        "Number.isInteger(a)",
        &[Write("math.isWhole", VALUE, "math.isWhole(a)")],
    ),
    value(
        "Number.MAX_SAFE_INTEGER",
        &[Write("math.maxSafeWhole", VALUE, "math.maxSafeWhole")],
    ),
    value("Date.now()", &[Write("time.now()", VALUE, "time.now()")]),
    value(
        "JSON.parse(s)",
        &[Write(
            "json.parse<T>",
            FILE,
            "function T? read<T>(string s) { return json.parse<T>(s) }",
        )],
    ),
    value(
        "JSON.stringify(p)",
        &[Write("json.stringify", VALUE, "json.stringify(p)")],
    ),
    value(
        "Intl.Collator()",
        &[Write("text.compare(a, b)", VALUE, "text.compare(a, b)")],
    ),
    value(
        "Intl.Segmenter()",
        &[Write("text.graphemes(s)", VALUE, "text.graphemes(s)")],
    ),
    value("Intl.NumberFormat()", &[FORMAT]),
];
