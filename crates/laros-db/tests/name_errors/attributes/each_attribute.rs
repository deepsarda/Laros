//! Every attribute of the tables in Language specification → Attributes → The attributes.

/// An attribute with the least that it takes, and where it goes.
#[derive(Debug, Clone, Copy)]
pub(super) struct Each {
    pub name: &'static str,
    /// Its parentheses with what they need, or nothing.
    pub args: &'static str,
    /// Its places, as an error lists them.
    pub places: &'static str,
}

const fn each(name: &'static str, args: &'static str, places: &'static str) -> Each {
    Each { name, args, places }
}

const CHECKED: &str = "a field, a case's field or a newtype";
const UPLOADED: &str = "a field or a case's field";
const FUNCTION: &str = "a function";
const EXPOSED: &str = "an `expose function`";
const ENDPOINT: &str = "an `expose function` or a raw route";
const PART: &str = "a page, a component or a value";

pub(super) const ALL: [Each; 39] = [
    each("email", "", CHECKED),
    each("uuid", "", CHECKED),
    each("length", "(min: 1)", CHECKED),
    each("validate", "", "a method"),
    each("field", "(email, \"It's taken.\")", "a case of a union"),
    each("maxSize", "(4MB)", UPLOADED),
    each("accept", "(\"image/png\")", UPLOADED),
    each(
        "named",
        "(\"@id\")",
        "a field, a case's field or a case of a union",
    ),
    each(
        "status",
        "(404)",
        "a record, a newtype or a case of a union",
    ),
    each("keepAtSignOut", "", "a `local` or a cookie"),
    each("public", "", ENDPOINT),
    each("get", "", FUNCTION),
    each("post", "", FUNCTION),
    each("put", "", FUNCTION),
    each("patch", "", FUNCTION),
    each("delete", "", FUNCTION),
    each("rateLimit", "(5 per 1m, by: Ip)", ENDPOINT),
    each("cors", "(allow: [\"https://a.example\"])", ENDPOINT),
    each("maxBody", "(1MB)", ENDPOINT),
    each("actsFor", "(Currency)", ENDPOINT),
    each("deadline", "(10s)", EXPOSED),
    each("schedule", "(\"0 3 * * *\")", FUNCTION),
    each("pushDevice", "", EXPOSED),
    each("provides", "", FUNCTION),
    each("identity", "(user: userId)", FUNCTION),
    each("maxAge", "(30d)", "a session or a cookie"),
    each("sameSite", "(Strict)", "a cookie"),
    each("eventId", "", "a field"),
    each("reads", "()", FUNCTION),
    each("writes", "()", FUNCTION),
    each("owner", "", "a tag's parameter"),
    each("fresh", "(10m)", FUNCTION),
    each("device", "", EXPOSED),
    each("clock", "", FUNCTION),
    each("masked", "", "an environment variable"),
    each("shared", "", PART),
    each("client", "", PART),
    each("trace", "", FUNCTION),
    each(
        "allow",
        "(missingOwner, \"It's public.\")",
        "a declaration, a field or a tag's parameter",
    ),
];

/// A place for an attribute, which stands in the `§` of a file that's right without one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    /// What an error calls it.
    pub words: &'static str,
    /// What it is besides, for an attribute that goes on more than this place.
    pub also: &'static [&'static str],
    pub path: &'static str,
    pub text: &'static str,
}

const fn place(
    words: &'static str,
    also: &'static [&'static str],
    path: &'static str,
    text: &'static str,
) -> Place {
    Place {
        words,
        also,
        path,
        text,
    }
}

const DECLARATION: &[&str] = &["a declaration"];
const OF_A_FUNCTION: &[&str] = &["a function", "a declaration"];

