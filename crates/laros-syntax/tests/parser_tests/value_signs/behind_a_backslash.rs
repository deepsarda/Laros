//! `\${name}` in an attribute's quotes, "which is the text `${name}` in JavaScript. It has no quick fix, since
//! `\@{name}` is a text here too" (Language specification → Markup → Attributes). And a value with
//! JavaScript's sign between quotes of another kind, which are an error of their own.

use laros_diagnostics::messages::S120;

use super::Sentence;
use crate::around::{assert_none, differs};
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, at, diag};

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
            Sentence::DollarSign.at(at(input, "${", 1).start),
        ],
    );
}

/// The quotes are the mistake, and the message shows how a value goes into a text between double ones. A quick
/// fix would have to say what each sign in front of the braces is: in `/@${x}` the `@` may be a sign of the
/// address, and in `\${x}` it may be the text `${x}`. So there's none.
#[test]
fn a_value_with_javascripts_sign_in_other_quotes_is_one_error_with_no_quick_fix() {
    let mut wrong = Vec::new();
    let values = [
        ("`/@${x}`", "\"/@@{x}\""),
        ("'/@${x}'", "\"/@@{x}\""),
        ("“/@${x}”", "\"/@@{x}\""),
        ("`@${x}`", "\"@@{x}\""),
        ("`${x}@${y}`", "\"@{x}@@{y}\""),
        ("'a@@${x}'", "\"a@@@{x}\""),
        ("`a@b ${x}`", "\"a@b @{x}\""),
        ("`$${x}`", "\"$@{x}\""),
        // A name in braces beside it.
        ("`${x} {y}`", "\"@{x} @{y}\""),
        ("'{y} ${x}'", "\"@{y} @{x}\""),
        ("`\\p{L} ${x}`", "\"\\p\\{L\\} @{x}\""),
        ("`a\\${x}`", "\"a$\\{x\\}\""),
        ("'a\\${x} b'", "\"a$\\{x\\} b\""),
        ("`${x}\\${y}`", "\"@{x}$\\{y\\}\""),
    ];
    for place in PLACES {
        for (written, laros) in values {
            wrong.extend(differs(place, written, laros, |start| -> Diag {
                let whole = start..start + written.len();
                diag(S120::ValueInAText {}, whole, written)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}
