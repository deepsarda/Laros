//! A string in backticks right behind a member, a call, an index or type arguments, as in
//! ``styled.button`color: red` `` and ``css<Props>`color: red` ``. JavaScript hands it to that value. In
//! Laros "only a single name tags a string. Behind a member, a call, an index or type arguments the
//! string is an argument: `styled.button("…")`, `css<Props>("…")`. JavaScript's string in backticks there
//! is one error whose advice is that call, and `laros fix` leaves it alone" (Language specification →
//! Lexical structure → Literals → Strings → Tagged strings, rule 1).

use laros_diagnostics::Code;

use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What stands before the string, and what stands before it in the call. "Only a function's own name takes
/// type arguments" (S140), so behind a call or an index the call has none.
const VALUES: [(&str, &str); 14] = [
    ("styled.button", "styled.button"),
    ("styled(Link)", "styled(Link)"),
    ("tags[0]", "tags[0]"),
    ("a.b.c", "a.b.c"),
    (
        "styled(Link).attrs({ a: 1 })",
        "styled(Link).attrs({ a: 1 })",
    ),
    ("f(a)(b)", "f(a)(b)"),
    ("css<Props>", "css<Props>"),
    ("css<Map<string, A>, B>", "css<Map<string, A>, B>"),
    ("css<B?>", "css<B?>"),
    ("css<Map<string, A>, B?>", "css<Map<string, A>, B?>"),
    ("styled.h1<Props>", "styled.h1<Props>"),
    ("styled.h1<A, B>", "styled.h1<A, B>"),
    ("styled(Link)<Props>", "styled(Link)"),
    ("tags[0]<Props>", "tags[0]"),
];

/// Members of what a call or an index gives, or of what may be `null`.
const MEMBERS: [(&str, &str); 4] = [
    ("f(a).tag", "f(a).tag"),
    ("xs[0].tag", "xs[0].tag"),
    ("xs[i + 1].tag", "xs[i + 1].tag"),
    ("a?.b", "a?.b"),
];

/// Places with `§` for the value and its string.
const PLACES: [(Entry, &str); 15] = [
    (Entry::Body, "x = §\nlog.info(\"x\")\n"),
    (Entry::Body, "x = §"),
    (Entry::Body, "§\nlog.info(\"x\")\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = g(§)\nlog.info(\"x\")\n"),
    (Entry::Body, "x = g(§, 1)\nlog.info(\"x\")\n"),
    (Entry::Body, "x = g(a, b: §)\nlog.info(\"x\")\n"),
    (Entry::Body, "x = [§, \"a\"]\nlog.info(\"x\")\n"),
    (Entry::Body, "x = { a: §, b: 1 }\nlog.info(\"x\")\n"),
    (Entry::Body, "x = (§)\nlog.info(\"x\")\n"),
    (Entry::Body, "x = §.trim()\nlog.info(\"x\")\n"),
    (Entry::Body, "x = a ?? §\nlog.info(\"x\")\n"),
    (Entry::File, "Button b = §\nstring c = \"x\"\n"),
    (Entry::File, "Button b = §"),
    (
        Entry::File,
        "component C() {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\n",
    ),
];

/// The error of `string`, in backticks on one line, whose advice is `call`.
fn on_one_line(start: usize, string: &str, call: &str) -> Diag {
    diag(
        Code::S187,
        start..start + string.len(),
        string,
        &format!("strings use double quotes, and {string} uses backticks"),
        &format!("Write a call, {call}: only a single name tags a string."),
    )
}

/// The error of `string`, in backticks over several lines, whose advice is a call. It says what to do with
/// code in the string, if there's some.
fn over_lines(start: usize, string: &str) -> Diag {
    let code = if string.contains("${") {
        " Write the code in it as Laros code in @{…}, on one line."
    } else {
        ""
    };
    diag(
        Code::S186,
        start..start + string.len(),
        string,
        "a string over several lines stands between `\"\"\"`, and this one between backticks",
        &format!(
            "Write a call, with `(\"\"\"` for the first backtick and `\"\"\")` for the last, since only a single name tags a string: the first ends its line, and the last stands on a line of its own. The indentation that all the lines share isn't part of the text.{code}"
        ),
    )
}