pub(super) const PLACES: [Place; 29] = [
    place(
        "a function",
        DECLARATION,
        "lib/a.server.lr",
        "§ function number one() { return 1 }\n",
    ),
    place(
        "an `expose function`",
        OF_A_FUNCTION,
        "lib/a.server.lr",
        "@public § expose function number one() { return 1 }\n",
    ),
    place(
        "a raw route",
        OF_A_FUNCTION,
        "routes/a/route.server.lr",
        "@get @public § function Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    place(
        "a method",
        DECLARATION,
        "lib/a.lr",
        "record Tea { string name }\nimpl Tea {\n  § function string shown(number cups) { return self.name }\n}\n",
    ),
    place(
        "a page",
        DECLARATION,
        "routes/page.lr",
        "§ page Home() { <p>Tea</p> }\n",
    ),
    place(
        "a layout",
        DECLARATION,
        "routes/layout.lr",
        "§ layout Shell(Markup children) { <main>@{children}</main> }\n",
    ),
    place(
        "a component",
        DECLARATION,
        "lib/tea.component.lr",
        "§ component Tea() { <p>Tea</p> }\n",
    ),
    place(
        "a store",
        DECLARATION,
        "lib/teas.store.lr",
        "§ store Teas { mut number poured = 0 }\n",
    ),
    place("a value", DECLARATION, "lib/a.lr", "§ number cups = 2\n"),
    place(
        "a `local`",
        &["a value", "a declaration"],
        "lib/tea.component.lr",
        "component Tea() {\n  § local mut number cups = 2\n  <p>@{cups}</p>\n}\n",
    ),
    place(
        "a record",
        DECLARATION,
        "lib/a.lr",
        "§ record Tea { string name }\n",
    ),
    place(
        "a field",
        &[],
        "lib/a.lr",
        "record Tea {\n  § string name\n}\n",
    ),
    place(
        "a newtype",
        DECLARATION,
        "lib/a.lr",
        "§ newtype TeaId(string)\n",
    ),
    place(
        "a union",
        DECLARATION,
        "lib/a.lr",
        "§ union Tea = Green | Black\n",
    ),
    place(
        "a case of a union",
        &[],
        "lib/a.lr",
        "union Tea = Green | § Black\n",
    ),
    place(
        "a case's field",
        &[],
        "lib/a.lr",
        "union Tea = Green(§ string name) | Black\n",
    ),
    place(
        "an interface",
        DECLARATION,
        "lib/a.lr",
        "§ interface Named {\n  function string shown()\n}\n",
    ),
    place(
        "an `impl`",
        DECLARATION,
        "lib/a.lr",
        "record Tea { string name }\n§ impl Tea {\n  function string shown() { return self.name }\n}\n",
    ),
    place(
        "a collection",
        DECLARATION,
        "lib/tea.content.lr",
        "§ collection Tea from \"content/teas/*.md\" { string name }\n",
    ),
    place(
        "a tag",
        DECLARATION,
        "db/teas.lr",
        "§ tag Teas(string name)\n",
    ),
    place(
        "a tag's parameter",
        &[],
        "db/teas.lr",
        "tag Teas(§ string name)\n",
    ),
    place(
        "a session",
        DECLARATION,
        "lib/a.server.lr",
        "record Visit { string userId }\n§ @maxAge(30d) session Visit\n",
    ),
    place(
        "a cookie",
        DECLARATION,
        "lib/a.server.lr",
        "§ cookie string tea\n",
    ),
    place(
        "a metric",
        DECLARATION,
        "lib/a.server.lr",
        "record Labels { boolean isGreen }\n§ metric Counter<Labels> poured\n",
    ),
    place(
        "the config",
        DECLARATION,
        "app.config.lr",
        "§ config { navigation { keptPages: 3 } }\n",
    ),
    place(
        "an environment variable",
        DECLARATION,
        "app.config.lr",
        "config {\n  env {\n    § string teaKey\n  }\n}\n",
    ),
    place(
        "`tokens`",
        DECLARATION,
        "tokens.lr",
        "§ tokens {\n  color { ink: \"#111111\" }\n}\n",
    ),
    place(
        "a theme",
        DECLARATION,
        "tokens.lr",
        "tokens {\n  color { ink: \"#111111\" }\n}\n§ theme Dark {\n  color { ink: \"#eeeeee\" }\n}\n",
    ),
    place(
        "a test",
        DECLARATION,
        "lib/a.test.lr",
        "§ test \"one is one\" { assert 1 == 1 }\n",
    ),
];
