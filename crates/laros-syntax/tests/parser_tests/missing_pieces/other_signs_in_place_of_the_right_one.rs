//! A word or a sign that does the same job in another language, or elsewhere in Laros, at the place of the
//! right one: `import { a } of "~/a"`. "A wrong word or sign where something else belongs is marked
//! itself" (docs/errors.md → What an error looks like), so nothing is missing there, and the quick fix
//! swaps the two.

use laros_diagnostics::{Message, messages::S085};

use super::{Fix, assert_all_right, said, wrong_errors};
use crate::Entry;

/// Texts with one wrong sign, the right one, and the text with that.
const WITH_A_FIX: [(Entry, &str, &str, &str); 11] = [
    (
        Entry::File,
        "import { a } «of» \"~/a\"\n",
        "from",
        "import { a } from \"~/a\"\n",
    ),
    (
        Entry::File,
        "import { a } «in» \"~/a\"\n",
        "from",
        "import { a } from \"~/a\"\n",
    ),
    (
        Entry::File,
        "import { a } «=» \"~/a\"\n",
        "from",
        "import { a } from \"~/a\"\n",
    ),
    (
        Entry::File,
        "import { a } «:» \"~/a\"\n",
        "from",
        "import { a } from \"~/a\"\n",
    ),
    (
        Entry::Body,
        "x = match (a) {\n  1 «->» 2\n  _ => 3\n}\ny = 2\n",
        "=>",
        "x = match (a) {\n  1 => 2\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = match (a) {\n  1 «:» 2\n  _ => 3\n}\ny = 2\n",
        "=>",
        "x = match (a) {\n  1 => 2\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = match (a) {\n  1 «=» 2\n  _ => 3\n}\ny = 2\n",
        "=>",
        "x = match (a) {\n  1 => 2\n  _ => 3\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = { \"a\" «=>» 1 }\n",
        ":",
        "x = { \"a\": 1 }\n",
    ),
    (Entry::Body, "x = f(a«;» b)\n", ",", "x = f(a, b)\n"),
    (Entry::Body, "x = [1«;» 2, 3]\n", ",", "x = [1, 2, 3]\n"),
    (
        Entry::File,
        "function void f(number a«;» number b) { }\n",
        ",",
        "function void f(number a, number b) { }\n",
    ),
];

/// The same for a `{`, whose `}` may be missing as well, as in Python, so there's no quick fix.
const BRACES: [(Entry, &str); 2] = [
    (Entry::File, "record R «:»\n  string a\n}\nnumber b = 2\n"),
    (
        Entry::File,
        "function void f()«:»\n  g()\n}\nnumber b = 2\n",
    ),
];

#[test]
fn a_sign_that_stands_for_the_right_one_is_marked_itself_and_the_fix_swaps_the_two() {
    assert_all_right(WITH_A_FIX.map(|(entry, text, right, fixed)| {
        let wrong = super::unmark(text);
        let says = said::this_instead(right, &wrong.0[wrong.1]);
        wrong_errors(entry, text, &says, Fix::To(fixed))
    }));
}

/// What a declaration lacks is said as it is without the colon.
#[test]
fn a_colon_in_place_of_an_equals_sign_leaves_the_declaration_without_a_value() {
    let in_a_file = S085::Mut {
        name: "a",
        example: "number a = 0",
    };
    let in_a_body = S085::Plain {
        name: "a",
        example: "string a = \"\"",
    };
    let cases: [(Entry, &str, Message); 2] = [
        (
            Entry::File,
            "number «a» : 1\nnumber b = 2\n",
            in_a_file.into(),
        ),
        (Entry::Body, "string «a» : \"b\"\ny = 2\n", in_a_body.into()),
    ];
    assert_all_right(cases.map(|(entry, text, says)| wrong_errors(entry, text, &says, Fix::Any)));
}

#[test]
fn a_colon_in_place_of_an_opening_brace_is_marked_itself_and_has_no_fix() {
    assert_all_right(
        BRACES
            .map(|(entry, text)| wrong_errors(entry, text, &said::this_instead("{", ":"), Fix::No)),
    );
}
