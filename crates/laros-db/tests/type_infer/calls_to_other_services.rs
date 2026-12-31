//! `http` on a server and `http.browser` (API reference → 7.1 and 7.2): what a call gives, by the type in its `< >` and
//! by where it's waited for, and what each option takes.

use laros_diagnostics::messages::{T010, T015, T019, T040};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const VERBS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

const CONFIG: (&str, &str) = (
    "app.config.lr",
    "config {
  publicUrl: \"https://shop.example\"
  destinations { rates: Destination { url: \"https://rates.example\" } }
}
",
);

/// A function on a server, which waits for each call and hands its error on.
const ON_A_SERVER: InProject<'_> = InProject {
    path: "lib/rates.server.lr",
    item: "show",
    before: "\
record Rate { number value }
record Contact { string name; string company }
@writes()
function Result<void, HttpError> show(string city, Contact contact, Upload photo, Pii<string> email) {",
    after: "return Ok()\n}\n",
    beside: &[CONFIG],
    without_a_type: &["http"],
};

/// A function of the browser, which waits for each call too.
const IN_THE_BROWSER: InProject<'_> = InProject {
    path: "lib/rates.client.lr",
    before: "\
record Rate { number value }
record Contact { string name; string company }
function Result<void, HttpError> show(string city, Contact contact, Upload photo, Pii<string> email) {",
    without_a_type: &["http", "http.browser"],
    ..ON_A_SERVER
};

const IN_A_COMPONENT: InProject<'_> = InProject {
    path: "ui/rates.component.lr",
    item: "Rates",
    before: "\
record Rate { number value }
component Rates(string city) {",
    after: "<p>a</p>\n}\n",
    beside: &[CONFIG],
    without_a_type: &["http", "http.browser"],
};

/// Whole functions, called `show`.
const FUNCTIONS: InProject<'_> = InProject {
    before: "\
record Rate { number value }
record Issue { string title }
union RateError = type HttpError | NoRateToday
union OtherError = NotFound | NoRateToday
union IssueError = NoRepository | Hidden
@reads()",
    after: "",
    ..ON_A_SERVER
};

fn mismatch(expected: &str, found: &str) -> Says {
    does_not_fit(found, expected).into()
}

fn no_option(callee: &'static str, name: &'static str, left: &'static str) -> Says {
    T015::UnknownArgName { callee, name, left }.into()
}

/// The end of a function that hands an error on.
const END: &str = "Ok(): Result<void, HttpError>";

/// Checks that each call `on`, with each of these types in its `< >`, gives the type beside it, and that a `?` takes the
/// value out of a `Result`. The `url` is written in quotes, and its type stands behind it.
fn assert_answers(
    place: &InProject<'_>,
    (on, verbs): (&str, &[&str]),
    (url, address): (&str, &str),
    answers: &[(&str, &str)],
) {
    let mut rows = Vec::new();
    for verb in verbs {
        for (asked, given) in answers {
            let call = format!("{on}.{verb}<{asked}>({url})");
            let mut types = vec![format!("{url}: {address}"), format!("{call}: {given}")];
            let row = match *asked {
                _ if given.starts_with("Async") => format!("{given} got = {call}"),
                "void" => format!("{call}?"),
                _ => format!("{asked} got = {call}?"),
            };
            if row.ends_with('?') {
                types.extend([format!("{call}?: {asked}"), END.to_owned()]);
            }
            rows.push((row, types));
        }
    }
    let types: Vec<Vec<&str>> = rows
        .iter()
        .map(|(_, types)| types.iter().map(String::as_str).collect())
        .collect();
    let rows = rows.iter().zip(&types);
    let rows: Vec<(&str, &[&str])> = rows
        .map(|((row, _), types)| (row.as_str(), &types[..]))
        .collect();
    place.assert_types(&rows);
}

const SITE: &str = "\"https://rates.example/v1/latest\"";

/// "What the type argument gives": with `HttpResponse`, the call has no error of its own.
const WAITED_FOR: [(&str, &str); 6] = [
    ("Rate", "Result<Rate, HttpError>"),
    ("List<Rate>", "Result<List<Rate>, HttpError>"),
    ("string", "Result<string, HttpError>"),
    ("Bytes", "Result<Bytes, HttpError>"),
    ("void", "Result<void, HttpError>"),
    ("HttpResponse", "Result<HttpResponse, never>"),
];

#[test]
fn a_call_from_a_server_gives_the_type_in_its_angle_brackets_or_an_http_error() {
    assert_answers(&ON_A_SERVER, ("http", &VERBS), (SITE, "Url"), &WAITED_FOR);
}

