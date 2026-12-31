//! Where a link may lead: "A path that starts with `/` must lead somewhere in your app: a page, a `@get` handler, a
//! file in `static/`, or a file Laros generates like `/sitemap.xml`" (Guide → Links). The everyday mistakes stand in
//! `links_in_the_app.txt` of `laros-test-support`, and what an edit works out again in `links_after_an_edit` of the
//! firewall tests.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F059, F066, T011};

use crate::routes::{Told, assert_errors, says};

const HOME: &str = "routes/page.lr";

/// The page at `/` of an app, whose markup is `markup`. It has the value `word`.
fn home(markup: &str) -> String {
    format!(
        "\
import {{ Card }} from \"~/ui/card.component\"
page Home() {{
  url mut string word = \"\"
  <main>
    {markup}
  </main>
}}
"
    )
}

const APP: [(&str, &str); 7] = [
    (
        "ui/card.component.lr",
        "component Card(Link to) { <a href=@{to}>More</a> }",
    ),
    ("routes/about/page.lr", "page About() { <h1>About</h1> }"),
    (
        "routes/(shop)/teas/[slug]/page.lr",
        "page Tea(string slug) { <h1>@{slug}</h1> }",
    ),
    (
        "routes/docs/[...path]/page.lr",
        "page Docs(List<string> path) { <h1>@{path.length}</h1> }",
    ),
    (
        "routes/prices.csv/route.server.lr",
        "@public @get\nfunction Response prices(Request req) { return Response(200) }",
    ),
    (
        "routes/logout/route.server.lr",
        "@public @post\nfunction Response logout(Request req) { return Response(200) }",
    ),
    ("static/flags/in.svg", "<svg></svg>"),
];

fn with_home(markup: &str) -> Vec<(&'static str, String)> {
    let app = APP.iter().map(|&(path, text)| (path, text.to_owned()));
    app.chain([(HOME, home(markup))]).collect()
}

#[track_caller]
fn assert_right(markup: &str) {
    let files = with_home(markup);
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    println!("{markup}");
    assert_errors(&files, &[]);
}

#[track_caller]
fn assert_mistake(markup: &str, message: impl Into<Message>) {
    let files = with_home(markup);
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    println!("{markup}");
    assert_errors(&files, &[says(HOME, "href", message)]);
}

#[test]
fn a_link_leads_to_a_page_a_function_with_get_a_file_or_one_that_laros_makes() {
    for address in [
        "/",
        "/about",
        "/about/",
        "/about?from=home#team",
        "/teas/oolong",
        "/docs/a/b/c",
        "/prices.csv",
        "/flags/in.svg",
        "/sitemap.xml",
        "/robots.txt",
    ] {
        assert_right(&format!("<a href=\"{address}\">Go on</a>"));
    }
}

/// A group's folder "adds nothing" to an address, and the rest of one takes at least one part.
#[test]
fn a_link_that_is_nearly_an_address_of_the_app_leads_nowhere() {
    let page = |address, file| Message::from(F066::Page { address, file });
    let near = |address, near| Message::from(F066::Near { address, near });
    let rows = [
        ("/abuot", near("/abuot", "/about")),
        (
            "/shop/teas/oolong",
            near("/shop/teas/oolong", "/teas/[slug]"),
        ),
        ("/teas", page("/teas", "routes/teas/page.lr")),
        ("/docs", page("/docs", "routes/docs/page.lr")),
        ("/about/us", page("/about/us", "routes/about/us/page.lr")),
    ];
    for (address, message) in rows {
        assert_mistake(&format!("<a href=\"{address}\">Go on</a>"), message);
    }
}

/// A value stands for one part of the address, or for a piece of it.
#[test]
fn a_value_in_an_address_leads_to_a_folder_in_brackets_or_to_a_file_that_it_could_be() {
    for address in [
        "/teas/@{word}",
        "/teas/green-@{word}",
        "/docs/@{word}/first",
        "/flags/@{word}.svg",
    ] {
        assert_right(&format!("<a href=\"{address}\">Go on</a>"));
    }
    let edit = F066::Page {
        address: "/teas/@{…}/edit",
        file: "routes/teas/[id]/edit/page.lr",
    };
    assert_mistake("<a href=\"/teas/@{word}/edit\">Go on</a>", edit);
    // Not every word is `about`.
    let any = F066::Page {
        address: "/@{…}",
        file: "routes/[id]/page.lr",
    };
    assert_mistake("<a href=\"/@{word}\">Go on</a>", any);
}

/// A click on a link sends a `GET`. A `Link` that's passed on may be for something else.
#[test]
fn a_link_to_a_function_with_post_is_wrong_where_a_click_follows_it() {
    let message = F066::OtherMethod {
        address: "/logout",
        method: "POST",
    };
    assert_mistake("<a href=\"/logout\">Sign out</a>", message);
    assert_right("<Card to=\"/logout\" />");
}

