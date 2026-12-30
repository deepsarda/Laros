//! "Each route parameter is named by a folder. … A parameter that no folder names is a compile error. A folder that no
//! parameter names still matches its part of the URL" (Language specification → Components, pages and layouts →
//! Parameters, rule 5).

use laros_diagnostics::Message;
use laros_diagnostics::messages::T044;

use crate::marked_rows::{Around, assert_rows};

/// Checks each page with the error at its `«…»`, or none for a right one.
#[track_caller]
fn assert_errors(rows: Vec<(&str, &str, Option<Message>)>) {
    for (path, page, says) in rows {
        let around = Around {
            path,
            ..Around::default()
        };
        assert_rows(around, vec![(page, says.into_iter().collect())]);
    }
}

fn other_folder(name: &str, folder: &str) -> Option<Message> {
    Some(T044::OtherFolder { name, folder }.into())
}

/// Where the path has no folder in brackets to take a value from, it's most likely one behind the `?` of the address.
fn no_folder(name: &str) -> Option<Message> {
    Some(T044::NoFolder { name }.into())
}

#[test]
fn a_parameter_that_no_folder_names_is_an_error() {
    assert_errors(vec![
        (
            "routes/blog/[slug]/page.lr",
            "page BlogPostPage(«string id») { <p>@{id}</p> }",
            other_folder("id", "slug"),
        ),
        (
            "routes/shop/[shop]/orders/[order]/page.lr",
            "page OrderPage(string shop, «number id») { <p>@{shop} @{id}</p> }",
            other_folder("id", "order"),
        ),
        (
            "routes/docs/[...path]/page.lr",
            "page Docs(«List<string> parts») { <p>@{parts.length}</p> }",
            other_folder("parts", "path"),
        ),
        // The one folder in brackets has its parameter already.
        (
            "routes/blog/[slug]/page.lr",
            "page BlogPostPage(string slug, «string q») { <p>@{slug} @{q}</p> }",
            no_folder("q"),
        ),
        // It takes a folder's value "like any page".
        (
            "routes/blog/[slug]/not-found.lr",
            "page PostNotFound(«string id») { <p>No post called @{id}</p> }",
            other_folder("id", "slug"),
        ),
        // The name of a group isn't in the address, and neither is a folder without brackets a parameter.
        (
            "routes/(app)/search/page.lr",
            "page Search(«string app») { <p>@{app}</p> }",
            no_folder("app"),
        ),
        (
            "routes/search/page.lr",
            "page Search(«string q») { <p>@{q}</p> }",
            no_folder("q"),
        ),
    ]);
}

#[test]
fn a_page_takes_the_values_of_the_folders_that_it_needs() {
    assert_errors(vec![
        (
            "routes/blog/[slug]/page.lr",
            "page BlogPostPage(string slug) { <p>@{slug}</p> }",
            None,
        ),
        // It answers the address, and doesn't get that part of it.
        (
            "routes/blog/[slug]/page.lr",
            "page BlogPostPage() { <p>A post</p> }",
            None,
        ),
        (
            "routes/shop/[shop]/orders/[order]/page.lr",
            "page OrderPage(string order) { <p>@{order}</p> }",
            None,
        ),
        // In another order, and with other types.
        (
            "routes/shop/[shop]/orders/[order]/page.lr",
            "newtype OrderId(number)\npage OrderPage(OrderId order, string shop) { <p>@{shop} @{order.value}</p> }",
            None,
        ),
        // The folder is further up.
        (
            "routes/shop/[shop]/reviews/page.lr",
            "page Reviews(string shop) { <p>@{shop}</p> }",
            None,
        ),
        (
            "routes/(app)/[team]/(settings)/members/page.lr",
            "page Members(string team) { <p>@{team}</p> }",
            None,
        ),
        (
            "routes/docs/[...path]/page.lr",
            "page Docs(List<string> path) { <p>@{path.length}</p> }",
            None,
        ),
        (
            "routes/blog/[slug]/not-found.lr",
            "page PostNotFound(string slug) { <p>No post called @{slug}</p> }",
            None,
        ),
        // A value behind the `?` is a field of the body.
        (
            "routes/search/page.lr",
            "page Search() {\n  url mut string q = \"\"\n  <p>@{q}</p>\n}",
            None,
        ),
        // What isn't a page takes anything, under a folder in brackets too.
        (
            "routes/blog/[slug]/card.component.lr",
            "component Card(string id) { <p>@{id}</p> }",
            None,
        ),
        (
            "routes/blog/[slug]/layout.lr",
            "layout PostLayout(Markup children) { <main>@{children}</main> }",
            None,
        ),
    ]);
}
