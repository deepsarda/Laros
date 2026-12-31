//! Where a link may lead: "A path that starts with `/` must lead somewhere in your app: a page, a `@get` handler, a
//! file in `static/`, or a file Laros generates like `/sitemap.xml`" (Guide → Links). The everyday mistakes stand in
//! `links_in_the_app.txt` of `laros-test-support`, and what an edit works out again in `links_after_an_edit` of the
//! firewall tests.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F059, F066};

use crate::routes::{assert_errors, says};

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
