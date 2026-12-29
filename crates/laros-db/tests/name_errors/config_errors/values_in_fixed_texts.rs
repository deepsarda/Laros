//! The values that a text of `runtimeText` and the `message:` of a check insert (API reference → 17.7 The runtime's
//! own text; 11.1 → What a built-in check says). Laros gives such a text its values, `min`, `max` or `size`, so
//! nothing else goes in its `@{ }`, and "a bare brace is an error, as in text" (Markup, rule 5).

use super::{assert_files, assert_files_at, errors_at};

/// Asserts the errors of files with a record, whose fields have the checks.
#[track_caller]
fn assert_checks(cases: &str) {
    assert_files_at("lib/a.lr", cases);
}

#[test]
fn each_text_inserts_the_values_it_has() {
    assert_files(
        r##"
== alone, twice and not at all
config {
  runtimeText {
    tooShort: "Use at least @{min} letters."
    tooFew: "Choose @{min} or more, and not fewer than @{min}."
    tooLong: "@{max} letters at most."
    tooMany: "Choose fewer."
    fileTooLarge: "This file is over @{size}."
    failed: "Something broke."
  }
}

== braces that are meant to be seen
config {
  runtimeText { failed: "Press \{ to go on."; tooShort: "\{min\} is @{min}." }
}

== a text that isn't one of these keeps its braces, as any string does
import appIcon from "./app-icon.png"
config {
  app { name: "Shop {new}", icon: appIcon }
}
"##,
    );
}

#[test]
fn the_four_texts_about_a_count_may_be_a_plural_of_it() {
    assert_files(
        r##"
== with the forms of most languages, with `other` alone, and with a form that leaves the count out
config {
  runtimeText {
    tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.")
    tooFew: plural(min, other: "Choose @{min} or more.")
    tooLong: plural(max, one: "Use one letter at most.", other: "Use at most @{max} letters.")
    tooMany: plural(max, zero: "a", one: "b", two: "c", few: "d", many: "e", other: "f")
  }
}
"##,
    );
}

#[test]
fn a_checks_message_inserts_the_values_that_the_check_is_given() {
    assert_checks(
        r##"
== the ones that are written, and none
record Signup {
  @length(min: 10, message: "At least @{min} characters.") string a
  @length(max: 80, message: "At most @{max} characters.") string b
  @length(min: 2, max: 5, message: "Choose @{min} to @{max}.") List<string> c
  @maxSize(5MB, message: "This is over @{size}.") Upload d
  @email(message: "Write an email address.") string e
  @uuid(message: "An id looks like \{…\}.") string f
}

== the message of an error of yours is a string like any other
record Signup { string email }
impl Signup {
  @validate
  function List<FieldError> check(number min) {
    return [FieldError { field: email, message: "At least @{min} of {these}." }]
  }
}
"##,
    );
}

#[test]
fn a_brace_without_its_at_sign_is_an_error_as_in_page_text() {
    assert_files(
        r##"
== a value's name, in a text and in the forms of a plural
config {
  runtimeText {
    tooShort: "At least «{min}»."
    tooLong: plural(max, one: "At most «{max}» letter.", other: "At most @{max} letters.")
    fileTooLarge: "Over «{size}»."
  }
}
! S191.name  name: min [writes @{min}] [changes what the code does]
! S191.name  name: max [writes @{max}] [changes what the code does]
! S191.name  name: size [writes @{size}] [changes what the code does]

== a brace alone
config {
  runtimeText {
    failed: "Oh «{» no"
    notFound: "Oh «}» no"
  }
}
! S191.one-brace
! S191.one-brace [writes ] [changes what the code does]
"##,
    );
    assert_checks(
        r##"
== in the message of a check
record Signup {
  @length(min: 10, message: "At least «{min}».") string a
  @email(message: "Oh «{» no") string b
}
! S191.name  name: min [writes @{min}] [changes what the code does]
! S191.one-brace
"##,
    );
}

