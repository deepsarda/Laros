//! "Each attribute says what it goes on, in its entry. An attribute anywhere else … is a compile error" (Syntax,
//! rule 3).

use std::collections::BTreeSet;

use laros_diagnostics::messages::S206;

use super::each_attribute::{ALL, Each, PLACES, Place};
use crate::{assert_no_errors, compare, error};

/// The places of `attribute`, one by one.
fn places_of(attribute: Each) -> Vec<&'static str> {
    let places = attribute.places.split(" or ");
    places.flat_map(|it| it.split(", ")).collect()
}

fn goes_on(attribute: Each, place: Place) -> bool {
    let places = places_of(attribute);
    places.contains(&place.words) || place.also.iter().any(|it| places.contains(it))
}

#[test]
fn a_declaration_without_an_attribute_has_no_error_in_any_place() {
    for place in PLACES {
        println!("{}", place.words);
        assert_no_errors(&[(place.path, &place.text.replace("§ ", ""))]);
    }
}

#[test]
fn an_attribute_in_front_of_something_else_is_one_error_that_names_its_places() {
    let (mut pairs, mut wrong) = (0, Vec::new());
    for place in PLACES {
        for attribute in ALL.into_iter().filter(|it| !goes_on(*it, place)) {
            let Each { name, args, places } = attribute;
            let file = place.text.replace('§', &format!("@«{name}»{args}"));
            let here = place.words;
            let misplaced = error(S206::Misplaced { name, places, here });
            let (found, expected) = compare(&[(place.path, &file)], &[misplaced]);
            if found != expected {
                wrong.push(format!("{file}  has {found:#?}\n  and not {expected:#?}\n"));
            }
            pairs += 1;
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {pairs}:\n\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(pairs > 900, "only {pairs} pairs");
}

/// Correct Laros for each attribute in each of its places, with the words for the place.
const RIGHT: &[(&str, &str, &str, &str)] = &[
    (
        "email",
        "a field",
        "lib/a.lr",
        "record SignUp {\n  @email string email\n}\n",
    ),
    (
        "email",
        "a case's field",
        "lib/a.lr",
        "union Contact = Mail(@email string address) | Nobody\n",
    ),
    (
        "email",
        "a newtype",
        "lib/a.lr",
        "@email newtype Email(string)\n",
    ),
    (
        "uuid",
        "a field",
        "lib/a.lr",
        "record Tea {\n  @uuid string id\n}\n",
    ),
    (
        "uuid",
        "a case's field",
        "lib/a.lr",
        "union Order = Sent(@uuid string id) | Open\n",
    ),
    (
        "uuid",
        "a newtype",
        "lib/a.lr",
        "@uuid newtype TeaId(string)\n",
    ),
    (
        "length",
        "a field",
        "lib/a.lr",
        "record Tea {\n  @length(min: 1, max: 100) string name\n}\n",
    ),
    (
        "length",
        "a case's field",
        "lib/a.lr",
        "union Order = Refused(@length(max: 200) string why) | Open\n",
    ),
    (
        "length",
        "a newtype",
        "lib/a.lr",
        "@length(min: 1) newtype Name(string)\n",
    ),
    (
        "validate",
        "a method",
        "lib/a.lr",
        "record Trip { PlainDate from; PlainDate to }\nimpl Trip {\n  @validate function List<FieldError> inOrder() { return [] }\n}\n",
    ),
    (
        "field",
        "a case of a union",
        "lib/a.lr",
        "union SignUpError = @field(email, \"That email already has an account.\") EmailTaken | Closed\n",
    ),
    (
        "maxSize",
        "a field",
        "lib/a.lr",
        "record Album {\n  @maxSize(4MB) Upload cover\n}\n",
    ),
    (
        "maxSize",
        "a case's field",
        "lib/a.lr",
        "union Cover = Photo(@maxSize(4MB) Upload file) | Plain\n",
    ),
    (
        "accept",
        "a field",
        "lib/a.lr",
        "record Album {\n  @maxSize(4MB) @accept(\"image/png\", \"image/webp\") Upload cover\n}\n",
    ),
    (
        "accept",
        "a case's field",
        "lib/a.lr",
        "union Cover = Photo(@maxSize(4MB) @accept(\"image/*\") Upload file) | Plain\n",
    ),
    (
        "named",
        "a field",
        "lib/a.lr",
        "record Person {\n  @named(\"first-name\") string firstName\n}\n",
    ),
    (
        "named",
        "a case's field",
        "lib/a.lr",
        "union Contact = Mail(@named(\"mail-address\") string address) | Nobody\n",
    ),
    (
        "named",
        "a case of a union",
        "lib/a.lr",
        "union Size = @named(\"S\") Small | @named(\"L\") Large\n",
    ),
    (
        "status",
        "a record",
        "lib/a.lr",
        "@status(404) record NoTea { string name }\n",
    ),
    (
        "status",
        "a newtype",
        "lib/a.lr",
        "@status(409) newtype Taken(string)\n",
    ),
    (
        "status",
        "a case of a union",
        "lib/a.lr",
        "union OrderError = SoldOut | @status(402) OverQuota\n",
    ),
    (
        "keepAtSignOut",
        "a `local`",
        "lib/theme.component.lr",
        "component Theme() {\n  @keepAtSignOut local mut string? theme = null\n  <p>@{theme ?? \"none\"}</p>\n}\n",
    ),
    (
        "keepAtSignOut",
        "a cookie",
        "lib/a.server.lr",
        "@keepAtSignOut @maxAge(365d)\ncookie string currency\n",
    ),
    (
        "public",
        "an `expose function`",
        "lib/a.server.lr",
        "@public expose function number one() { return 1 }\n",
    ),
    (
        "public",
        "a raw route",
        "routes/a/route.server.lr",
        "@get @public\nfunction Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    // One that isn't exposed is a raw route by this attribute, and an exposed one gets a public URL.
    (
        "get",
        "a function",
        "routes/a/route.server.lr",
        "@get @public expose function number one() { return 1 }\n",
    ),
    (
        "post",
        "a function",
        "routes/a/route.server.lr",
        "@post @public function Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "put",
        "a function",
        "routes/a/route.server.lr",
        "@put @public function Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "patch",
        "a function",
        "routes/a/route.server.lr",
        "@patch @public function Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "delete",
        "a function",
        "routes/a/route.server.lr",
        "@delete @public function Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "rateLimit",
        "an `expose function`",
        "lib/a.server.lr",
        "@public\n@rateLimit(5 per 1m, by: Ip)\n@rateLimit(600 per 1m, by: Global)\nexpose function number one() { return 1 }\n",
    ),
    (
        "rateLimit",
        "a raw route",
        "routes/a/route.server.lr",
        "@public @rateLimit(5 per 1m, by: Ip) @post\nfunction Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "cors",
        "an `expose function`",
        "routes/a/route.server.lr",
        "@get @public @cors(allow: [\"https://a.example\"], headers: [\"x-api-key\"])\nexpose function number one() { return 1 }\n",
    ),
    (
        "cors",
        "a raw route",
        "routes/a/route.server.lr",
        "@post @public @cors(allow: [\"https://a.example\"])\nfunction Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "maxBody",
        "an `expose function`",
        "lib/a.server.lr",
        "@public @maxBody(4MB)\nexpose function string same(string text) { return text }\n",
    ),
    (
        "maxBody",
        "a raw route",
        "routes/a/route.server.lr",
        "@post @public @maxBody(4MB)\nfunction Response one(Request req) { return Response.text(\"1\") }\n",
    ),
    (
        "actsFor",
        "an `expose function`",
        "lib/a.server.lr",
        "newtype UserId(string)\nrecord Admin { UserId userId }\n@provides function Result<Admin, Denial> admin() { return Err(Forbidden) }\n@actsFor(UserId)\nexpose function string nameOf(UserId user) requires Admin { return \"Mira\" }\n",
    ),
    (
        "actsFor",
        "a raw route",
        "routes/a/route.server.lr",
        "newtype UserId(string)\nrecord Admin { UserId userId }\n@provides function Result<Admin, Denial> admin() { return Err(Forbidden) }\n@get @actsFor(UserId)\nfunction Response one(Request req, UserId user) requires Admin { return Response.text(\"1\") }\n",
    ),
    (
        "deadline",
        "an `expose function`",
        "lib/a.server.lr",
        "@public @deadline(5m) expose function number one() { return 1 }\n",
    ),
    (
        "schedule",
        "a function",
        "jobs/a.server.lr",
        "@schedule(\"0 3 * * *\", zone: \"Asia/Kolkata\")\nfunction void tidy() { }\n",
    ),
    (
        "pushDevice",
        "an `expose function`",
        "lib/a.server.lr",
        "record Viewer { string userId }\n@provides function Result<Viewer, Denial> viewer() { return Err(Unauthenticated) }\n@pushDevice\nexpose function void saveDevice(PushSubscription device) requires Viewer { }\n",
    ),
    (
        "provides",
        "a function",
        "lib/a.server.lr",
        "record Plan { string name }\n@provides function Plan plan() { return Plan { name: \"free\" } }\n",
    ),
    (
        "identity",
        "a function",
        "lib/a.server.lr",
        "record Visit { string userId }\n@maxAge(30d) session Visit\nrecord Viewer { string userId }\n@identity(user: userId) @fresh(5m)\nfunction Viewer? viewer(Visit data) { return Viewer { userId: data.userId } }\n",
    ),
    (
        "maxAge",
        "a session",
        "lib/a.server.lr",
        "record Visit { string userId }\n@maxAge(30d, renew: 1d, total: 90d) session Visit\n",
    ),
    (
        "maxAge",
        "a cookie",
        "lib/a.server.lr",
        "@maxAge(365d) cookie string currency\n",
    ),
    (
        "sameSite",
        "a cookie",
        "lib/a.server.lr",
        "@sameSite(None) cookie string currency\n",
    ),
    (
        "eventId",
        "a field",
        "lib/a.server.lr",
        "record Hook {\n  @eventId string id\n  string kind\n}\n",
    ),
    (
        "reads",
        "a function",
        "db/teas.lr",
        "tag Teas\n@reads(Teas) function List<string> all() { return [\"Assam\"] }\n",
    ),
    (
        "writes",
        "a function",
        "db/teas.lr",
        "tag Teas\n@writes(Teas) function void clear() { }\n",
    ),
    (
        "owner",
        "a tag's parameter",
        "db/teas.lr",
        "newtype UserId(string)\ntag Teas(@owner UserId owner)\n",
    ),
    (
        "fresh",
        "a function",
        "lib/a.server.lr",
        "@public @fresh(10m) expose function number one() { return 1 }\n",
    ),
    (
        "device",
        "an `expose function`",
        "lib/a.server.lr",
        "record Viewer { string userId }\n@provides function Result<Viewer, Denial> viewer() { return Err(Unauthenticated) }\n@device @fresh(1h)\nexpose function List<string> mine() requires Viewer { return [] }\n",
    ),
    (
        "clock",
        "a function",
        "db/teas.lr",
        "@reads() @clock function number one() { return 1 }\n",
    ),
    (
        "masked",
        "an environment variable",
        "app.config.lr",
        "config {\n  env { @masked string teaKey }\n}\n",
    ),
    (
        "shared",
        "a page",
        "routes/page.lr",
        "@shared page Home() { <p>Tea</p> }\n",
    ),
    (
        "shared",
        "a component",
        "lib/tea.component.lr",
        "@shared component Tea() { <p>Tea</p> }\n",
    ),
    (
        "shared",
        "a value",
        "routes/page.lr",
        "page Home() {\n  @shared number cups = 1 + 1\n  <p>@{cups}</p>\n}\n",
    ),
    (
        "client",
        "a page",
        "routes/page.lr",
        "@client page Home() { <p>Tea</p> }\n",
    ),
    (
        "client",
        "a component",
        "lib/clock.component.lr",
        "@client component Clock() { <p>Tea</p> }\n",
    ),
    (
        "client",
        "a value",
        "routes/page.lr",
        "page Home() {\n  @client number cups = 1 + 1\n  <p>@{cups}</p>\n}\n",
    ),
    (
        "trace",
        "a function",
        "lib/a.lr",
        "@trace function number one() { return 1 }\n",
    ),
    (
        "allow",
        "a declaration",
        "lib/tea.component.lr",
        "@allow(unusedSelector, \"A script adds the class.\")\ncomponent Tea() { <p>Tea</p> }\n",
    ),
    (
        "allow",
        "a field",
        "lib/a.lr",
        "record Price {\n  @allow(suspiciousInputField, \"The seller sets the price.\") number price\n}\n",
    ),
    (
        "allow",
        "a tag's parameter",
        "db/orders.lr",
        "newtype UserId(string)\ntag Orders(@allow(missingOwner, \"The shop sees all of them.\") UserId customer)\n",
    ),
];

#[test]
fn each_attribute_is_right_in_each_of_its_places() {
    let mut shown = BTreeSet::new();
    for &(name, place, path, file) in RIGHT {
        println!("{file}");
        assert!(file.contains(&format!("@{name}")), "`@{name}` is in it");
        assert_no_errors(&[(path, file)]);
        shown.insert((name, place));
    }
    let every_place = |it: Each| {
        let places = places_of(it).into_iter();
        places.map(move |place| (it.name, place))
    };
    let all: BTreeSet<_> = ALL.into_iter().flat_map(every_place).collect();
    assert_eq!(shown, all, "a row for each place");
}

/// "Any declaration": also those in a body, in a store and in an `impl`.
#[test]
fn a_lint_is_silenced_on_every_declaration() {
    let is_a_declaration = |it: &Place| it.also.contains(&"a declaration");
    let allow = "@allow(missingOwner, \"It's public.\")";
    let mut declarations = 0;
    for place in PLACES.into_iter().filter(is_a_declaration) {
        println!("{}", place.words);
        assert_no_errors(&[(place.path, &place.text.replace('§', allow))]);
        declarations += 1;
    }
    assert_eq!(declarations, 25);
    for (path, file) in [
        (
            "lib/a.lr",
            "function number two() {\n  § function number one() { return 1 }\n  § number more = 1\n  return one() + more\n}\n",
        ),
        (
            "lib/teas.store.lr",
            "store Teas {\n  § mut number poured = 0\n  § function void pour() { poured += 1 }\n}\n",
        ),
    ] {
        assert_no_errors(&[(path, &file.replace('§', allow))]);
    }
}