/// The call that the advice says to write is right in the string's place, and the tree around it is the
/// one around the string.
#[test]
fn a_string_in_backticks_behind_a_value_is_one_error_whose_advice_is_a_call() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (value, called) in VALUES.into_iter().chain(MEMBERS) {
            for text in ["color: red", "color: ${a}; width: ${f(b)}", ""] {
                let string = format!("`{text}`");
                let call = format!("{called}(\"{}\")", text.replace("${", "@{"));
                wrong.extend(differs(
                    place,
                    &format!("{value}{string}"),
                    &call,
                    |start| on_one_line(start + value.len(), &string, &call),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * (VALUES.len() + MEMBERS.len()) * 3);
}

#[test]
fn a_string_in_backticks_over_lines_behind_a_value_is_one_error_whose_advice_is_a_call() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (value, called) in VALUES.into_iter().chain(MEMBERS) {
            for text in ["\n  color: red;\n", "\n  color: ${a};\n  width: 1px;\n"] {
                let string = format!("`{text}`");
                let call = format!("{called}(\"\"\"{}\"\"\")", text.replace("${", "@{"));
                wrong.extend(differs(
                    place,
                    &format!("{value}{string}"),
                    &call,
                    |start| over_lines(start + value.len(), &string),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * (VALUES.len() + MEMBERS.len()) * 2);
}

#[test]
fn a_hole_left_open_in_such_a_string_is_its_one_error() {
    let mut wrong = Vec::new();
    for (value, _) in VALUES.into_iter().chain(MEMBERS) {
        let input = format!("x = {value}`a ${{b`\nlog.info(\"x\")\n");
        let left_open = diag(
            Code::S021,
            at(&input, "${", 0),
            "${",
            "this `${` is never closed",
            "Close it with `}` where its code ends.",
        );
        let found = check(Entry::Body, &input).diags;
        if found != [left_open] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, VALUES.len() + MEMBERS.len());
}

#[test]
fn the_tree_of_strings_in_backticks_behind_values() {
    let input = concat!(
        "x = g(styled(Link)`a`, 1)\n",
        "y = css<Props>`b ${c}`.trim()\n",
        "z = styled.h1<Props>`\n  d\n`\n",
    );
    assert_parse(
        "strings_in_backticks_behind_values",
        Entry::Body,
        input,
        &[
            on_one_line(at(input, "`a`", 0).start, "`a`", "styled(Link)(\"a\")"),
            on_one_line(
                at(input, "`b", 0).start,
                "`b ${c}`",
                "css<Props>(\"b @{c}\")",
            ),
            over_lines(at(input, "`\n  d", 0).start, "`\n  d\n`"),
        ],
    );
}

/// A `<` that doesn't touch the value before it, a `>` that doesn't touch the string, and operands between
/// them compare. The string is one in the wrong quotes there, as behind any operator, and all else reads
/// as with the right ones.
#[test]
fn a_string_in_backticks_behind_a_comparison_is_compared() {
    let mut wrong = Vec::new();
    let texts = [
        "x = c > §",
        "x = c >§",
        "x = a<b && c>§",
        "x = a<b || c>§",
        "x = a<b == c>§",
        "x = a<b + c>§",
        "x = a < b > §",
        "x = a<b> §",
        "x = a<b ?? c>§",
        "x = a<b?.c>§",
        "x = a < b>§",
        "f(a < b, c > §)",
        "f(a < b, c >§)",
        "x = [a < b, c > §]",
        "if (a < b && c > §) { f() }",
    ];
    for text in texts {
        let start = text.find('§').expect("a place for the string");
        let string = start.."`d`".len() + start;
        let found = check(Entry::Body, &text.replace('§', "`d`"));
        let meant = check(Entry::Body, &text.replace('§', "\"d\""));
        let wrong_quotes = diag(
            Code::S006,
            string.clone(),
            "`d`",
            "strings use double quotes, and `d` uses backticks",
            "Write \"d\". laros fix writes it.",
        )
        .safe("\"d\"");
        let mut others = found.diags.clone();
        others.retain(|diag| *diag != wrong_quotes);
        for diag in &mut others {
            for said in [&mut diag.text, &mut diag.message, &mut diag.fix] {
                *said = said.replace("`d`", "\"d\"");
            }
        }
        if others.len() + 1 != found.diags.len()
            || others != meant.diags
            || around(&found.root(), &string) != around(&meant.root(), &string)
        {
            wrong.push(format!(
                "{text:?}\n  {:?}\n  {:?}",
                found.diags, meant.diags
            ));
        }
    }
    assert_none(&wrong, texts.len());
}