#[test]
fn a_value_that_the_text_does_not_have_is_told_with_the_ones_it_has() {
    assert_files(
        r##"
== a text with one value
config {
  runtimeText {
    tooShort: "At least @{«max»}."
    tooFew: "At least @{«count»}."
    tooLong: "At most @{«max + 1»}."
    fileTooLarge: "Over @{«max»}."
  }
}
! F007.not-in-text  example: @{min}, has: `min`, name: max, text: tooShort [writes min]
! F007.not-in-text  example: @{min}, has: `min`, name: count, text: tooFew [writes min]
! F007.not-in-text  example: @{max}, has: `max`, name: max + 1, text: tooLong [writes max]
! F007.not-in-text  example: @{size}, has: `size`, name: max, text: fileTooLarge [writes size]

== a text with none
config {
  runtimeText { failed: "Oh no, @{«min»}."; required: "Fill in @{«name»}." }
}
! F007.text-has-none  text: failed
! F007.text-has-none  text: required

== the count of a plural, and what its forms insert
config {
  runtimeText {
    tooShort: plural(«max», one: "One letter.", other: "@{min} letters.")
    tooLong: plural(max, one: "One letter.", other: "@{«min»} letters.")
  }
}
! F007.not-in-text  example: min, has: `min`, name: max, text: tooShort [writes min]
! F007.not-in-text  example: @{max}, has: `max`, name: min, text: tooLong [writes max]
"##,
    );
    assert_checks(
        r##"
== what the check isn't given, also where a variable has that name
number max = 5
record Signup {
  @length(min: 10, message: "Up to @{«max»}.") string a
  @length(min: 2, max: 5, message: "Over @{«size»}.") string b
  @maxSize(5MB, message: "Over @{«max»}.") Upload c
  @email(message: "At least @{«min»}.") string d
}
! F007.not-in-text  example: @{min}, has: `min`, name: max, text: @length [writes min]
! F007.not-in-text  example: @{min}, has: `min` and `max`, name: size, text: @length
! F007.not-in-text  example: @{size}, has: `size`, name: max, text: @maxSize [writes size]
! F007.text-has-none  text: @email
"##,
    );
}

#[test]
fn a_plural_needs_its_form_for_every_other_number() {
    assert_files(
        r##"
== one form, none, and its name alone
config {
  runtimeText { tooShort: «plural»(min, one: "One letter."); tooLong: «plural»(max); tooFew: «plural» }
}
! G007  example: runtimeText { tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.") }, missing: `other`, name: plural
! G007  example: runtimeText { tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.") }, missing: `other`, name: plural
! G007  example: runtimeText { tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.") }, missing: `count` and `other`, name: plural
"##,
    );
}

#[test]
fn a_form_that_plural_does_not_have_is_told_with_the_nearest_or_all_six() {
    assert_files(
        r##"
== a slip, also in the one that it needs, and the word of another library
config {
  runtimeText {
    tooShort: plural(min, «ones»: "One letter.", other: "@{min} letters.")
    tooFew: plural(min, «othr»: "@{min} or more.")
    tooLong: plural(max, «singular»: "One letter.", other: "@{max} letters.")
  }
}
! G001.near  block: plural, name: ones, near: one [writes one]
! G001.near  block: plural, name: othr, near: other [writes other]
! G001.none-like-it-in-a-block  block: plural, name: singular, names: `zero`, `one`, `two`, `few`, `many` and `other`
"##,
    );
}

/// Only the four texts about a count can be a plural.
#[test]
fn another_text_as_a_plural_is_an_error() {
    assert_files(
        r##"
== of a size, and of nothing
config {
  runtimeText { failed: «plural(min, other: "Oh no.")»; fileTooLarge: «plural(size, other: "Too big.")» }
}
! G003.value  example: runtimeText { failed: "Something broke." }, name: failed, takes: text in quotes
! G003.value  example: runtimeText { fileTooLarge: "Choose a smaller file." }, name: fileTooLarge, takes: text in quotes
"##,
    );
}

/// What these are told is what other wrong code is told, and that they have an error is what counts.
#[test]
fn a_plural_that_lacks_a_part_or_stands_in_a_checks_message_has_an_error() {
    let config = |value| {
        let text = format!("config {{ runtimeText {{ tooShort: {value} }} }}\n");
        ("app.config.lr", text)
    };
    let check = |value| {
        let text = format!("record A {{ @length(min: 2, message: {value}) string a }}\n");
        ("lib/a.lr", text)
    };
    let texts = [
        config("plural()"),
        config("plural(other: \"a\")"),
        config("plural(\"min\", other: \"a\")"),
        config("plural(min, \"a\")"),
        // The count may be written with its name too.
        config("plural(count: max, other: \"a\")"),
        config("plural(min, other: 5)"),
        config("\"At least @{}.\""),
        // The form that ICU MessageFormat has.
        config("\"At least {min, plural, one {# letter} other {# letters}}.\""),
        check("plural(min, other: \"a\")"),
        check("\"At least @{}.\""),
        check("\"At least {min, plural, one {# letter} other {# letters}}.\""),
    ];
    let accepted: Vec<&String> = texts
        .iter()
        .filter(|(path, text)| errors_at(path, text).is_empty())
        .map(|(_, text)| text)
        .collect();
    assert!(accepted.is_empty(), "no error in {accepted:#?}");
}
