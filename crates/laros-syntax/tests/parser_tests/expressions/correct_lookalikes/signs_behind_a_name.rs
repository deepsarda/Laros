//! A name of your own, a sign and another value, as a statement: `count * gql"$"`. The name may look like a
//! misspelled keyword or be a word of another language, and it's a name all the same, since a sign that stands
//! between two values follows it (Language specification → Expressions → Grammar: `Binary`).
//!
//! No keyword has such a sign behind it. The nearest is `import * as a from "…"`, beside `count * as`.

use crate::around::{assert_none, differs_by};
use crate::{Entry, assert_parse};

/// `count` is near `mount`, and `foreach` a loop of other languages. None is in the lists of keywords
/// (Lexical structure → Keywords), so a program may call something each of them.
const NAMES: [&str; 5] = ["count", "mach", "retrun", "pages", "foreach"];

/// Every `BinaryOp` of the grammar.
const SIGNS: [&str; 14] = [
    "*", "/", "%", "+", "-", "<", "<=", ">", ">=", "==", "!=", "&&", "||", "??",
];

/// `as` and `from` are keywords in an `import` alone.
const VALUES: [&str; 8] = [
    "b",
    "as",
    "from",
    "f(b)",
    "gql\"$\"",
    "url\"/a\"",
    "\"b\"",
    "1",
];

const PLACES: [&str; 5] = [
    "function void f() {\n  §\n  c = 1\n}\n",
    "function void f() {\n  c = 1\n  §\n  g()\n}\n",
    "function void f() {\n  c = 1\n  <!-- d -->\n  §\n}\n",
    "function void f() {\n  <!-- d --> §\n  g()\n}\n",
    "component C() {\n  §\n  <p>d</p>\n}\n",
];

/// The tree is the one of `a * b`, whose first name looks like no other word.
#[test]
fn a_name_like_another_word_before_a_sign_reads_as_any_name_does() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for sign in SIGNS {
            for value in VALUES {
                let text = place.replace('§', &format!("§ {sign} {value}"));
                for name in NAMES {
                    wrong.extend(differs_by((Entry::File, &text), name, "a", |_| Vec::new()));
                }
            }
        }
    }
    let all = PLACES.len() * SIGNS.len() * VALUES.len() * NAMES.len();
    assert_none(&wrong, all);
}

/// A `<` behind a value is less-than, also where it touches the name behind it (Markup → Modes → Where a tag
/// can start). The `c = 1` on the next line of the first place is an assignment, and no attribute of a `<b`.
#[test]
fn a_less_than_that_touches_the_name_behind_it_reads_as_one_with_a_space() {
    let mut wrong = Vec::new();
    for place in PLACES {
        let text = place.replace('§', "§ <b");
        for name in NAMES {
            wrong.extend(differs_by((Entry::File, &text), name, "a", |_| Vec::new()));
        }
    }
    assert_none(&wrong, PLACES.len() * NAMES.len());
}

#[test]
fn the_trees_of_a_name_like_another_word_before_each_sign() {
    let input = concat!(
        "function void f() {\n",
        "  count * gql\"$\"\n",
        "  mach / b\n",
        "  retrun % 1\n",
        "  pages + \"b\"\n",
        "  foreach - f(b)\n",
        "  <!-- d -->\n",
        "  count < b\n",
        "  mach <= 1\n",
        "  retrun > f(b)\n",
        "  pages >= url\"/a\"\n",
        "  foreach == \"b\"\n",
        "  count != gql\"$\"\n",
        "  <!-- d --> mach && f(b)\n",
        "  retrun || b\n",
        "  pages ?? url\"/a\"\n",
        "}\n",
    );
    assert_parse("signs_behind_a_name", Entry::File, input, &[]);
}
