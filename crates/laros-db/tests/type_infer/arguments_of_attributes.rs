//! The type of each argument of an attribute. Whether all of them are there is checked in `name_errors`.

use laros_diagnostics::messages::{T010, T014, T015, T040};

use crate::programs::{Says, number_for_duration};
use crate::rows_in_a_project::InProject;

/// An exposed function behind the row.
const EXPOSED: InProject<'static> = InProject {
    path: "lib/a.server.lr",
    item: "signIn",
    before: "record SignIn { string email; string password }\nrecord Viewer { string userId }\n@provides function Result<Viewer, Denial> viewer() { return Err(Unauthenticated) }",
    after: "expose function void signIn(SignIn input) requires Viewer { }",
    beside: &[],
    without_a_type: &[],
};

/// A database function behind the row, with tags to name.
const READ: InProject<'static> = InProject {
    path: "db/orders.lr",
    item: "count",
    before: "newtype OrderId(string)\ntag Teas\ntag Orders(OrderId id)",
    after: "function number count(OrderId id) { return 1 }",
    beside: &[],
    without_a_type: &[],
};

/// A field behind the row.
const FIELD: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "Tea",
    before: "record Tea {",
    after: "string name\n}",
    beside: &[],
    without_a_type: &[],
};

const UPLOAD: InProject<'static> = InProject {
    item: "Album",
    before: "record Album {",
    after: "Upload cover\n}",
    ..FIELD
};

const CASE: InProject<'static> = InProject {
    item: "SignUpError",
    before: "union SignUpError = Closed |",
    after: "EmailTaken",
    ..FIELD
};

const COOKIE: InProject<'static> = InProject {
    path: "lib/a.server.lr",
    item: "currency",
    before: "",
    after: "cookie string currency",
    ..FIELD
};

const PAGE: InProject<'static> = InProject {
    path: "routes/teas/[slug]/page.lr",
    item: "TeaPage",
    before: "import { teaPaths, names } from \"~/lib/teas.server\"",
    after: "page TeaPage(string slug) { <p>@{slug}</p> }",
    beside: &[(
        "lib/teas.server.lr",
        "export function List<Link> teaPaths() { return [Link(\"/teas/assam\")] }\nexport function List<string> names() { return [\"assam\"] }\n",
    )],
    without_a_type: &[],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    T010::Mismatch { found, expected }.into()
}

#[test]
fn a_check_of_a_field_takes_numbers_sizes_and_texts() {
    FIELD.assert_mistakes(vec![
        (
            "@length(min: «\"1\"»)",
            T010::TextForNumber {}.into(),
            "@length(min: 1)",
        ),
        (
            "@length(max: 100, message: «100»)",
            T010::NumberForText {}.into(),
            "@length(max: 100, message: \"At most 100.\")",
        ),
        (
            "@email(message: «true»)",
            mismatch("boolean", "string?"),
            "@email(message: \"Enter your work email.\")",
        ),
        (
            "@named(«1»)",
            T010::NumberForText {}.into(),
            "@named(\"1\")",
        ),
    ]);
    UPLOAD.assert_mistakes(vec![
        ("@maxSize(«4»)", mismatch("number", "Size"), "@maxSize(4MB)"),
        (
            "@accept(\"image/png\", «1»)",
            T010::NumberForText {}.into(),
            "@accept(\"image/png\", \"image/webp\")",
        ),
        // The types stand one by one, not in a list.
        (
            "@accept(«[\"image/png\", \"image/webp\"]»)",
            mismatch("List<string>", "string"),
            "@accept(\"image/png\", \"image/webp\")",
        ),
    ]);
    CASE.assert_mistakes(vec![
        (
            "@status(«\"404\"»)",
            T010::TextForNumber {}.into(),
            "@status(404)",
        ),
        (
            "@field(email, «1»)",
            T010::NumberForText {}.into(),
            "@field(email, \"It has an account.\")",
        ),
    ]);
}

#[test]
fn a_limit_takes_a_rate_a_duration_or_a_size() {
    EXPOSED.assert_mistakes(vec![
        (
            "@rateLimit(«5», by: Ip)",
            mismatch("number", "Rate"),
            "@rateLimit(5 per 1m, by: Ip)",
        ),
        (
            "@deadline(«5»)",
            number_for_duration("5").into(),
            "@deadline(5s)",
        ),
        (
            "@fresh(«10»)",
            number_for_duration("10").into(),
            "@fresh(10m)",
        ),
        (
            "@maxBody(«1m»)",
            mismatch("Duration", "Size"),
            "@maxBody(1MB)",
        ),
        (
            "@cors(allow: «\"https://a.example\"»)",
            mismatch("string", "List<string>"),
            "@cors(allow: [\"https://a.example\"])",
        ),
        (
            "@cors(allow: [\"https://a.example\"], headers: [«1»])",
            T010::NumberForText {}.into(),
            "@cors(allow: [\"https://a.example\"], headers: [\"x-api-key\"])",
        ),
    ]);
    COOKIE.assert_mistakes(vec![
        (
            "@maxAge(«30»)",
            number_for_duration("30").into(),
            "@maxAge(30d)",
        ),
        (
            "@maxAge(30d, renew: «true»)",
            mismatch("boolean", "Duration?"),
            "@maxAge(30d, renew: 1d)",
        ),
    ]);
}

