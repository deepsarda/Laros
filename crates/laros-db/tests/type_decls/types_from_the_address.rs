//! The types of what a page, a public URL and a raw route take from their address: "a route parameter is any type with
//! a text form …. A catch-all parameter is a `List<string>`" (Language specification → Components, pages and layouts →
//! Parameters, rule 4), and "any other, on `@get` and `@delete`, and any other of a raw route" is "a type with a text
//! form, nullable, or a `List` or `Set` of one" (API reference → 5.1 Declaring an endpoint).
//!
//! Which parameter a folder fills is in `parameters_of_a_page`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T042, T044};

use crate::marked_rows::{Around, Row, assert_rows};

const TYPES: &str = "\
record User { string name }
union Color = Red | Blue
union Pay = Card(string no) | Cash
newtype Slug(string)
newtype Owner(User)
";

#[track_caller]
fn assert_in(path: &str, rows: Vec<Row<'_>>) {
    let around = Around {
        path,
        above: TYPES,
        ..Around::default()
    };
    assert_rows(around, rows);
}

#[track_caller]
fn assert_right(path: &str, rows: &[&str]) {
    assert_in(path, rows.iter().map(|&row| (row, vec![])).collect());
}

fn takes_the_rest(name: &str) -> Message {
    T044::TakesTheRest { name }.into()
}

/// `found` has no text form, so it can't come from a folder like `[id]`.
fn in_the_path(found: &str) -> Message {
    let (what, place) = (format!("`{found}`"), "a part of an address");
    T042::Text { what, place }.into()
}

fn behind_the_question_mark(found: &str) -> Message {
    let (what, place) = (format!("`{found}`"), "behind the `?` of an address");
    T042::Text { what, place }.into()
}

const PAGE: &str = "routes/orders/[id]/page.lr";
const CATCH_ALL: &str = "routes/docs/[...path]/page.lr";
const ROUTE: &str = "routes/api/orders/[id]/route.server.lr";
const CATCH_ALL_ROUTE: &str = "routes/files/[...path]/route.server.lr";

#[test]
fn a_folder_that_takes_the_rest_of_the_address_fills_a_list_of_strings() {
    assert_in(
        CATCH_ALL,
        vec![
            (
                "page Docs(«string» path) { <p>a</p> }",
                vec![takes_the_rest("path")],
            ),
            (
                "page Docs(«List<Slug>» path) { <p>a</p> }",
                vec![takes_the_rest("path")],
            ),
            // It's an empty list where the address ends there, and never `null`.
            (
                "page Docs(«List<string>?» path) { <p>a</p> }",
                vec![takes_the_rest("path")],
            ),
            (
                "page Docs(«Set<string>» path) { <p>a</p> }",
                vec![takes_the_rest("path")],
            ),
            (
                "page Docs(«User» path) { <p>a</p> }",
                vec![takes_the_rest("path")],
            ),
            (
                "page Docs(List<string> path) { <p>@{path.length}</p> }",
                vec![],
            ),
        ],
    );
    assert_in(
        CATCH_ALL_ROUTE,
        vec![
            (
                "@public @get expose function string file(«string» path) { return \"\" }",
                vec![takes_the_rest("path")],
            ),
            (
                "@public @get function Response file(Request req, «string» path) { return Response(200) }",
                vec![takes_the_rest("path")],
            ),
            (
                "@public @put expose function void save(«string» path, User by) { }",
                vec![takes_the_rest("path")],
            ),
            (
                "@public @get expose function string file(List<string> path) { return path.join(\"/\") }",
                vec![],
            ),
            (
                "@public @get function Response file(Request req, List<string> path) { return Response(200) }",
                vec![],
            ),
        ],
    );
}