/// What's missing in the page's file is the one mistake.
#[test]
fn a_link_to_a_page_whose_file_is_still_empty_has_no_error() {
    let empty = "routes/news/page.lr";
    let home = home("<a href=\"/news\">News</a>");
    let files = [APP[0], (HOME, &*home), (empty, "")];
    let (what, example) = ("page", "page Home() { <h1>Hello</h1> }");
    assert_errors(&files, &[says(empty, "", F059 { what, example })]);
}

/// An app with a page for each type that an address can have, and the invoice `one` in the page at `/`.
fn with_values(markup: &str) -> Vec<(&'static str, String)> {
    let home = format!(
        "\
import {{ Invoice, ProductId }} from \"~/lib/ids\"
page Home() {{
  Invoice one = Invoice {{ id: 1, customer: \"Asha\", product: ProductId(\"tea\"), note: null }}
  {markup}
}}
"
    );
    let ids = "\
newtype ProductId(string)
record Invoice { number id; string customer; ProductId product; string? note }
";
    let product =
        "import { ProductId } from \"~/lib/ids\"\npage Product(ProductId id) { <h1>@{id}</h1> }";
    let pages = [
        ("lib/ids.lr", ids),
        (
            "routes/invoices/[id]/page.lr",
            "page OneInvoice(number id) { <h1>@{id}</h1> }",
        ),
        ("routes/products/[id]/page.lr", product),
        (
            "routes/blog/[slug]/page.lr",
            "page Post(string slug) { <h1>@{slug}</h1> }",
        ),
        (
            "routes/docs/[...path]/page.lr",
            "page Docs(List<string> path) { <h1>@{path.length}</h1> }",
        ),
        (
            "routes/files/[id]/page.lr",
            "page File() { <h1>A file</h1> }",
        ),
        (
            "routes/days/[day]/page.lr",
            "page Day(PlainDate day) { <h1>A day</h1> }",
        ),
    ];
    let pages = pages.map(|(path, text)| (path, text.to_owned()));
    pages.into_iter().chain([(HOME, home)]).collect()
}

#[track_caller]
fn assert_values(markup: &str, expected: &[Told]) {
    let files = with_values(markup);
    let files: Vec<_> = files.iter().map(|(path, text)| (*path, &**text)).collect();
    println!("{markup}");
    assert_errors(&files, expected);
}

/// "Each segment must fit the folder it matches", and "a bracketed folder that the page takes no value from fits any
/// text".
#[test]
fn a_value_in_a_link_has_the_type_that_the_page_takes_there() {
    for address in [
        "/invoices/@{one.id}",
        "/invoices/@{one.id + 1}?of=@{one.customer}#@{one.customer}",
        "/invoices/12",
        "/products/@{one.product}",
        "/products/tea",
        "/blog/@{one.customer}",
        "/blog/@{one.note ?? \\\"none\\\"}",
        "/docs/@{one.id}/@{one.customer}",
        "/files/@{one.id}",
        "/files/@{one.customer}",
        "/days/@{PlainDate(\\\"2026-10-03\\\")}",
        "/days/2026-10-03",
    ] {
        let address = address.replace("\\\"", "\"");
        assert_values(&format!("<a href=\"{address}\">Go on</a>"), &[]);
    }
}

#[test]
fn a_value_of_another_type_than_the_page_takes_is_wrong_where_it_stands() {
    let rows = [
        ("/invoices", "one.customer", "id", "number", "string"),
        ("/invoices", "one.product", "id", "number", "ProductId"),
        ("/products", "one.customer", "id", "ProductId", "string"),
        ("/blog", "one.id", "slug", "string", "number"),
        ("/days", "one.customer", "day", "PlainDate", "string"),
    ];
    for (folder, value, param, ty, found) in rows {
        let address = format!("{folder}/[{param}]");
        let message = F066::WrongValue {
            address,
            ty,
            found,
            param,
        };
        let markup = format!("<a href=\"{folder}/@{{{value}}}\">Go on</a>");
        assert_values(&markup, &[says(HOME, value, message)]);
    }
}

/// "`\"/blog/post-@{id}\"` is text, so it fits a `string` parameter and not a `number` one."
#[test]
fn a_text_in_a_link_fits_a_page_that_takes_a_text_and_none_that_takes_a_number() {
    assert_values("<a href=\"/blog/post-@{one.id}\">Go on</a>", &[]);
    let address = "/invoices/[id]";
    let (ty, found, param) = ("number", "string", "id");
    let mixed = F066::WrongValue {
        address,
        ty,
        found,
        param,
    };
    let markup = "<a href=\"/invoices/no-@{one.id}\">Go on</a>";
    assert_values(markup, &[says(HOME, "href", mixed)]);
    let text = "abc";
    let written = F066::WrongText { address, ty, text };
    let markup = "<a href=\"/invoices/abc\">Go on</a>";
    assert_values(markup, &[says(HOME, "href", written)]);
}

/// A value that has a mistake of its own gets no second one.
#[test]
fn a_value_in_a_link_that_is_wrong_by_itself_is_one_error() {
    let markup = "<a href=\"/invoices/@{one.note}\">Go on</a>";
    let null = T011::MaybeNullInText {
        shown: "one.note",
        ty: "string?",
    };
    assert_values(markup, &[says(HOME, "one.note", null)]);
}