/// "`Ip`, `Global`, a provided type the function requires, or a lambda over its input" (API reference → 5.3).
#[test]
fn a_rate_limit_counts_by_a_key_a_type_or_a_function_of_the_input() {
    for by in [
        "Ip",
        "Global",
        "Viewer",
        "(SignIn i) => i.email.toLowerCase()",
    ] {
        EXPOSED.assert_types(&[(&format!("@rateLimit(5 per 1m, by: {by})"), &[])]);
    }
    EXPOSED.assert_mistakes(vec![
        (
            "@rateLimit(5 per 1m, by: (SignIn i) => «i.emial»)",
            T014::Near {
                ty: "SignIn",
                name: "emial",
                near: "email",
            }
            .into(),
            "@rateLimit(5 per 1m, by: (SignIn i) => i.email)",
        ),
        (
            "@rateLimit(5 per 1m, by: «5»)",
            mismatch("number", "RateKey"),
            "@rateLimit(5 per 1m, by: Global)",
        ),
    ]);
}

#[test]
fn a_tag_takes_its_own_parameters() {
    READ.assert_mistakes(vec![
        (
            "@reads(Orders(id: «\"o1\"»))",
            mismatch("string", "OrderId"),
            "@reads(Orders(id: id))",
        ),
        (
            "@writes(Teas, Orders(«order»: id))",
            T015::UnknownArgName {
                callee: "Orders",
                name: "order",
                left: "`id`",
            }
            .into(),
            "@writes(Teas, Orders(id: id))",
        ),
        (
            "@reads(«\"orders\"»)",
            mismatch("string", "Tag"),
            "@reads(Orders)",
        ),
    ]);
}

/// "Which field of the record it returns is the person" (API reference → 6.1 The session).
#[test]
fn the_provider_of_the_visitor_names_a_field_of_what_it_returns() {
    let provider = InProject {
        path: "lib/a.server.lr",
        item: "viewer",
        before: "newtype UserId(string)\nrecord Visit { UserId userId }\n@maxAge(30d) session Visit\nrecord Viewer { UserId userId; string name }",
        after: "function Viewer? viewer(Visit data) { return Viewer { userId: data.userId, name: \"Mira\" } }",
        ..FIELD
    };
    // The field's type in place of its name.
    provider.assert_mended(vec![(
        "@identity(user: «UserId»)",
        T015::NearField {
            record: "Viewer",
            field: "UserId",
            near: "userId",
        }
        .into(),
        "@identity(user: userId)",
    )]);
    provider.assert_mistakes(vec![(
        "@identity(user: «account»)",
        T015::UnknownField {
            record: "Viewer",
            field: "account",
            fields: "`userId` and `name`",
        }
        .into(),
        "@identity(user: userId)",
    )]);
}

/// "It takes a call of a function that returns `List<Link>`" (API reference → 13.3).
#[test]
fn the_pages_to_build_ahead_are_a_list_of_links() {
    PAGE.assert_mistakes(vec![
        (
            "@shared(paths: «names()»)",
            mismatch("List<string>", "List<Link>?"),
            "@shared(paths: teaPaths())",
        ),
        (
            "@shared(paths: «\"/teas/assam\"»)",
            mismatch("string", "List<Link>?"),
            "@shared(paths: teaPaths())",
        ),
    ]);
}

/// `@schedule(string cron, zone: TimeZone = "UTC")`, where `zone:` takes "an IANA zone literal" (API reference → 5.5
/// Scheduled work).
#[test]
fn a_schedule_takes_its_times_and_then_a_zone_that_there_is() {
    let nightly = InProject {
        item: "remind",
        before: "",
        after: "@writes()\nfunction void remind() { log.info(\"sent\") }\n",
        ..EXPOSED
    };
    let right = "@schedule(\"0 9 * * *\", zone: \"Asia/Kolkata\")";
    nightly.assert_mistakes(vec![
        (
            "@schedule(\"0 9 * * *\", zone: «\"Asia/Kolkatta\"»)",
            T040::NearZone {
                name: "Asia/Kolkatta",
                near: "Asia/Kolkata",
            }
            .into(),
            right,
        ),
        // The times aren't read as a zone.
        (
            "@schedule(zone: \"Asia/Kolkata\", «\"0 9 * * *\"»)",
            T015::PositionalBehindNamed {}.into(),
            right,
        ),
    ]);
}

/// A nested function and a value in a body have their attributes checked with the body's own code.
#[test]
fn an_attribute_inside_of_a_body_is_checked_too() {
    let inside = InProject {
        path: "lib/a.lr",
        item: "two",
        before: "function number two() {",
        after: "  return one() + more\n}",
        ..FIELD
    };
    inside.assert_mistakes(vec![
        (
            "  @allow(missingOwner, «1») function number one() { return 1 }\n  number more = 1",
            T010::NumberForText {}.into(),
            "  @allow(missingOwner, \"One.\") function number one() { return 1 }\n  number more = 1",
        ),
        (
            "  function number one() { return 1 }\n  @allow(missingOwner, «1») number more = 1",
            T010::NumberForText {}.into(),
            "  function number one() { return 1 }\n  @allow(missingOwner, \"One.\") number more = 1",
        ),
    ]);
}
