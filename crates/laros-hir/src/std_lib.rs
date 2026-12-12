//! Standard library names table and replaced JavaScript built-ins table
//! (`docs/design.md:12066-12072, 12344-12361, 13890-13926, 28705, 28777`).

/// Distinguishes the categories of standard library entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StdKind {
    /// A built-in module (e.g. `math`, `time`, `format`, `http`, `log`, `dom`).
    Module,
    /// A project-generated module (`db`, `content`, `env`).
    ProjectModule,
    /// A built-in primitive or generic type (`string`, `List`, `Async`, `Result`, `Markup`).
    Type,
    /// A built-in markup component (`Image`, `Link`, `Form`, `Markdown`, `ErrorBoundary`, `Slot`).
    Component,
    /// A built-in global function (`redirect`, `action`, `formFor`, `regex`, `panic`).
    Function,
    /// A test-only helper (`render`, `network`, `clock`, etc.), visible only in `test` blocks and `.test.lr` files.
    TestHelper,
}

/// Stable identifier for a standard library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StdId {
    pub name: &'static str,
    pub kind: StdKind,
}

/// Standard library modules available everywhere (unless shadowed by a local or import).
pub(crate) const STD_MODULES: &[&str] = &[
    "cookie",
    "crypto",
    "dom",
    "format",
    "html",
    "http",
    "json",
    "log",
    "math",
    "metrics",
    "navigation",
    "random",
    "session",
    "sources",
    "storage",
    "text",
    "time",
];

/// Project-generated modules available everywhere.
pub(crate) const PROJECT_MODULES: &[&str] = &["content", "db", "env"];

/// Built-in types available everywhere.
pub(crate) const STD_TYPES: &[&str] = &[
    "Action",
    "Async",
    "Bytes",
    "Counter",
    "DecodeError",
    "Draft",
    "Duration",
    "FileAsset",
    "Form",
    "Gauge",
    "Histogram",
    "ImageAsset",
    "Instant",
    "JsError",
    "JsValue",
    "Json",
    "Link",
    "List",
    "Map",
    "Markup",
    "Money",
    "Password",
    "Percent",
    "Pii",
    "PlainDate",
    "PlainDateTime",
    "PlainTime",
    "Regex",
    "RegexMatch",
    "Result",
    "SafeHtml",
    "Screen",
    "Set",
    "Size",
    "Stream",
    "Url",
    "WorkerValue",
    "ZonedDateTime",
    "boolean",
    "never",
    "number",
    "string",
    "void",
];

/// Built-in markup components available everywhere.
pub(crate) const STD_COMPONENTS: &[&str] = &[
    "ErrorBoundary",
    "Form",
    "Head",
    "Image",
    "Link",
    "Markdown",
    "Slot",
];

/// Built-in global functions available everywhere.
pub(crate) const STD_FUNCTIONS: &[&str] = &[
    "action",
    "after",
    "every",
    "everyFrame",
    "forbidden",
    "formFor",
    "notFound",
    "panic",
    "redirect",
    "regex",
    "reveal",
];

/// Test-only standard helpers available only inside `test` blocks and `.test.lr` files.
pub(crate) const STD_TEST_HELPERS: &[&str] = &[
    "click", "clock", "expect", "fill", "network", "render", "submit", "user", "visit",
];

/// Looks up a name in the standard library.
///
/// When `in_test` is `true`, test helpers are also searched.
#[must_use]
pub fn lookup_std(name: &str, in_test: bool) -> Option<StdId> {
    if let Some(&s) = PROJECT_MODULES.iter().find(|&&m| m == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::ProjectModule,
        });
    }
    if let Some(&s) = STD_MODULES.iter().find(|&&m| m == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::Module,
        });
    }
    if let Some(&s) = STD_TYPES.iter().find(|&&t| t == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::Type,
        });
    }
    if let Some(&s) = STD_COMPONENTS.iter().find(|&&c| c == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::Component,
        });
    }
    if let Some(&s) = STD_FUNCTIONS.iter().find(|&&f| f == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::Function,
        });
    }
    if in_test && let Some(&s) = STD_TEST_HELPERS.iter().find(|&&h| h == name) {
        return Some(StdId {
            name: s,
            kind: StdKind::TestHelper,
        });
    }
    None
}

