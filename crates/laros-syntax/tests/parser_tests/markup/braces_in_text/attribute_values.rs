//! "In a quoted attribute value braces and `\` are text, as in a value that holds JSON, but a value
//! that's nothing except a name in braces, like `value="{count}"`, is the same error" (Language
//! specification → Markup → Text, rule 1).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::value_signs::Sentence;
use crate::{Diag, Entry, check, diag};

/// Tags with `§` for the value of an attribute, its quotes included.
pub(super) const TAGS: [(Entry, &str); 8] = [
    (Entry::Content, "<input value=§ />\n<b>z</b>\n"),
    (Entry::Content, "<a class=\"a\" href=§>words</a>\n"),
    (Entry::Content, "<a href=§ class=\"a\">words</a>\n"),
    (
        Entry::Content,
        "<div>\n  <p\n    title=§\n  >\\{</p>\n</div>\n",
    ),
    (Entry::Content, "<Card title=§ />\n<b>z</b>\n"),
    (Entry::Content, "<div>@if (a) { <p title=§>b</p> }</div>\n"),
    (
        Entry::File,
        "component C() {\n  <img alt=§ src=\"a.png\" />\n}\nrecord Below { string s }\n",
    ),
    (Entry::Body, "Markup m = <p title=§>a</p>\nnumber n = 1\n"),
];

/// Each value, the braces in it that the error is about, and the value that's right instead.
pub(super) const VALUES: [(&str, &str, &str); 7] = [
    ("\"{count}\"", "{count}", "@{count}"),
    ("\"{x}\"", "{x}", "@{x}"),
    ("\"{user.name}\"", "{user.name}", "@{user.name}"),
    ("\"{ count }\"", "{ count }", "@{count}"),
    ("\"{ user.name }\"", "{ user.name }", "@{user.name}"),
    ("\"{{ count }}\"", "{{ count }}", "@{count}"),
    ("\"{{count}}\"", "{{count}}", "@{count}"),
];

/// The quick fix drops the quotes, since "an attribute value in quotes is text", and "a value without
/// quotes is code" (Guide → Attributes): so the attribute gets the value itself, a number too.
#[test]
fn a_value_that_is_only_a_name_in_braces_is_one_error_whose_quick_fix_drops_the_quotes() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for (value, braces, right) in VALUES {
            wrong.extend(differs(tag, value, right, |start| {
                bare_value(start, braces).not_safe_over(start..start + value.len(), right)
            }));
        }
    }
    assert_none(&wrong, TAGS.len() * VALUES.len());
}

/// `"${count}"` is a value with a string's sign (Markup → Attributes), so the error is the sign's, and its
/// quick fix keeps the quotes.
#[test]
fn a_dollar_sign_right_before_the_braces_of_such_a_value_is_the_one_error() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        wrong.extend(differs(tag, "\"${count}\"", "\"@{count}\"", |start| {
            Sentence::DollarSignInAnAttribute.at(start + 1)
        }));
    }
    assert_none(&wrong, TAGS.len());
}

/// The error of the value that's nothing but `braces`, and whose first quote is at byte `start`.
fn bare_value(start: usize, braces: &str) -> Diag {
    diag(
        Code::S191,
        start + 1..start + 1 + braces.len(),
        braces,
        "braces in page text show up on the page as written",
        "Write @{name} for a value, or @{\"{\"} for a real brace.",
    )
}

/// The way that the error gives to write a real brace.
#[test]
fn a_brace_in_an_insertion_makes_such_a_value_text() {
    assert_right(&[
        "\"@{\"{\"}count}\"",
        "\"{count@{\"}\"}\"",
        "\"@{\"{count}\"}\"",
        "@{\"{count}\"}",
    ]);
}

#[test]
fn a_quoted_value_with_anything_else_beside_its_braces_is_text() {
    assert_right(&[
        "\"{}\"",
        "\"{ }\"",
        "\"{\"",
        "\"}\"",
        "\"{ &quot;a&quot;: 1 }\"",
        "\"{ &quot;a&quot;: { &quot;b&quot;: [] } }\"",
        "\"[{}, {}]\"",
        "\"{ a: b }\"",
        "\"{a, b}\"",
        "\"{0}\"",
        "\"{a b}\"",
        "\"Use {name} here\"",
        "\"{first} {last}\"",
        "\"{first}{last}\"",
        "\"/users/{id}\"",
        "\"{id}/edit\"",
        "\"[0-9]{4}\"",
        "\"a{2,3}\"",
        "\"if (a) { b }\"",
        "\"if (a)\n{ b }\"",
        // The text `@{a}`: "in a quoted attribute value before a `{`" an `@` is written `@@` (Back to code
        // with @, rule 3).
        "\"@@{a}\"",
        "\"@@{\"",
        "\"{@@{a}}\"",
    ]);
}

#[test]
fn a_backslash_in_a_quoted_value_is_text() {
    assert_right(&[
        "\"\\{\"",
        "\"\\}\"",
        "\"\\{count\\}\"",
        "\"\\{count}\"",
        "\"\\d{3}\"",
        "\"C:\\dir\\file\"",
        "\"a \\\\ b\"",
        "\"\\n\"",
    ]);
}

#[test]
fn a_value_with_an_insertion_is_right() {
    assert_right(&[
        "\"@{count}\"",
        "\"@{user.name}\"",
        "\"{@{count}}\"",
        "\"$@{count}\"",
        "\"{a: @{b}}\"",
        "\"@{first} @{last}\"",
        "@{count}",
        "@{{ a: 1 }}",
    ]);
}

/// Asserts that no tag with one of `values` has an error.
#[track_caller]
fn assert_right(values: &[&str]) {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        for value in values {
            let input = tag.replace('§', value);
            let found = check(entry, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, TAGS.len() * values.len());
}
