//! What an exposed function takes, gives and reports crosses between the browser and a server, so all of it has to be
//! data (Runtime → The wire format → Which types can travel as a value). A `Password` and an `Upload` go to a server
//! only, and a stream stays where it is, while its chunks and its error travel.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T031, T042};

use crate::marked_rows::{Around, assert_rows};
use crate::what_a_declaration_writes_down::assert_errors;

const TO_A_SERVER: &str = "sent to a server";
const TO_THE_BROWSER: &str = "sent to the browser";

fn whole(what: &str, verb: &'static str) -> Message {
    T042::Json { what, verb }.into()
}

fn in_a_field(ty: &str, field: &str, inner: &str, verb: &'static str) -> Message {
    T042::JsonField {
        ty,
        verb,
        field,
        inner,
    }
    .into()
}

#[test]
fn it_takes_data_and_passwords_and_files() {
    assert_errors(&[
        (
            "@public\nexpose function void run(«() => void» act) {}",
            vec![whole("A function", TO_A_SERVER)],
            "@public\nexpose function void run(Password password) {}",
        ),
        (
            "@public\nexpose function void find(«Regex» pattern) {}",
            vec![whole("`Regex`", TO_A_SERVER)],
            "@public\nexpose function void find(SignIn signIn) {}",
        ),
        (
            "@public\nexpose function void show(Place at, «Markup» title, «List<Watch>» all) {}",
            vec![
                whole("`Markup`", TO_A_SERVER),
                in_a_field("Watch", "stop", "a function", TO_A_SERVER),
            ],
            "@public\nexpose function void show(Place at, Upload photo, List<Upload> all) {}",
        ),
    ]);
}

#[test]
fn it_gives_data_and_no_password_and_no_file() {
    assert_errors(&[
        (
            "@public\nexpose function «Password» same(Password password) { return password }",
            vec![whole("`Password`", TO_THE_BROWSER)],
            "@public\nexpose function Place same(Place at) { return at }",
        ),
        (
            "@public\nexpose function «Result<SignIn, NotFound>» byName(string name) { return Err(NotFound) }",
            vec![in_a_field(
                "SignIn",
                "password",
                "`Password`",
                TO_THE_BROWSER,
            )],
            "@public\nexpose function Result<Place, NotFound> byName(string name) { return Err(NotFound) }",
        ),
        (
            "@public\nexpose function «Upload» same(Upload photo) { return photo }",
            vec![whole("`Upload`", TO_THE_BROWSER)],
            "@public\nexpose function Shape same(Shape shape) { return shape }",
        ),
        (
            "@public\nexpose function «List<Markup>» titles() { return [] }",
            vec![whole("`List<Markup>`", TO_THE_BROWSER)],
            "@public\nexpose function List<Place> places() { return [] }",
        ),
    ]);
}

#[test]
fn a_stream_sends_its_chunks_and_its_error() {
    assert_errors(&[
        (
            "@public\nexpose function «Stream<SignIn>» all() { log.info(\"none\") }",
            vec![in_a_field(
                "SignIn",
                "password",
                "`Password`",
                TO_THE_BROWSER,
            )],
            "@public\nexpose function Stream<Place> all() { log.info(\"none\") }",
        ),
        (
            "@public\nexpose function «Stream<string, Watch>» all() { log.info(\"none\") }",
            vec![in_a_field("Watch", "stop", "a function", TO_THE_BROWSER)],
            "@public\nexpose function Stream<string, NotFound> all() { log.info(\"none\") }",
        ),
    ]);
}

#[test]
fn what_it_reports_travels_too() {
    assert_errors(&[(
        "@public\nexpose function number count(string csv) reports «Watch» { return 1 }",
        vec![in_a_field("Watch", "stop", "a function", TO_THE_BROWSER)],
        "@public\nexpose function number count(string csv) reports Place { return 1 }",
    )]);
}

/// Nothing of it leaves the server.
#[test]
fn a_function_that_is_not_exposed_takes_and_gives_anything() {
    assert_errors(&[(
        "@public\nexpose function void run(«Watch» watch) {}",
        vec![in_a_field("Watch", "stop", "a function", TO_A_SERVER)],
        "function Watch run(Watch watch, Regex pattern) reports Watch { return watch }",
    )]);
}

fn no_request(function: &str) -> Vec<Message> {
    vec![T031::TakesRequest { function }.into()]
}

/// "A raw route … takes a `Request` and returns a `Response`. A provider also gets the `Request`. No other code sees
/// it" (API reference → 5.4 Raw routes).
#[test]
fn only_a_raw_route_and_a_provider_take_the_request() {
    const FILE: &str = "shop.server.lr";
    const ROUTE: &str = "routes/stats/route.server.lr";
    let rows = [
        (
            FILE,
            "@public\nexpose function string getStats(«Request» req) { return req.path }",
            no_request("getStats"),
        ),
        (
            FILE,
            "@public\nexpose function string getStats(string month, «Request» req) { return month }",
            no_request("getStats"),
        ),
        // A raw route with an `expose` too many.
        (
            ROUTE,
            "@public @get\nexpose function string getStats(«Request» req) { return req.path }",
            no_request("getStats"),
        ),
        (
            ROUTE,
            "@public @get\nfunction Response getStats(Request req) { return Response(200, body: req.path) }",
            vec![],
        ),
        (
            ROUTE,
            "@public @get\nfunction Response getStats(Request req, string? month) { return Response(200) }",
            vec![],
        ),
        // What it needs of the request comes from a provider.
        (
            FILE,
            "\
record Client { string name }

@provides
function Result<Client, Denial> client(Request req) {
  string? key = req.header(\"x-api-key\")
  if (key == null) { return Err(Unauthenticated) }
  return Ok(Client { name: key })
}

expose function string getStats() requires Client { return Client.name }
",
            vec![],
        ),
        (
            FILE,
            "@public\nexpose function string getStats(string month) { return month }",
            vec![],
        ),
    ];
    for (path, file, says) in rows {
        let around = Around {
            path,
            ..Around::default()
        };
        assert_rows(around, vec![(file, says)]);
    }
}
