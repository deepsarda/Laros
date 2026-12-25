//! In an attribute's quotes "`@@` writes one `@`", so a value right behind an `@` is written `@@@{x}`: the
//! advice and the edit say so wherever the text has an `@` of its own in front of the value (Language
//! specification → Markup → Attributes, and Back to code with @, rule 3).

use laros_diagnostics::Code;

use super::Sentence;
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, check, diag};

/// Quoted values with a `${` behind a lone `@`, and what `laros fix` makes of each.
const VALUES: [(&str, &str); 9] = [
    ("\"/@${x}\"", "\"/@@@{x}\""),
    ("\"@${x}\"", "\"@@@{x}\""),
    ("\"mailto:a@${x}\"", "\"mailto:a@@@{x}\""),
    ("\"a@@@${x}\"", "\"a@@@@@{x}\""),
    ("\"@{y}@${x}\"", "\"@{y}@@@{x}\""),
    ("\"@${f(\"x\")} b\"", "\"@@@{f(\"x\")} b\""),
    ("\"$@${x}\"", "\"$@@@{x}\""),
    ("\"a\n  @${x}\"", "\"a\n  @@@{x}\""),
    ("\"@@{y} @${x}\"", "\"@@{y} @@@{x}\""),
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
fn a_dollar_sign_behind_a_lone_at_sign_is_written_with_that_one_twice() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right) in VALUES {
            let sign = at(written, "${", 0).start;
            let error = Sentence::DollarSignAfterAnAtSign;
            wrong.extend(differs(place, written, right, |start| {
                error.at(start + sign)
            }));
            assert_eq!(written.replacen("${", "@@{", 1), right);
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

#[test]
fn the_tree_of_a_value_behind_an_at_sign() {
    let input = "<a href=\"/@${user}\" title=\"@@${b}\">@@@{c}</a>\n";
    assert_parse(
        "values_with_a_strings_sign_behind_an_at_sign",
        Entry::Content,
        input,
        &[
            Sentence::DollarSignAfterAnAtSign.at(at(input, "${", 0).start),
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 1).start),
        ],
    );
}

/// The other quotes a value may stand in are an error of their own, whose advice writes the value out. An
/// `@` in front of a value is written twice there too: `"/@@{x}"` would show the text `/@{x}`.
#[test]
fn a_value_in_other_quotes_is_written_out_with_its_at_sign_twice() {
    for (written, laros) in [
        ("`/@${x}`", "\"/@@@{x}\""),
        ("{`/@${x}`}", "\"/@@@{x}\""),
        ("'/@${x}'", "\"/@@@{x}\""),
        ("“/@${x}”", "\"/@@@{x}\""),
        ("`@${x}`", "\"@@@{x}\""),
        ("`${x}@${y}`", "\"@{x}@@@{y}\""),
        // Each `@` of a JavaScript string is one, and in the quotes of an attribute `@@` is.
        ("`a@@${x}`", "\"a@@@@@{x}\""),
        ("'a@@${x}'", "\"a@@@{x}\""),
        // No value stands right behind these.
        ("`a@b ${x}`", "\"a@b @{x}\""),
        ("`$${x}`", "\"$@{x}\""),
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
