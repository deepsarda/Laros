//! What an attribute needs, and what it doesn't take. Each mistake stands beside the correct Laros that looks most
//! like it, in the same place of the same file.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;

use crate::{Expected, assert_errors, assert_no_errors, error};

/// A server file whose function has the attribute in the `§`.
const FUNCTION: (&str, &str) = (
    "lib/a.server.lr",
    "tag Teas\ntag Orders(string customer)\n§ function number one() { return 1 }\n",
);
const EXPOSED: (&str, &str) = (
    "lib/a.server.lr",
    "record SignIn { string email }\n@public § expose function string signIn(SignIn input) { return \"hi\" }\n",
);
const COOKIE: (&str, &str) = ("lib/a.server.lr", "§ cookie string currency\n");
const FIELD: (&str, &str) = ("lib/a.lr", "record Tea {\n  § string name\n}\n");
const UPLOAD: (&str, &str) = (
    "lib/a.lr",
    "record Album {\n  @maxSize(4MB) § Upload cover\n}\n",
);
const CASE: (&str, &str) = ("lib/a.lr", "union SignUpError = Closed | § EmailTaken\n");

/// Checks each row: `right` has no error in the place, and `wrong` the one that's behind it.
#[track_caller]
fn assert_rows(rows: &[((&str, &str), &str, &str, Expected)]) {
    for ((path, text), right, wrong, expected) in rows {
        println!("{wrong}");
        assert_no_errors(&[(path, &text.replace('§', right))]);
        let wrong = text.replace('§', wrong);
        assert_errors(&[(path, &wrong)], std::slice::from_ref(expected));
    }
}

fn missing(callee: &str, name: &str) -> Expected {
    error(T015::MissingArg { callee, name })
}

fn no_tags(callee: &str) -> Expected {
    error(T015::NoTags { callee })
}

fn by_position(callee: &str, name: &str) -> Expected {
    error(T015::OptionByPosition { name, callee })
}

fn several(callee: &str, names: &str) -> Expected {
    error(T015::SeveralOptions { callee, names })
}

fn unknown(callee: &str, name: &str, left: &str) -> Expected {
    error(T015::UnknownArgName { callee, name, left })
}

fn nothing_by_name(callee: &str, name: &str) -> Expected {
    error(T015::NothingByName { callee, name })
}

fn near(callee: &str, name: &str, near: &str) -> Expected {
    error(T015::NearArgName { callee, name, near })
}

fn count(callee: &str, expected: &str, found: u32) -> Expected {
    let found = Arg::Count(found);
    error(T015::WrongArgCount {
        callee,
        expected,
        found,
    })
}

/// "A bare `@reads` is a compile error, and `@reads()` means data with no tags" (Syntax, rule 5).
#[test]
fn reads_and_writes_without_parentheses_do_not_say_which_data() {
    assert_rows(&[
        (FUNCTION, "@reads()", "@«reads»", no_tags("@reads")),
        (FUNCTION, "@writes()", "@«writes»", no_tags("@writes")),
        (FUNCTION, "@reads(Teas)", "@«reads»", no_tags("@reads")),
        (
            FUNCTION,
            "@trace @writes()",
            "@trace @«writes»",
            no_tags("@writes"),
        ),
    ]);
}

