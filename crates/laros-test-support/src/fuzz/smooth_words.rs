//! The vocabularies of a smooth text: each piece is one the Language specification allows wherever
//! the generator writes a piece of its kind.

/// Lowercase names that are no reserved word, and that start no statement of their own.
pub(super) const SMOOTH_VALUE_NAMES: &[&str] = &[
    "x",
    "y",
    "n",
    "count",
    "items",
    "todos",
    "title",
    "done",
    "list",
    "p",
    "e",
    "value",
    "total",
    "label",
    "_unused",
    "user2",
    "listTodos",
    "fromCache",
    // A keyword only with its `@`.
    "catch",
];

/// Every contextual keyword, in alphabetical order: each is an ordinary name wherever it isn't a
/// keyword.
pub const CONTEXTUAL_WORDS: &[&str] = &[
    "after",
    "as",
    "assert",
    "cleanup",
    "collection",
    "component",
    "config",
    "cookie",
    "derived",
    "effect",
    "env",
    "every",
    "everyFrame",
    "from",
    "head",
    "impl",
    "interface",
    "key",
    "layout",
    "local",
    "messages",
    "metric",
    "mock",
    "mount",
    "newtype",
    "of",
    "page",
    "per",
    "provide",
    "public",
    "record",
    "ref",
    "reports",
    "requires",
    "response",
    "session",
    "source",
    "store",
    "style",
    "tag",
    "test",
    "theme",
    "tokens",
    "type",
    "union",
    "url",
    "uses",
    "where",
];

/// The contextual keywords that start a statement anywhere inside a test.
pub const TEST_WORDS: [&str; 3] = ["assert", "mock", "provide"];

pub(super) const SMOOTH_NUMBERS: &[&str] = &[
    "0", "1", "42", "1.5", "0.5", "1_000", "10m", "1s", "200ms", "3h", "30d", "5MB", "10pct",
    "1e10", "1E5", "1e+5", "2.5e-3", "0xff", "0xFF_FF", "0b1010", "0b1_0", "0o755", "1.5m", "1d",
    "1B", "2kB", "1GB", "0.5pct",
];

/// Types with no type arguments and no `?`.
pub(super) const SMOOTH_SIMPLE_TYPES: &[&str] = &[
    "number",
    "string",
    "boolean",
    "Markup",
    "Bytes",
    "Duration",
    "Todo",
    "Item",
    "Post",
    "PlainDate",
    "never",
    "T",
    "Http2",
    "Line_Item",
    "stripe.Charge",
];

pub(super) const SMOOTH_TYPE_NAMES: &[&str] = &[
    "Todo",
    "Item",
    "Post",
    "Product",
    "Shape",
    "Plan",
    "Cart",
    "Card",
    "Counter",
    "Version",
    "T",
    "Http2",
    "Line_Item",
];

pub(super) const SMOOTH_CASES: &[&str] =
    &["Pending", "Circle", "Pro", "Free", "GaveUp", "NotFound"];

/// Tags with content between an opening and a closing one.
pub(super) const SMOOTH_TAGS: &[&str] = &[
    "div",
    "p",
    "span",
    "ul",
    "li",
    "h1",
    "button",
    "a",
    "form",
    "label",
    "section",
    "textarea",
    "title",
    "html",
    "body",
    "main",
    "svg",
    "select",
    "option",
    "pre",
    "Boundary",
    "Card",
    "Theme",
    "Counter",
    "my-element",
    // A name with a `-` whose first part is a reserved word, or a contextual one.
    "is-land",
    "number-flow",
    "for-each",
    "if-then",
    "style-guide",
    "my_tag",
];

pub(super) const SMOOTH_ATTRS: &[&str] = &[
    "class=\"card\"",
    "key=@{p.id}",
    "class=\"a b\"",
    "class:done=@{done}",
    "style:--accent=@{value}",
    "on:click=@{() => count = count + 1}",
    "on:submit=@{() => save()}",
    "bind:value=@{title}",
    "href=\"/todos/@{p.id}\"",
    "src=\"/hero.png\"",
    "disabled",
    "data-theme=@{label}",
    "id=\"main\"",
    "aria-label=\"Close\"",
    "type=\"text\"",
    "start=@{1}",
    "title=\"a $\"",
    "name=\"\"",
    "for=\"title\"",
    "is=\"my-element\"",
    "match",
    "my_attribute=\"1\"",
    "xlink:href=\"#a\"",
    "content=\"@{title}: @{count}/@{total}\"",
    // In quotes, a brace is text unless it holds a name, and a `\` unless a sign stands behind it.
    "pattern=\"\\d{2}\"",
    "data-text=\"{ a: 1 } \\{b\\} \\@{c}\"",
];