#[test]
fn what_a_folder_fills_has_to_have_a_text_form() {
    let amount = T042::Amount {
        place: "a part of an address",
    };
    assert_in(
        PAGE,
        vec![
            (
                "page Order(«User» id) { <p>a</p> }",
                vec![in_the_path("User")],
            ),
            (
                "page Order(«User?» id) { <p>a</p> }",
                vec![in_the_path("User?")],
            ),
            (
                "page Order(«Owner» id) { <p>a</p> }",
                vec![in_the_path("Owner")],
            ),
            // One of its cases holds something.
            (
                "page Order(«Pay» id) { <p>a</p> }",
                vec![in_the_path("Pay")],
            ),
            (
                "page Order(«Money<Currency>» id) { <p>a</p> }",
                vec![amount.into()],
            ),
            // A folder is there once, so it's one text.
            (
                "page Order(«List<string>» id) { <p>a</p> }",
                vec![in_the_path("List<string>")],
            ),
            (
                "page Order(«Set<Color>» id) { <p>a</p> }",
                vec![in_the_path("Set<Color>")],
            ),
        ],
    );
    assert_right(
        PAGE,
        &[
            "page Order(string id) { <p>a</p> }",
            "page Order(number id) { <p>a</p> }",
            "page Order(boolean id) { <p>a</p> }",
            "page Order(PlainDate id) { <p>a</p> }",
            "page Order(Instant id) { <p>a</p> }",
            "page Order(TimeZone id) { <p>a</p> }",
            "page Order(Duration id) { <p>a</p> }",
            "page Order(Percent id) { <p>a</p> }",
            "page Order(Currency id) { <p>a</p> }",
            "page Order(Url id) { <p>a</p> }",
            "page Order(Color id) { <p>a</p> }",
            "page Order(Slug id) { <p>a</p> }",
            "page Order(Slug? id) { <p>a</p> }",
        ],
    );
    // Each method answers at the same address. Behind a `@post`, only what the body gives may be a record.
    assert_in(
        ROUTE,
        vec![
            (
                "@public @get expose function string order(«User» id) { return \"\" }",
                vec![in_the_path("User")],
            ),
            (
                "@public @post expose function void pay(«User» id, User by, Pay with, List<User> others) { }",
                vec![in_the_path("User")],
            ),
            (
                "@public @post function Response pay(Request req, «User» id) { return Response(200) }",
                vec![in_the_path("User")],
            ),
        ],
    );
}

#[test]
fn what_stands_behind_the_question_mark_has_a_text_form_or_is_several_of_one() {
    let amount = T042::Amount {
        place: "behind the `?` of an address",
    };
    assert_in(
        ROUTE,
        vec![
            (
                "@public @get expose function string find(string id, «User» by, «Pay» with) { return \"\" }",
                vec![
                    behind_the_question_mark("User"),
                    behind_the_question_mark("Pay"),
                ],
            ),
            (
                "@public @get expose function string find(«Money<Currency>» most) { return \"\" }",
                vec![amount.into()],
            ),
            (
                "@public @get expose function string find(«List<User>» by) { return \"\" }",
                vec![behind_the_question_mark("List<User>")],
            ),
            // With no `?color=`, the list is empty.
            (
                "@public @get expose function string find(«List<string>?» color) { return \"\" }",
                vec![behind_the_question_mark("List<string>?")],
            ),
            (
                "@public @delete expose function void remove(string id, «User» by) { }",
                vec![behind_the_question_mark("User")],
            ),
            // A raw route reads its body itself, whatever its method is.
            (
                "@public @get function Response find(Request req, «Bytes?» etag) { return Response(200) }",
                vec![behind_the_question_mark("Bytes?")],
            ),
            (
                "@public @post function Response save(Request req, «User» by) { return Response(200) }",
                vec![behind_the_question_mark("User")],
            ),
        ],
    );
    assert_right(
        ROUTE,
        &[
            "@public @get expose function string find(Slug id, string q, number? page) { return q }",
            "@public @get expose function string find(PlainDate from, Color color, Link? next) { return \"\" }",
            "@public @get expose function string find(List<string> tags, Set<Color> color) { return \"\" }",
            "@public @delete expose function void remove(string id, Set<Slug> also) { }",
            "@public @get function Response find(Request req, string? q, Set<Color> color) { return Response(200) }",
            "@public @post function Response save(Request req, string id, number? page) { return Response(200) }",
        ],
    );
}

/// "A JSON object in the body, one field per parameter", which may be "anything a server function can take".
#[test]
fn the_body_of_a_public_url_may_hold_a_record() {
    assert_right(
        ROUTE,
        &[
            "@public @post expose function void save(string id, User by, Pay with, List<User> others) { }",
            "@public @put expose function void save(User by) { }",
            "@public @patch expose function void save(string id, User? by) { }",
        ],
    );
    // One that has no public URL is only called by the app itself.
    assert_right(
        "lib/orders.server.lr",
        &["@public expose function string find(User by, List<Pay> with) { return \"\" }"],
    );
}