#[test]
fn a_parameter_without_a_default_needs_its_argument() {
    assert_rows(&[
        (
            FIELD,
            "@named(\"tea-name\")",
            "@«named»",
            missing("@named", "name"),
        ),
        (
            FIELD,
            "@named(\"tea-name\")",
            "@«named»()",
            missing("@named", "name"),
        ),
        (
            UPLOAD,
            "@accept(\"image/png\")",
            "@«accept»",
            missing("@accept", "type"),
        ),
        (
            UPLOAD,
            "@accept(\"image/png\")",
            "@«accept»()",
            missing("@accept", "type"),
        ),
        (
            CASE,
            "@status(409)",
            "@«status»",
            missing("@status", "code"),
        ),
        // Without its text, nobody reads why the save failed.
        (
            CASE,
            "@field(email, \"It has an account.\")",
            "@«field»(email)",
            missing("@field", "message"),
        ),
        (
            EXPOSED,
            "@rateLimit(5 per 1m, by: Ip)",
            "@«rateLimit»(5 per 1m)",
            missing("@rateLimit", "by"),
        ),
        (
            EXPOSED,
            "@rateLimit(5 per 1m, by: Ip)",
            "@«rateLimit»(by: Ip)",
            missing("@rateLimit", "rate"),
        ),
        (
            EXPOSED,
            "@cors(allow: [\"https://a.example\"])",
            "@«cors»(headers: [\"x-api-key\"])",
            missing("@cors", "allow"),
        ),
        (
            COOKIE,
            "@maxAge(30d, renew: 1d)",
            "@«maxAge»(renew: 1d)",
            missing("@maxAge", "d"),
        ),
        (
            FUNCTION,
            "@allow(missingOwner, \"Only the webhook calls it.\")",
            "@«allow»(missingOwner)",
            missing("@allow", "reason"),
        ),
        (
            FUNCTION,
            "@schedule(\"0 3 * * *\", zone: \"Asia/Kolkata\")",
            "@«schedule»(zone: \"Asia/Kolkata\")",
            missing("@schedule", "cron"),
        ),
    ]);
}

/// "At least one of `min` and `max` is written; neither is a compile error" (API reference → 11.1 Forms).
#[test]
fn a_length_needs_a_bound() {
    let no_bound = || error(T015::NoLength {});
    assert_rows(&[
        (FIELD, "@length(min: 1)", "@«length»", no_bound()),
        (FIELD, "@length(max: 9)", "@«length»()", no_bound()),
        (
            FIELD,
            "@length(max: 9, message: \"At most 9.\")",
            "@«length»(message: \"At most 9.\")",
            no_bound(),
        ),
    ]);
}

#[test]
fn an_option_given_twice_is_an_error_at_the_second_one() {
    let twice = error(T015::GivenTwice {
        name: "min",
        callee: "@length",
    });
    assert_rows(&[(
        FIELD,
        "@length(min: 1, max: 2)",
        "@length(min: 1, «min»: 2)",
        twice,
    )]);
}

/// An attribute whose parameters all have a default "keeps its bare form" (Syntax, rule 5), and may have its
/// parentheses.
#[test]
fn an_attribute_that_needs_nothing_may_stand_without_its_parentheses() {
    for ((path, text), attribute) in [
        (FIELD, "@email"),
        (FIELD, "@email()"),
        (FIELD, "@email(message: \"Enter your work email.\")"),
        (FIELD, "@uuid"),
        (FUNCTION, "@trace"),
        (FUNCTION, "@trace()"),
        (
            ("routes/page.lr", "§ page Home() { <p>Tea</p> }\n"),
            "@shared",
        ),
        (
            ("routes/page.lr", "§ page Home() { <p>Tea</p> }\n"),
            "@shared()",
        ),
    ] {
        println!("{attribute}");
        assert_no_errors(&[(path, &text.replace('§', attribute))]);
    }
}

/// `@length(5)` doesn't say whether 5 is the least or the most, so the error lists each option it could be.
#[test]
fn an_option_is_written_with_its_name() {
    assert_rows(&[
        (
            FIELD,
            "@length(min: 5)",
            "@length(«5»)",
            several("@length", "`min:`, `max:` and `message:`"),
        ),
        (
            FIELD,
            "@length(min: 1, max: 100)",
            "@length(«1», 100)",
            several("@length", "`min:`, `max:` and `message:`"),
        ),
        (
            FIELD,
            "@email(message: \"Enter your work email.\")",
            "@email(«\"Enter your work email.\"»)",
            by_position("@email", "message"),
        ),
        (
            COOKIE,
            "@maxAge(30d, renew: 1d)",
            "@maxAge(30d, «1d»)",
            several("@maxAge", "`renew:` and `total:`"),
        ),
        (
            FUNCTION,
            "@schedule(\"0 3 * * *\", zone: \"Asia/Kolkata\")",
            "@schedule(\"0 3 * * *\", «\"Asia/Kolkata\"»)",
            by_position("@schedule", "zone"),
        ),
    ]);
}