/// Words of markup text. A `<`, a brace, and an `@` before something that reads as code, are written as
/// their escapes. Any other `\` is text.
pub(super) const SMOOTH_TEXT_WORDS: &[&str] = &[
    "Hello",
    "world",
    "Loading products…",
    "a // b",
    "a /* b */",
    "it's",
    "\"quoted\"",
    "&amp;",
    "&lt;",
    "50%",
    "@@",
    "\\@\\{",
    "\\@{ a, b }",
    "\\@if (a)",
    "\\\\server",
    "a@b.c",
    "—",
    "✓",
    "€5",
    "  ",
    "\t",
    "\\} and \\{",
    "C:\\dir",
    "(c)",
    "or else",
];

/// Every reserved word: each may name a member, after a `.`.
pub(super) const RESERVED_WORDS: &[&str] = &[
    "await", "boolean", "break", "continue", "else", "export", "expose", "false", "for",
    "function", "if", "import", "is", "match", "mut", "never", "notFound", "nothing", "null",
    "number", "raise", "return", "Self", "self", "string", "true", "void", "while",
];

pub(super) const SMOOTH_CSS_VALUES: &[&str] = &[
    "red",
    "var(--color-text)",
    "8px 16px",
    "1.5rem",
    "#fff",
    "url(hero.png)",
    "url(\"a b.png\")",
    "url(//cdn/x.png)",
    "calc(100% - 2px)",
    "\"→\"",
    "'x'",
    "grid",
    "repeat(3, 1fr)",
    "0",
    "0 !important",
    "\"}\"",
    "\"\\\"{\"",
    "url(a\\)b.png)",
];

/// Selectors with escapes, brackets and strings, where a brace or a quote doesn't count.
pub(super) const SMOOTH_CSS_SELECTORS: &[&str] = &[
    ".content-\\[\\'x\\'\\]",
    ".md\\:flex",
    ".w-1\\/2:hover",
    ".\\{a",
    "[data-a=\"}\"]",
    "a[href^='{']",
    "&:hover",
    "& > li:not(:last-child)",
    "p::before",
    "a, b ~ c",
    ":is(h1, h2) + p",
];

/// Rules that start with an `@`, and what each holds.
pub(super) const SMOOTH_AT_RULES: &[(&str, AtRule)] = &[
    ("@media (max-width: 600px)", AtRule::Rules),
    ("@media (400px <= width <= 700px)", AtRule::Rules),
    ("@container card (min-width: 400px)", AtRule::Rules),
    ("@supports not (display: grid)", AtRule::Rules),
    ("@starting-style", AtRule::Rules),
    ("@keyframes spin", AtRule::Frames),
    ("@font-face", AtRule::Declarations),
];

/// What the braces of an at-rule hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AtRule {
    Rules,
    /// `from { … } 50% { … } to { … }`
    Frames,
    Declarations,
}

pub(super) const SMOOTH_TOKEN_VALUES: &[&str] = &[
    "4px",
    "8px",
    "1.5rem",
    "\"#1a1a1a\"",
    "200ms",
    "1.5",
    "\"Inter, sans-serif\"",
    "50%",
    "1.5fr",
    "0",
];

pub(super) const SMOOTH_ESCAPES: &[&str] = &[
    "\\n",
    "\\r",
    "\\t",
    "\\0",
    "\\\"",
    "\\\\",
    "\\@",
    "\\{",
    "\\}",
    "\\u{1F600}",
    "\\u{A}",
];

pub(super) const SMOOTH_ATTRIBUTES: &[&str] = &[
    "@public",
    "@fresh(10m)",
    "@allow(noUnusedValue, \"kept for later\")",
    "@schedule(\"0 * * * *\", zone: \"Europe/Berlin\")",
    "@reads(Todos(owner), Catalog)",
    "@reads()",
    "@writes(Catalog)",
    "@get",
    "@rateLimit(10 per 1m, by: Ip)",
];

/// Words of a string: text with no `"`. A `$` is text too, but not straight before a `{`, where it's
/// JavaScript's sign for a value, so the braces have a letter before them.
pub(super) const SMOOTH_STRING_WORDS: &[&str] = &[
    "Hello",
    "world",
    "it's",
    "50%",
    "a // b",
    "—",
    "✓",
    "名前",
    " ",
    "<!-- text -->",
    "a {x}",
    "\\@{y}",
    "$",
    "$5",
];
