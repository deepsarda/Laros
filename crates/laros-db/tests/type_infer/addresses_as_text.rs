//! An address that's written as a text: a `Link`, like the one of an `href`, and a `Url`. Each is read when the app is
//! built, as far as it's written out, and may have values in it (Language specification → Lexical structure → A string
//! literal as another type's literal, rule 4).

use laros_diagnostics::messages::{T011, T039, T040};

use crate::programs::{Around, Says, assert_rows, assert_rows_alone};

const IN_MARKUP: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
component Goes(Link to) { <a href=@{to}>a</a> }
component Feed(Url from) { <p>@{from.text}</p> }
component Show(Link link, Url base, string text, string? maybe, number id, PlainDate day, List<string> names) {
",
    after: "\n}\n",
};

const IN_CODE: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Shop { string name; Url site }
function void open(Url at) {}
function void show(Url base, string host, string text, number id, PlainDate day) {
  ",
    after: "\n}\n",
};

fn leads_nowhere(address: &str, path: &str) -> Vec<Says> {
    vec![T039::LeadsNowhere { address, path }.into()]
}

fn runs_code() -> Vec<Says> {
    vec![T039::RunsCode {}.into()]
}

fn one_value() -> Vec<Says> {
    vec![T039::OneValue {}.into()]
}

fn other_scheme(scheme: &str) -> Vec<Says> {
    vec![T040::UrlScheme { scheme }.into()]
}

fn starts_with_a_value() -> Vec<Says> {
    vec![T040::UrlFromValue {}.into()]
}

fn no_url(text: &str) -> Vec<Says> {
    let (r#type, example) = ("Url", "https://example.com");
    vec![
        T040::Unreadable {
            text,
            r#type,
            example,
        }
        .into(),
    ]
}

/// A page of the app begins with a `/`, and another site with its scheme (Language specification → Markup → Links).
#[test]
fn a_link_in_quotes_says_where_it_leads_from() {
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<a href=\"/about\">a</a>", &[]),
            ("<a href=\"#top\">a</a>", &[]),
            ("<a href=\"?page=2\">a</a>", &[]),
            ("<a href=\"https://example.com\">a</a>", &[]),
            ("<a href=\"//example.com\">a</a>", &[]),
            ("<a href=\"mailto:hi@example.com\">a</a>", &[]),
            ("<a href=\"tel:+911234567890\">a</a>", &[]),
            ("<a href=\"/blog/@{text}\">a</a>", &["text: string"]),
            ("<Goes to=\"/about\" />", &[]),
        ],
        vec![
            ("<a «href»=\"about\">a</a>", leads_nowhere("about", "about")),
            (
                "<a «href»=\"./about\">a</a>",
                leads_nowhere("./about", "about"),
            ),
            (
                "<a «href»=\"../blog/new\">a</a>",
                leads_nowhere("../blog/new", "blog/new"),
            ),
            (
                "<a «href»=\"example.com\">a</a>",
                leads_nowhere("example.com", "example.com"),
            ),
            // An empty address is shown with its quotes.
            ("<a «href»=\"\">a</a>", leads_nowhere("\"\"", "")),
            (
                "<a «href»=\"@{text}/edit\">a</a>",
                leads_nowhere("@{…}/edit", "@{…}/edit"),
            ),
            (
                "<img «src»=\"cover.png\" alt=\"a\" />",
                leads_nowhere("cover.png", "cover.png"),
            ),
            ("<Goes «to»=\"about\" />", leads_nowhere("about", "about")),
            (
                "<Goes «to»=\"a/@{link}\" />",
                leads_nowhere("a/@{…}", "a/@{…}"),
            ),
        ],
    );
}

