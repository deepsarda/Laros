//! An attribute that stands in front of a declaration that isn't finished. What's missing is said once, by the parser,
//! and nothing says that the attribute goes on something else, or that it needs more.

use std::ops::Range;

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{S021, S065, S115};

use crate::{Expected, assert_errors, compare, error};

/// A half-typed declaration behind an attribute: the file, what stands above them, the attribute, and the declaration
/// with all that's behind it.
const HALF_TYPED: [(&str, &str, &str, &str); 27] = [
    ("lib/a.server.lr", "", "@public ", "expose function"),
    ("lib/a.server.lr", "", "@public ", "expose function string"),
    (
        "lib/a.server.lr",
        "@public ",
        "@deadline(5m) ",
        "expose function string a",
    ),
    (
        "lib/a.server.lr",
        "@public ",
        "@deadline(5m) ",
        "expose function string a(",
    ),
    (
        "lib/a.server.lr",
        "@public ",
        "@deadline(5m) ",
        "expose function string a() {",
    ),
    ("lib/a.server.lr", "", "@public\n", "exp"),
    ("lib/a.server.lr", "", "@trace ", "function"),
    ("lib/a.server.lr", "", "@maxAge(1d) ", "cookie"),
    ("lib/a.server.lr", "", "@maxAge(1d) ", "cookie string"),
    ("lib/a.server.lr", "", "@maxAge(1d) ", "session"),
    ("db/a.lr", "", "@reads()\n", "fun"),
    ("db/a.lr", "", "@reads()\n", "function"),
    ("db/a.lr", "", "@reads()\n", "function void"),
    ("db/a.lr", "tag A(", "@owner ", "string)\n"),
    ("lib/a.lr", "record A {\n  ", "@email ", "string\n}\n"),
    (
        "lib/a.lr",
        "record A {\n  ",
        "@length(min: 1) ",
        "List<string\n}\n",
    ),
    ("lib/a.lr", "union A = B(", "@email ", "string)\n"),
    ("lib/a.lr", "", "@email ", "newtype"),
    ("lib/a.lr", "", "@email ", "newtype A("),
    ("lib/a.lr", "", "@status(404) ", "record"),
    ("lib/a.lr", "", "@status(404) ", "record A {"),
    (
        "lib/a.lr",
        "record A { string b }\nimpl A {\n  ",
        "@validate ",
        "function\n}\n",
    ),
    ("lib/a.component.lr", "", "@shared ", "component"),
    ("lib/a.component.lr", "", "@shared ", "component A("),
    ("routes/page.lr", "", "@shared ", "page"),
    (
        "routes/page.lr",
        "page A() {\n  ",
        "@shared ",
        "number =\n  <p>a</p>\n}\n",
    ),
    (
        "app.config.lr",
        "config {\n  env {\n    ",
        "@masked ",
        "string\n  }\n}\n",
    ),
];

#[test]
fn a_half_typed_declaration_has_the_same_errors_with_and_without_its_attribute() {
    let mut wrong = Vec::new();
    for (path, before, attribute, behind) in HALF_TYPED {
        let with = format!("{before}{attribute}{behind}");
        let without = format!("{before}{behind}");
        let found = compare(&[(path, &with)], &[]).0;
        let mut expected = compare(&[(path, &without)], &[]).0;
        assert_ne!(expected, [], "{without} is half typed");
        for (_, at, _) in &mut expected {
            let Range { start, end } = at.take().expect("a place in the file");
            let moved = |at| {
                let is_behind = at >= u32::try_from(before.len()).expect("a short file");
                let length = u32::try_from(attribute.len()).expect("a short attribute");
                at + if is_behind { length } else { 0 }
            };
            *at = Some(moved(start)..moved(end));
        }
        if found != expected {
            wrong.push(format!("{with}\n  has {found:#?}\n  and not {expected:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// The text of the attribute at the mark has nothing behind it.
fn nothing_after(found: &str) -> Expected {
    error(S115 { found }).rewritten_to_do("")
}

fn missing(what: NoteId, sign: &str) -> Expected {
    error(S065::Value { sign, what })
}

fn never_closed() -> Expected {
    error(S021::Bracket {
        open: "(",
        close: ")",
    })
}

#[test]
fn an_attribute_with_nothing_behind_it_has_one_error() {
    for (path, file, expected) in [
        ("lib/a.server.lr", "«@public»\n", nothing_after("@public")),
        ("lib/a.server.lr", "«@public»", nothing_after("@public")),
        // It isn't in front of anything, so nobody can say that it needs a tag first.
        ("db/a.lr", "«@reads»", nothing_after("@reads")),
        (
            "lib/a.server.lr",
            "«@rateLimit(5 per 1m, by: Ip)»\n",
            nothing_after("@rateLimit(5 per 1m, by: Ip)"),
        ),
        (
            "lib/a.server.lr",
            "«@public expose»\n",
            nothing_after("@public expose"),
        ),
        (
            "lib/a.lr",
            "record A {\n  @email«»\n}\n",
            missing(NoteId::MissingType, "email"),
        ),
        (
            "lib/a.lr",
            "union A = B(@email«»)\n",
            missing(NoteId::MissingType, "email"),
        ),
        (
            "lib/a.lr",
            "union A = B | @status(404)«»\n",
            missing(NoteId::MissingCase, ")"),
        ),
        (
            "db/a.lr",
            "tag A(@owner«»)\n",
            missing(NoteId::MissingType, "owner"),
        ),
        (
            "routes/page.lr",
            "page A() {\n  @shared«»\n  <p>a</p>\n}\n",
            missing(NoteId::MissingType, "shared"),
        ),
        (
            "app.config.lr",
            "config {\n  env {\n    @masked«»\n  }\n}\n",
            missing(NoteId::MissingType, "masked"),
        ),
    ] {
        println!("{file}");
        assert_errors(&[(path, file)], &[expected]);
    }
}

#[test]
fn an_attribute_that_is_half_typed_itself_has_one_error() {
    for (file, expected) in [
        (
            "@«»\nexpose function void a() { }\n",
            missing(NoteId::MissingName, "@"),
        ),
        ("@rateLimit«(»\n", never_closed()),
        (
            "@public @rateLimit«(»5 per 1m, by: \nexpose function void a() { }\n",
            never_closed().inserting(")", " \nexpose"),
        ),
        (
            "@public @rateLimit(5 per 1m, by:«» )\nexpose function void a() { }\n",
            missing(NoteId::MissingValue, ":"),
        ),
    ] {
        println!("{file}");
        assert_errors(&[("lib/a.server.lr", file)], &[expected]);
    }
}
