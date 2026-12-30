//! "`http` runs on a server. In browser code, use `http.browser`" (API reference → 7.1 and 7.2): in a component, a page
//! and a layout, a client file and a worker file.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T018;

use crate::clauses::assert_errors_beside;

const PAGE: &str = "routes/rates/page.lr";
const LAYOUT: &str = "routes/rates/layout.lr";
const COMPONENT: &str = "ui/rates.component.lr";
const CLIENT: &str = "lib/rates.client.lr";
const WORKER: &str = "lib/rates.worker.lr";
const SERVER: &str = "rates.server.lr";

const FILES: &[(&str, &str)] = &[(
    "app.config.lr",
    "\
config {
  publicUrl: \"https://shop.example\"
  destinations { rates: Destination { url: \"https://rates.example\" } }
}
",
)];

#[track_caller]
fn assert_errors(rows: Vec<(&'static str, &'static str, Vec<Message>)>) {
    assert_errors_beside(FILES, |_| String::new(), rows);
}

fn on_a_server() -> Vec<Message> {
    vec![T018::HttpInBrowser {}.into()]
}

#[test]
fn a_body_reads_with_http_browser() {
    assert_errors(vec![
        (
            COMPONENT,
            "\
component Rates() {
  derived string rate = await «http».get<string>(\"https://rates.example/inr\")
  <p>@{rate}</p>
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  Async<string, HttpError> rate = «http».get<string>(\"https://rates.example/inr\")
  match (rate) {
    Pending => <p>…</p>
    Failed => <p>No rate</p>
    Done(string value) => <p>@{value}</p>
  }
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  Async<string, HttpError> rate = http.browser.get<string>(\"https://rates.example/inr\")
  match (rate) {
    Pending => <p>…</p>
    Failed => <p>No rate</p>
    Done(string value) => <p>@{value}</p>
  }
}",
            vec![],
        ),
        (
            PAGE,
            "\
page RatesPage() {
  derived string rate = await «http».get<string>(\"https://rates.example/inr\")
  <p>@{rate}</p>
}",
            on_a_server(),
        ),
        (
            LAYOUT,
            "\
layout RatesLayout(Markup children) {
  derived string rate = await «http».get<string>(\"https://rates.example/inr\")
  <p>@{rate}</p>
  <main>@{children}</main>
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  mount string rate = «http».get<string>(\"https://rates.example/inr\")
  <p>Rates</p>
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  mount Async<string, HttpError> rate = http.browser.get<string>(\"https://rates.example/inr\")
  <p>Rates</p>
}",
            vec![],
        ),
    ]);
}

#[test]
fn a_handler_and_the_function_of_an_action_do_too() {
    assert_errors(vec![
        (
            COMPONENT,
            "\
component Rates() {
  mut string rate = \"\"
  <button on:click=@{() => { rate = «http».get<string>(\"https://rates.example/inr\") }}>@{rate}</button>
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  Action<void, void, HttpError> sending = action(() => «http».post<void>(\"https://rates.example/ask\", body: \"inr\"))
  <button on:click=@{() => sending.run()}>Ask</button>
}",
            on_a_server(),
        ),
        (
            COMPONENT,
            "\
component Rates() {
  Action<void, void, HttpError> sending = action(() => http.browser.post<void>(\"https://rates.example/ask\", body: \"inr\"))
  <button on:click=@{() => sending.run()}>Ask</button>
}",
            vec![],
        ),
    ]);
}

#[test]
fn so_do_the_files_that_run_only_in_the_browser() {
    assert_errors(vec![
        (
            CLIENT,
            "export function Result<string, HttpError> rate() { return «http».get<string>(\"https://rates.example/inr\") }",
            on_a_server(),
        ),
        (
            CLIENT,
            "\
export function Result<string, HttpError> rate() {
  return Ok(http.browser.get<string>(\"https://rates.example/inr\")?)
}",
            vec![],
        ),
        (
            WORKER,
            "\
export function Result<string, HttpError> rate() {
  return Ok(«http».get<string>(\"https://rates.example/inr\")?)
}",
            on_a_server(),
        ),
        (
            WORKER,
            "\
export function Result<string, HttpError> rate() {
  return Ok(http.browser.get<string>(\"https://rates.example/inr\")?)
}",
            vec![],
        ),
    ]);
}

#[test]
fn a_server_file_calls_http() {
    assert_errors(vec![
        (
            SERVER,
            "\
@public @reads()
expose function Result<string, HttpError> rate() {
  return Ok(http.get<string>(\"https://rates.example/inr\")?)
}",
            vec![],
        ),
        (
            SERVER,
            "\
@writes()
function Result<void, HttpError> ask() {
  http.post<void>(\"https://rates.example/ask\", body: \"inr\")?
  return Ok()
}",
            vec![],
        ),
    ]);
}