/// "A `Link` can't hold a `javascript:` address, written or computed" (Language specification → Markup → What an HTML
/// attribute takes, rule 2). A browser reads one with capitals, or with white space in it, the same way.
#[test]
fn a_link_in_quotes_runs_no_code() {
    assert_rows_alone(
        IN_MARKUP,
        &[("<a href=\"/docs/javascript:void\">a</a>", &[])],
        vec![
            ("<a «href»=\"javascript:void(0)\">a</a>", runs_code()),
            ("<a «href»=\"JavaScript:void(0)\">a</a>", runs_code()),
            ("<a «href»=\" javascript:void(0)\">a</a>", runs_code()),
            ("<a «href»=\"java\tscript:void(0)\">a</a>", runs_code()),
            ("<a «href»=\"java\nscript:void(0)\">a</a>", runs_code()),
            ("<a «href»=\"javascript:show(@{id})\">a</a>", runs_code()),
            ("<Goes «to»=\"javascript:void(0)\" />", runs_code()),
        ],
    );
}

#[test]
fn an_address_that_is_one_value_stands_without_quotes() {
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<a href=@{link}>a</a>", &["link: Link"]),
            (
                "<a href=@{Link.parse(text)}>a</a>",
                &["Link: no type", "text: string", "Link.parse(text): Link?"],
            ),
            ("<Goes to=@{link} />", &["link: Link"]),
        ],
        vec![
            ("<a «href»=\"@{link}\">a</a>", one_value()),
            ("<a «href»=\"@{text}\">a</a>", one_value()),
            ("<Goes «to»=\"@{link}\" />", one_value()),
        ],
    );
}

/// A picture may come from any site, so a text from your data is read as a `Url` there (Language specification → Markup →
/// What an HTML attribute takes, the row of a media source).
#[test]
fn the_address_of_a_picture_that_is_one_value_stands_without_quotes_as_a_url() {
    let one_source = |attribute: &str| -> Vec<Says> { vec![T039::OneSource { attribute }.into()] };
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<img src=@{base} alt=\"a\" />", &["base: Url"]),
            (
                "<img src=@{Url.parse(text)} alt=\"a\" />",
                &["Url: no type", "text: string", "Url.parse(text): Url?"],
            ),
            (
                "<video src=@{base} poster=@{Url.parse(text)}></video>",
                &[
                    "base: Url",
                    "Url: no type",
                    "text: string",
                    "Url.parse(text): Url?",
                ],
            ),
            // More than one value is an address with its parts filled in.
            (
                "<img src=\"/photos/@{text}.jpg\" alt=\"a\" />",
                &["text: string"],
            ),
        ],
        vec![
            ("<img «src»=\"@{base}\" alt=\"a\" />", one_source("src")),
            ("<img «src»=\"@{text}\" alt=\"a\" />", one_source("src")),
            (
                "<video src=@{base} «poster»=\"@{text}\"></video>",
                one_source("poster"),
            ),
        ],
    );
}