#[test]
fn an_argument_by_a_name_that_no_parameter_has_is_an_error_at_the_name() {
    assert_rows(&[
        (
            FIELD,
            "@length(min: 5)",
            "@length(«minimum»: 5)",
            unknown("@length", "minimum", "`min:`, `max:` and `message:`"),
        ),
        (
            EXPOSED,
            "@rateLimit(5 per 1m, by: Ip)",
            "@rateLimit(5 per 1m, «per»: Ip)",
            unknown("@rateLimit", "per", "`by:`"),
        ),
        (
            UPLOAD,
            "@accept(\"image/png\", message: \"Choose a picture.\")",
            "@accept(\"image/png\", «text»: \"Choose a picture.\")",
            unknown("@accept", "text", "`message:`"),
        ),
        (
            FIELD,
            "@length(max: 5)",
            "@length(«mx»: 5)",
            near("@length", "mx", "max").rewritten_to_do("max"),
        ),
        // `max` is given already, so that's not what was meant.
        (
            FIELD,
            "@length(min: 5, max: 6)",
            "@length(«mx»: 5, max: 6)",
            unknown("@length", "mx", "`min:` and `message:`"),
        ),
        // It takes nothing at all.
        (
            FUNCTION,
            "@trace",
            "@trace(«name»: \"one\")",
            nothing_by_name("@trace", "name"),
        ),
    ]);
}

#[test]
fn an_argument_more_than_the_attribute_takes_is_an_error_at_that_argument() {
    assert_rows(&[
        (
            FUNCTION,
            "@trace",
            "@trace(«\"one\"»)",
            count("@trace", "no arguments", 1),
        ),
        (
            CASE,
            "@status(404)",
            "@status(404, «410»)",
            count("@status", "1 argument", 2),
        ),
        (
            CASE,
            "@field(email, \"It has an account.\")",
            "@field(email, \"It has an account.\", «\"Sign in.\"»)",
            count("@field", "2 arguments", 3),
        ),
    ]);
}

/// "Several" in the tables: `@reads(tags…)`, `@writes(tags…)` and `@accept(types…)`.
#[test]
fn several_tags_and_several_types_of_files_are_right() {
    for ((path, text), attribute) in [
        (FUNCTION, "@reads(Teas)"),
        (FUNCTION, "@reads(Teas, Orders(customer: \"Mira\"))"),
        (FUNCTION, "@writes(Orders, Teas)"),
        (UPLOAD, "@accept(\"image/png\")"),
        (
            UPLOAD,
            "@accept(\"image/png\", \"image/webp\", \"image/avif\")",
        ),
        (
            UPLOAD,
            "@accept(\"image/png\", \"image/webp\", message: \"Choose a picture.\")",
        ),
    ] {
        println!("{attribute}");
        assert_no_errors(&[(path, &text.replace('§', attribute))]);
    }
}

/// "An attribute that counts may be written more than once", each with an error of its own (Syntax, rule 7).
#[test]
fn each_attribute_of_a_declaration_has_its_own_error() {
    let (path, text) = EXPOSED;
    let right = "@rateLimit(5 per 1m, by: Ip) @rateLimit(20 per 1h, by: Global) @deadline(5s)";
    assert_no_errors(&[(path, &text.replace('§', right))]);
    let wrong = "@«rateLimit»(5 per 1m) @rateLimit(20 per 1h, «each»: Global) @«deadline»";
    assert_errors(
        &[(path, &text.replace('§', wrong))],
        &[
            missing("@rateLimit", "by"),
            unknown("@rateLimit", "each", "`by:`"),
            missing("@deadline", "d"),
        ],
    );
}