/// Returns `true` if `name` is the name of a standard library module (including `db`, `content`, `env`).
#[must_use]
pub fn is_std_module_name(name: &str) -> bool {
    STD_MODULES.contains(&name) || PROJECT_MODULES.contains(&name)
}

/// Returns all standard library names visible in the given context (for nearest-name suggestions).
#[must_use]
pub fn all_std_names(in_test: bool) -> Vec<&'static str> {
    let mut out = Vec::with_capacity(
        STD_MODULES.len()
            + PROJECT_MODULES.len()
            + STD_TYPES.len()
            + STD_FUNCTIONS.len()
            + if in_test { STD_TEST_HELPERS.len() } else { 0 },
    );
    out.extend_from_slice(PROJECT_MODULES);
    out.extend_from_slice(STD_MODULES);
    out.extend_from_slice(STD_TYPES);
    out.extend_from_slice(STD_COMPONENTS);
    out.extend_from_slice(STD_FUNCTIONS);
    if in_test {
        out.extend_from_slice(STD_TEST_HELPERS);
    }
    out
}

/// Replaced JavaScript built-in globals and their Laros replacements
/// (`docs/design.md:13890-13926`).
pub(crate) const REPLACED_JS_BUILTINS: &[(&str, &str)] = &[
    ("Array", "List"),
    ("BigInt", "number"),
    ("Date", "time"),
    ("Error", "Result"),
    ("Function", "a typed function or lambda"),
    ("Intl", "format"),
    ("JSON", "json"),
    ("Math", "math"),
    ("Number", "number.parse / math"),
    ("Object", "Map or record `.with(...)`"),
    ("Promise", "Async"),
    ("Proxy", "plain records and functions"),
    ("Reflect", "plain records and functions"),
    ("Symbol", "a union or newtype"),
    ("TextDecoder", "string.from(bytes)"),
    ("TextEncoder", "Bytes.from(text)"),
    ("URL", "Url"),
    ("URLSearchParams", "url.query / url.withQuery(...)"),
    ("WeakMap", "Map"),
    ("WeakRef", "plain values"),
    ("atob", "Bytes.fromBase64"),
    ("btoa", "bytes.toBase64()"),
    ("console", "log"),
    ("decodeURIComponent", "Url.decode"),
    ("document", "dom.document"),
    ("encodeURIComponent", "Url.encode"),
    ("eval", "ordinary Laros code"),
    ("fetch", "http (server) or http.browser (browser)"),
    ("globalThis", "module imports or `dom.window`"),
    ("isFinite", "math.isFinite"),
    ("isNaN", "math.isNaN"),
    ("localStorage", "local mut"),
    ("parseFloat", "number.parse"),
    ("parseInt", "number.parse"),
    ("performance", "time.elapsed()"),
    ("queueMicrotask", "after(0ms) { ... }"),
    ("requestAnimationFrame", "everyFrame { ... }"),
    ("sessionStorage", "local mut"),
    ("setInterval", "every(...) { ... }"),
    ("setTimeout", "after(...) { ... }"),
    (
        "structuredClone",
        "the value directly (Laros values never mutate)",
    ),
    ("window", "dom.window"),
];

/// Looks up a JavaScript global that Laros replaces, returning the recommended Laros replacement.
#[must_use]
pub fn lookup_replaced_js_builtin(name: &str) -> Option<&'static str> {
    REPLACED_JS_BUILTINS
        .iter()
        .find(|&&(js, _)| js == name)
        .map(|&(_, laros)| laros)
}
