//! What a request, an answer and a line of the log write as JSON, and what's read from it (Language specification →
//! Types → How a value is written as JSON; API reference → 5.4, 7.1 and 16.1). A file is sent as it is where it's the
//! whole body, and a log hides a `Password` and a `Pii`.

use laros_diagnostics::messages::{T010, T042};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::TYPES;

const IN_SHOW: InProject<'_> = InProject {
    path: "lib/show.server.lr",
    item: "show",
    before: "\
import { Attempt, Cart, Found, Kept, Line, Rule, Shape, Show, SignIn, Tree } from \"./types\"
record Clip { string name; Upload file }
record Contact { string name; Pii<string> email }
record Posted { string name; Show show; Set<string> tags; Upload photo; Upload? second; List<Upload> others }
record Offer { string name; Money<Inr> price }
record Sketch { string name; Shape shape }
@writes()
function void show(
  Request req, string text, Line line, Tree tree, SignIn signIn, Attempt attempt, Rule rule, Clip clip, Upload photo,
  Bytes seal, Contact contact, Regex pattern, () => void act, List<RegexMatch> matches,
) {
  http.post<void>(\"https://a.example\").orBug(\"It's up\")",
    after: "}\n",
    beside: &[("lib/types.lr", TYPES)],
    without_a_type: &[],
};

fn whole(what: &str, verb: &'static str) -> Says {
    T042::Json { what, verb }.into()
}

fn in_a_field(ty: &str, field: &str, inner: &str, verb: &'static str) -> Says {
    T042::JsonField {
        ty,
        verb,
        field,
        inner,
    }
    .into()
}

#[test]
fn a_body_is_a_file_or_what_has_a_json_form() {
    const VERB: &str = "sent as a body";
    IN_SHOW.assert_mistakes(vec![
        (
            "Result<void, HttpError> got = http.put<void>(\"https://a.example\", body: «[photo]»)",
            whole("`List<Upload>`", VERB),
            "Result<void, HttpError> got = http.put<void>(\"https://a.example\", body: photo)",
        ),
        (
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: «clip»)",
            in_a_field("Clip", "file", "`Upload`", VERB),
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: clip.file)",
        ),
        (
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: «signIn»)",
            T010::PasswordInside {
                ty: "SignIn",
                field: "password",
                password: "signIn.password",
            }
            .into(),
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: line)",
        ),
        (
            "Result<void, HttpError> got = http.patch<void>(\"https://a.example\", body: «signIn.password»)",
            T010::PasswordLeaves {}.into(),
            "Result<void, HttpError> got = http.patch<void>(\"https://a.example\", body: signIn.name)",
        ),
        (
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: «act»)",
            whole("A function", VERB),
            "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: seal)",
        ),
        // The answer of a raw route.
        (
            "Response got = Response(200, body: «rule»)",
            in_a_field("Rule", "pattern", "`Regex`", VERB),
            "Response got = Response(200, body: tree)",
        ),
        (
            "Response got = Response(200, body: «attempt»)",
            in_a_field("Attempt", "by.password", "`Password`", VERB),
            "Response got = Response(200, body: matches)",
        ),
    ]);
}

#[test]
fn a_type_that_is_read_from_json_has_a_json_form() {
    const VERB: &str = "read from JSON";
    IN_SHOW.assert_mistakes(vec![
        (
            "Result<SignIn, DecodeError> got = «json.parse<SignIn>(text)»",
            in_a_field("SignIn", "password", "`Password`", VERB),
            "Result<Cart, DecodeError> got = json.parse<Cart>(text)",
        ),
        (
            "Result<List<Regex>, DecodeError> got = «json.parse<List<Regex>>(text)»",
            whole("`List<Regex>`", VERB),
            "Result<List<RegexMatch>, DecodeError> got = json.parse<List<RegexMatch>>(text)",
        ),
        (
            "Result<Kept<Upload>, never> got = «req.json<Kept<Upload>>()»",
            in_a_field("Kept<Upload>", "value", "`Upload`", VERB),
            "Result<Kept<Bytes>, never> got = req.json<Kept<Bytes>>()",
        ),
        (
            "Result<Found, HttpError> got = «http.get<Found>(\"https://a.example\")»",
            in_a_field("SignIn", "password", "`Password`", VERB),
            "Result<Shape, HttpError> got = http.get<Shape>(\"https://a.example\")",
        ),
        // The whole answer isn't read from anything.
        (
            "Result<Regex, HttpError> got = «http.post<Regex>(\"https://a.example\", body: line)»",
            whole("`Regex`", VERB),
            "Result<HttpResponse, never> got = http.post<HttpResponse>(\"https://a.example\", body: line)",
        ),
        (
            "Result<Upload, HttpError> got = «http.get<Upload>(\"https://a.example\")»",
            whole("`Upload`", VERB),
            "Result<Bytes, HttpError> got = http.get<Bytes>(\"https://a.example\")",
        ),
    ]);
}

#[test]
fn a_form_that_a_raw_route_reads_has_fields_with_a_text_form_and_files() {
    let amount = T042::Amount {
        place: "the field `price` of a form",
    };
    let shape = T042::Text {
        what: "`Shape`",
        place: "the field `shape` of a form",
    };
    IN_SHOW.assert_mistakes(vec![
        (
            "Result<Offer, never> got = «req.form<Offer>()»",
            amount.into(),
            "Result<Posted, never> got = req.form<Posted>()",
        ),
        (
            "Result<Sketch, never> got = «req.form<Sketch>()»",
            shape.into(),
            "Result<Posted, never> got = req.form<Posted>()",
        ),
    ]);
}

/// "A `List` or `Set` of one (every value of that name)" (5.4 `req.form`). In a form of a page, only a `Set` is fine.
#[test]
fn a_form_that_a_raw_route_reads_may_have_a_list_of_what_has_a_text_form() {
    let show = InProject {
        before: "\
import { Shape } from \"./types\"
record Shapes { string name; List<Shape> shapes }
record Names { string name; List<string> tags; List<number> counts; List<PlainDate>? days }
function void show(Request req) {",
        ..IN_SHOW
    };
    let shapes = T042::Text {
        what: "`List<Shape>`",
        place: "the field `shapes` of a form",
    };
    show.assert_mistakes(vec![(
        "Result<Shapes, never> got = «req.form<Shapes>()»",
        shapes.into(),
        "Result<Names, never> got = req.form<Names>()",
    )]);
}

#[test]
fn a_log_line_has_only_values_with_a_json_form_and_what_is_hidden() {
    const VERB: &str = "written to the log";
    IN_SHOW.assert_mistakes(vec![
        (
            "log.info(\"seen\", pattern: «pattern»)",
            whole("`Regex`", VERB),
            "log.info(\"seen\", password: signIn.password)",
        ),
        (
            "log.warn(\"seen\", act: «act»)",
            whole("A function", VERB),
            "log.warn(\"seen\", email: contact.email)",
        ),
        (
            "log.error(\"seen\", clip: «clip»)",
            in_a_field("Clip", "file", "`Upload`", VERB),
            "log.error(\"seen\", signIn: signIn, contact: contact)",
        ),
        (
            "log.info(\"seen\", name: rule.name, rule: «rule»)",
            in_a_field("Rule", "pattern", "`Regex`", VERB),
            "log.info(\"seen\", name: rule.name, matches: matches)",
        ),
    ]);
}