/// "Each inserted value is encoded for the part of the address it's in", so it's anything that has one text.
#[test]
fn an_address_takes_each_value_that_has_one_text() {
    assert_rows_alone(
        IN_MARKUP,
        &[
            (
                "<Goes to=\"/a/@{id}/@{link}\" />",
                &["id: number", "link: Link"],
            ),
            ("<a href=\"/day?of=@{day}\">a</a>", &["day: PlainDate"]),
            ("<Goes to=\"/day?of=@{day}\" />", &["day: PlainDate"]),
            (
                "<Feed from=\"https://example.com/@{day}/@{id}\" />",
                &["day: PlainDate", "id: number"],
            ),
        ],
        vec![
            (
                "<Goes to=\"/a/@{«names»}\" />",
                vec![
                    T011::NotTextInterp {
                        found: "List<string>",
                    }
                    .into(),
                ],
            ),
            (
                "<Goes to=\"/a/@{«maybe»}\" />",
                vec![
                    T011::MaybeNullInText {
                        shown: "maybe",
                        ty: "string?",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// "A web address: `http` or `https`, and nothing else" (API reference → 1.14 `Url`).
#[test]
fn a_url_in_quotes_is_a_whole_address_of_the_web() {
    assert_rows(
        IN_CODE,
        &[
            (
                "Url site = \"https://example.com\"",
                &["\"https://example.com\": Url"],
            ),
            (
                "Url api = \"http://localhost:3000\"",
                &["\"http://localhost:3000\": Url"],
            ),
            (
                "Url api = \"http://[::1]:3000/v1\"",
                &["\"http://[::1]:3000/v1\": Url"],
            ),
            (
                "Url site = \"HTTPS://example.com/a?b=c:d#e\"",
                &["\"HTTPS://example.com/a?b=c:d#e\": Url"],
            ),
            (
                "Url site = Url(\"https://example.com\")",
                &[
                    "\"https://example.com\": Url",
                    "Url(\"https://example.com\"): Url",
                ],
            ),
            (
                "open(\"https://example.com\")",
                &[
                    "\"https://example.com\": Url",
                    "open(\"https://example.com\"): void",
                ],
            ),
            // What the errors below say to write.
            (
                "Link mail = \"mailto:hi@example.com\"",
                &["\"mailto:hi@example.com\": Link"],
            ),
            // Where a `string` is expected, it's any text.
            (
                "string shown = \"localhost:3000\"",
                &["\"localhost:3000\": string"],
            ),
        ],
        vec![
            ("Url files = «\"ftp://example.com/a\"»", other_scheme("ftp")),
            (
                "Url mail = «\"mailto:hi@example.com\"»",
                other_scheme("mailto"),
            ),
            (
                "Url bad = Url(«\"javascript:alert(1)\"»)",
                other_scheme("javascript"),
            ),
            // `localhost` stands where the scheme does.
            ("Url api = «\"localhost:3000\"»", other_scheme("localhost")),
            ("Url site = «\"example.com\"»", no_url("example.com")),
            ("Url site = Url(«\"example.com\"»)", no_url("example.com")),
            ("Url site = «\"//example.com\"»", no_url("//example.com")),
            // The path of a page is a `Link`.
            (
                "Url orders = «\"/v1/orders\"»",
                vec![T040::PathForUrl { path: "/v1/orders" }.into()],
            ),
            (
                "Url site = «\"https:/example.com\"»",
                no_url("https:/example.com"),
            ),
            ("Url site = «\"https://\"»", no_url("https://")),
            (
                "Url site = «\"https://my shop.com\"»",
                no_url("https://my shop.com"),
            ),
            // An empty text is shown with its quotes.
            ("Url site = «\"\"»", no_url("\"\"")),
            // An argument and a field.
            ("open(«\"example.com\"»)", no_url("example.com")),
            (
                "Shop shop = Shop { name: \"a\", site: «\"example.com\"» }",
                no_url("example.com"),
            ),
        ],
    );
}

#[test]
fn a_url_in_quotes_has_values_behind_its_scheme_only() {
    assert_rows(
        IN_CODE,
        &[
            (
                "Url user = \"https://api.example.com/users/@{id}\"",
                &["id: number", "\"https://api.example.com/users/@{id}\": Url"],
            ),
            (
                "Url users = \"https://@{host}/users?since=@{day}\"",
                &[
                    "host: string",
                    "day: PlainDate",
                    "\"https://@{host}/users?since=@{day}\": Url",
                ],
            ),
            // What the errors below say to write.
            (
                "Url orders = base.with(path: \"/v1/orders\")",
                &[
                    "base: Url",
                    "\"/v1/orders\": string",
                    "base.with(path: \"/v1/orders\"): Url",
                ],
            ),
            (
                "Url? site = Url.parse(text)",
                &["Url: no type", "text: string", "Url.parse(text): Url?"],
            ),
        ],
        vec![
            ("Url orders = «\"@{base}/v1\"»", starts_with_a_value()),
            ("Url orders = «\"@{text}/v1\"»", starts_with_a_value()),
            ("Url site = «\"@{base}\"»", starts_with_a_value()),
            ("Url site = «\"www.@{host}.com\"»", no_url("www.@{…}.com")),
        ],
    );
}

/// In an attribute, the error is at its name, like each error about its text.
#[test]
fn a_url_in_the_quotes_of_an_attribute_is_read_too() {
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<Feed from=\"https://example.com\" />", &[]),
            ("<Feed from=@{base} />", &["base: Url"]),
        ],
        vec![
            ("<Feed «from»=\"example.com\" />", no_url("example.com")),
            ("<Feed «from»=\"feed:example.com\" />", other_scheme("feed")),
            ("<Feed «from»=\"@{base}/v1\" />", starts_with_a_value()),
        ],
    );
}
