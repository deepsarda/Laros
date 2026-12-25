//! `\${name}` in an attribute's quotes, "which is the text `${name}` in JavaScript. It has no quick fix, since
//! `\@{name}` is a text here too" (Language specification → Markup → Attributes). And a value with a string's
//! sign between quotes of another kind, which are an error of their own.

use laros_diagnostics::Code;

use super::Sentence;
use crate::around::{assert_none, differs};
use crate::recovery::assert_the_first_is_shown;
use crate::{Entry, at, check, diag};

/// Quoted values with a `${` right behind a `\`, and the same with the braces as text.
const VALUES: [(&str, &str); 8] = [
    ("\"\\${x}\"", "\"$\\{x\\}\""),
    ("\"/blog/\\${x}\"", "\"/blog/$\\{x\\}\""),
    ("\"costs \\${x.y} now\"", "\"costs $\\{x.y\\} now\""),
    ("\"@{y}\\${x}\"", "\"@{y}$\\{x\\}\""),
    // Any number of them: a `$` is no sign that they could write.
    ("\"\\\\${x}\"", "\"\\\\$\\{x\\}\""),
    ("\"\\\\\\${x}\"", "\"\\\\\\$\\{x\\}\""),
    ("\"a\n  \\${x}\"", "\"a\n  $\\{x\\}\""),
    ("\"\\{\\${x}\\}\"", "\"\\{$\\{x\\}\\}\""),
];

const PLACES: [(Entry, &str); 4] = [
    (Entry::Content, "<p class=§>x</p>\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p class=§ id=\"c\" title=@{d}>x</p>\n<i>below</i>\n",
    ),
    (Entry::Body, "x = <Card a=§ />\ny = \"a\"\n"),
    (
        Entry::File,
        "page Home(string x) {\n  <a href=§>x</a>\n}\nstring s = \"a\"\n",
    ),
];

#[test]
fn a_dollar_sign_behind_a_backslash_is_one_error_with_no_quick_fix() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right) in VALUES {
            let sign = at(written, "${", 0).start;
            wrong.extend(differs(place, written, right, |start| {
                Sentence::DollarSignBehindABackslash.at(start + sign)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

/// The hole is read as code all the same, so what's in it is checked and highlighted.
#[test]
fn the_tree_of_a_value_behind_a_backslash() {
    let input = "<a href=\"/\\${user}\" title=\"@${b}\">\\@{c}\\\\@{d}</a>\n";
    assert_the_first_is_shown(
        "values_with_a_strings_sign_behind_a_backslash",
        Entry::Content,
        input,
        &[
            Sentence::DollarSignBehindABackslash.at(at(input, "${", 0).start),
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 1).start),
        ],
    );
}

/// The advice writes the value out as it goes in double quotes, where "`@@` is two signs" (Modes → Back to
/// code with @, rule 8). Behind a `\` nobody knows which of the two was meant, so it's left out.
#[test]
fn a_value_in_other_quotes_is_written_out_with_the_signs_in_front_of_it() {
    for (written, laros) in [
        ("`/@${x}`", "\"/@@{x}\""),
        ("{`/@${x}`}", "\"/@@{x}\""),
        ("'/@${x}'", "\"/@@{x}\""),
        ("“/@${x}”", "\"/@@{x}\""),
        ("`@${x}`", "\"@@{x}\""),
        ("`${x}@${y}`", "\"@{x}@@{y}\""),
        ("`a@@${x}`", "\"a@@@{x}\""),
        ("'a@@${x}'", "\"a@@@{x}\""),
        ("`a@b ${x}`", "\"a@b @{x}\""),
        ("`$${x}`", "\"$@{x}\""),
        // A name in braces beside it goes in as its value too.
        ("`${x} {y}`", "\"@{x} @{y}\""),
        ("`\\p{L} ${x}`", "\"\\p\\{L\\} @{x}\""),
        ("`a\\${x}`", "\"…\""),
        ("'a\\${x} b'", "\"…\""),
        ("`${x}\\${y}`", "\"…\""),
    ] {
        let input = format!("<a href={written}>b</a>\n");
        let expected = diag(
            Code::S120,
            at(&input, written, 0),
            written,
            "an attribute's value goes in double quotes, or in @{ } when it's code",
            &format!("Write `href={laros}`."),
        );
        assert_eq!(check(Entry::Content, &input).diags, [expected]);
        let fixed = input.replace(written, laros);
        assert_eq!(check(Entry::Content, &fixed).diags, [], "{fixed:?}");
    }
}