#[test]
fn a_call_from_a_browser_function_gives_the_same() {
    let calls: (&str, &[&str]) = ("http.browser", &VERBS);
    assert_answers(&IN_THE_BROWSER, calls, (SITE, "Link"), &WAITED_FOR);
}

/// "`get` is a read the browser starts: in a body it gives an `Async<T, HttpError>`."
#[test]
fn a_read_in_a_component_is_an_async() {
    assert_answers(
        &IN_A_COMPONENT,
        ("http.browser", &["get"]),
        (SITE, "Link"),
        &[
            ("Rate", "Async<Rate, HttpError>"),
            ("void", "Async<void, HttpError>"),
            ("HttpResponse", "Async<HttpResponse>"),
        ],
    );
}

/// "A path of your own app is a `Link`, like that of a file from `static/`. An address written there in quotes is read
/// as a `Link`, which holds a path as well as another site's address. The server's `http` takes a `Url` only."
#[test]
fn the_browser_reads_a_file_of_the_app_by_its_path_and_a_server_does_not() {
    assert_answers(
        &IN_THE_BROWSER,
        ("http.browser", &VERBS),
        ("\"/search-index.bin\"", "Link"),
        &[("Bytes", "Result<Bytes, HttpError>")],
    );
    let api = "Url api = \"https://rates.example\"\n";
    IN_THE_BROWSER.assert_types(&[
        (
            &format!("{api}Bytes got = http.browser.get<Bytes>(api)?"),
            &[
                "\"https://rates.example\": Url",
                "api: Url",
                "http.browser.get<Bytes>(api): Result<Bytes, HttpError>",
                "http.browser.get<Bytes>(api)?: Bytes",
                END,
            ],
        ),
        (
            "Link file = \"/search-index.bin\"\nBytes got = http.browser.get<Bytes>(file)?",
            &[
                "\"/search-index.bin\": Link",
                "file: Link",
                "http.browser.get<Bytes>(file): Result<Bytes, HttpError>",
                "http.browser.get<Bytes>(file)?: Bytes",
                END,
            ],
        ),
    ]);
    ON_A_SERVER.assert_mistakes(vec![
        (
            "Bytes got = http.get<Bytes>(«\"/search-index.bin\"»)?",
            T040::PathForUrl {
                path: "/search-index.bin",
            }
            .into(),
            "Bytes got = http.get<Bytes>(\"https://rates.example/search-index.bin\")?",
        ),
        (
            "Link file = \"/search-index.bin\"\nBytes got = http.get<Bytes>(«file»)?",
            mismatch("Url", "Link"),
            "Url file = \"https://rates.example\"\nBytes got = http.get<Bytes>(file)?",
        ),
    ]);
}

#[test]
fn an_answer_is_not_what_it_holds() {
    let url = "\"https://rates.example/v1\"";
    ON_A_SERVER.assert_mistakes(vec![
        (
            &format!("Rate got = «http.get<Rate>({url})»"),
            T019::StillInResult { value: "Rate" }.into(),
            &format!("Rate got = http.get<Rate>({url}).orBug(\"it's always there\")?"),
        ),
        (
            &format!("Rate got = «http.get<string>({url})?»"),
            mismatch("Rate", "string"),
            &format!("string got = http.get<string>({url})?"),
        ),
    ]);
}

/// "It passes up through `?` where the function's error type is `HttpError`, or a union that has the type `HttpError` as
/// a member. A union that lists `NotFound` alone doesn't take an `HttpError`."
#[test]
fn a_question_mark_passes_its_error_on_where_the_function_can_give_an_http_error() {
    let call = "http.get<Rate>(\"https://rates.example/v1\")";
    let function = |error: &str, marked: &str| {
        format!("function Result<Rate, {error}> show() {{ return Ok({marked}) }}")
    };
    let in_order = [
        "\"https://rates.example/v1\": Url".to_owned(),
        format!("{call}: Result<Rate, HttpError>"),
        format!("{call}?: Rate"),
    ];
    for error in ["HttpError", "RateError"] {
        let mut types = in_order.to_vec();
        types.push(format!("Ok({call}?): Result<Rate, {error}>"));
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        FUNCTIONS.assert_types(&[(&function(error, &format!("{call}?")), &types)]);
    }
    let passes_on = |expected| -> Says {
        let found = "HttpError";
        T019::ErrMismatch { found, expected }.into()
    };
    FUNCTIONS.assert_mistakes(vec![
        (
            &function("OtherError", &format!("«{call}?»")),
            passes_on("OtherError"),
            &function(
                "OtherError",
                &format!("{call}.mapError((HttpError e) => NoRateToday)?"),
            ),
        ),
        (
            &function("NotFound", &format!("«{call}?»")),
            passes_on("NotFound"),
            &function("HttpError", &format!("{call}?")),
        ),
    ]);
}

/// Like the example of 7.1.
#[test]
fn a_whole_answer_has_its_status_its_headers_and_its_body() {
    FUNCTIONS.assert_types(&[(
        "function Result<List<Issue>, IssueError> show(string repo) {
  HttpResponse r = http.get<HttpResponse>(\"https://api.github.com/repos/@{repo}/issues\", query: { \"per_page\": \"100\" })?
  if (r.status == 404) { return Err(NoRepository) }
  string? next = r.header(\"link\")
  return Ok(r.json<List<Issue>>()?)
}",
        &[
            "repo: string",
            "\"https://api.github.com/repos/@{repo}/issues\": Url",
            "\"per_page\": string",
            "\"100\": string",
            "{ \"per_page\": \"100\" }: Map<string, string>",
            "http.get<HttpResponse>(\"https://api.github.com/repos/@{repo}/issues\", query: { \"per_page\": \"100\" }): Result<HttpResponse, never>",
            "http.get<HttpResponse>(\"https://api.github.com/repos/@{repo}/issues\", query: { \"per_page\": \"100\" })?: HttpResponse",
            "r: HttpResponse",
            "r.status: number",
            "404: number",
            "r.status == 404: boolean",
            "NoRepository: IssueError",
            "Err(NoRepository): Result<List<Issue>, IssueError>",
            "r: HttpResponse",
            "\"link\": string",
            "r.header(\"link\"): string?",
            "r: HttpResponse",
            "r.json<List<Issue>>(): Result<List<Issue>, never>",
            "r.json<List<Issue>>()?: List<Issue>",
            "Ok(r.json<List<Issue>>()?): Result<List<Issue>, IssueError>",
        ],
    )]);
}

#[test]
fn each_option_has_its_type_and_the_type_of_a_body_may_be_left_off() {
    ON_A_SERVER.assert_types(&[
        (
            "Rate got = http.get<Rate>(\"https://rates.example/@{city}\", query: { \"base\": city }, headers: { \"accept\": \"application/json\" }, maxSize: 50MB)?",
            &[
                "city: string",
                "\"https://rates.example/@{city}\": Url",
                "\"base\": string",
                "city: string",
                "{ \"base\": city }: Map<string, string>",
                "\"accept\": string",
                "\"application/json\": string",
                "{ \"accept\": \"application/json\" }: Map<string, string>",
                "50MB: Size",
                "http.get<Rate>(\"https://rates.example/@{city}\", query: { \"base\": city }, headers: { \"accept\": \"application/json\" }, maxSize: 50MB): Result<Rate, HttpError>",
                "http.get<Rate>(\"https://rates.example/@{city}\", query: { \"base\": city }, headers: { \"accept\": \"application/json\" }, maxSize: 50MB)?: Rate",
                END,
            ],
        ),
        (
            "http.post<void>(\"https://rates.example\", body: contact)?",
            &[
                "\"https://rates.example\": Url",
                "contact: Contact",
                "http.post<void>(\"https://rates.example\", body: contact): Result<void, HttpError>",
                "http.post<void>(\"https://rates.example\", body: contact)?: void",
                END,
            ],
        ),
        // Written out.
        (
            "http.put<void, Upload>(\"https://rates.example\", body: photo)?",
            &[
                "\"https://rates.example\": Url",
                "photo: Upload",
                "http.put<void, Upload>(\"https://rates.example\", body: photo): Result<void, HttpError>",
                "http.put<void, Upload>(\"https://rates.example\", body: photo)?: void",
                END,
            ],
        ),
        (
            "string got = http.post<string>(\"https://rates.example\", form: { \"code\": city })?",
            &[
                "\"https://rates.example\": Url",
                "\"code\": string",
                "city: string",
                "{ \"code\": city }: Map<string, string>",
                "http.post<string>(\"https://rates.example\", form: { \"code\": city }): Result<string, HttpError>",
                "http.post<string>(\"https://rates.example\", form: { \"code\": city })?: string",
                END,
            ],
        ),
    ]);
    IN_THE_BROWSER.assert_types(&[
        (
            "http.browser.put<void>(\"https://rates.example\", body: photo, timeout: 30m)?",
            &[
                "\"https://rates.example\": Link",
                "photo: Upload",
                "30m: Duration",
                "http.browser.put<void>(\"https://rates.example\", body: photo, timeout: 30m): Result<void, HttpError>",
                "http.browser.put<void>(\"https://rates.example\", body: photo, timeout: 30m)?: void",
                END,
            ],
        ),
        // In the browser, a `delete` may have a body.
        (
            "http.browser.delete<void>(\"https://rates.example\", body: contact)?",
            &[
                "\"https://rates.example\": Link",
                "contact: Contact",
                "http.browser.delete<void>(\"https://rates.example\", body: contact): Result<void, HttpError>",
                "http.browser.delete<void>(\"https://rates.example\", body: contact)?: void",
                END,
            ],
        ),
    ]);
}

#[test]
fn a_value_of_another_type_in_an_option_is_an_error() {
    let from_text = T010::StringForText {
        found: "string",
        expected: "Url",
    };
    ON_A_SERVER.assert_mistakes(vec![
        // An address that's only known later.
        (
            "Rate got = http.get<Rate>(«city»)?",
            from_text.into(),
            "Rate got = http.get<Rate>(Url.parse(city) ?? \"https://rates.example\")?",
        ),
        (
            "Rate got = http.get<Rate>(\"https://rates.example\", query: { \"page\": «2» })?",
            mismatch("string", "number"),
            "Rate got = http.get<Rate>(\"https://rates.example\", query: { \"page\": \"2\" })?",
        ),
        // JavaScript's object.
        (
            "Rate got = http.get<Rate>(\"https://rates.example\", headers: { «accept»: \"text/csv\" })?",
            T010::BareKey { name: "accept" }.into(),
            "Rate got = http.get<Rate>(\"https://rates.example\", headers: { \"accept\": \"text/csv\" })?",
        ),
        (
            "Rate got = http.get<Rate>(\"https://rates.example\", maxSize: «50»)?",
            mismatch("Size", "number"),
            "Rate got = http.get<Rate>(\"https://rates.example\", maxSize: 50MB)?",
        ),
        // Personal data in an address, until it's revealed.
        (
            "Rate got = http.get<Rate>(\"https://rates.example\", query: { \"of\": «email» })?",
            T010::LabelNeedsReveal { inner: "string" }.into(),
            "Rate got = http.get<Rate>(\"https://rates.example\", query: { \"of\": email.reveal(\"their own lookup\") })?",
        ),
        (
            "http.post<void, Rate>(\"https://rates.example\", body: «contact»)?",
            mismatch("Rate?", "Contact"),
            "http.post<void, Contact>(\"https://rates.example\", body: contact)?",
        ),
    ]);
}

#[test]
fn an_option_that_the_call_does_not_have_is_an_error() {
    ON_A_SERVER.assert_mistakes(vec![
        // "Not on `get` or `delete`."
        (
            "http.get<void>(\"https://rates.example\", «body»: contact)?",
            no_option("get", "body", "`query:`, `headers:` and `maxSize:`"),
            "http.post<void>(\"https://rates.example\", body: contact)?",
        ),
        (
            "http.delete<void>(\"https://rates.example\", «body»: contact)?",
            no_option("delete", "body", "`query:`, `headers:` and `maxSize:`"),
            "http.patch<void>(\"https://rates.example\", body: contact)?",
        ),
        (
            "http.post<void>(\"https://rates.example\", «json»: contact)?",
            no_option("post", "json", "`body:`, `form:`, `query:`, `headers:` and `maxSize:`"),
            "http.post<void>(\"https://rates.example\", body: contact)?",
        ),
        // The browser's own.
        (
            "Rate got = http.get<Rate>(\"https://rates.example\", «timeout»: 5s)?",
            no_option("get", "timeout", "`query:`, `headers:` and `maxSize:`"),
            "Rate got = http.get<Rate>(\"https://rates.example\", maxSize: 1MB)?",
        ),
        // With `HttpResponse`, too.
        (
            "HttpResponse got = http.get<HttpResponse>(\"https://rates.example\", «params»: { \"page\": \"2\" })?",
            no_option("get", "params", "`query:`, `headers:` and `maxSize:`"),
            "HttpResponse got = http.get<HttpResponse>(\"https://rates.example\", query: { \"page\": \"2\" })?",
        ),
    ]);
    IN_THE_BROWSER.assert_mistakes(vec![
        // The server's own.
        (
            "Rate got = http.browser.get<Rate>(\"https://rates.example\", «maxSize»: 1MB)?",
            no_option("get", "maxSize", "`query:`, `headers:` and `timeout:`"),
            "Rate got = http.browser.get<Rate>(\"https://rates.example\", timeout: 5s)?",
        ),
        (
            "Rate got = http.browser.post<Rate>(\"https://rates.example\", «form»: { \"code\": city })?",
            no_option("post", "form", "`body:`, `query:`, `headers:` and `timeout:`"),
            "Rate got = http.browser.post<Rate>(\"https://rates.example\", body: contact)?",
        ),
    ]);
}
