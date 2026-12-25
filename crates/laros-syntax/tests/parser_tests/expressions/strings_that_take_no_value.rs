//! Strings in which no value can be inserted: a pattern's, which is "a value to compare with, not one to
//! work out" (Language specification → Patterns → Pattern forms), and those read before any code runs, like
//! an import's path. With JavaScript's `${` in one, the error that people see says that at once. The one that
//! a `${` has elsewhere is found too, but it says how to insert a value, which would only lead to this one.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Such a string, in code with `§` for what's between its quotes.
struct Place {
    entry: Entry,
    code: &'static str,
    holds: Holds,
}

enum Holds {
    /// What a value is compared with.
    Pattern,
    /// Plain text: what the message calls the string, and its example of one.
    PlainText(&'static str, &'static str),
}

const PATTERNS: [Place; 5] = [
    pattern("x = match (a) {\n  \"§\" => 1\n  _ => 2\n}\n"),
    pattern("x = match (a) {\n  \"\"\"\n  §\n  \"\"\" => 1\n  _ => 2\n}\n"),
    pattern("x = match (a) {\n  \"b\" | \"§\" | \"c\" => 1\n  _ => 2\n}\n"),
    pattern("x = match (a) {\n  Circle(r, \"§\") => 1\n  _ => 2\n}\n"),
    pattern("match (a) {\n  \"§\" => { g() }\n  _ => { h() }\n}\n"),
];

const PLAIN_TEXTS: [Place; 6] = [
    a_path("import { a } from \"§\"\n"),
    a_path("import a from \"§\"\n"),
    a_path("import * as a from \"§\"\n"),
    a_path("import \"§\"\n"),
    plain_text(
        "import { \"§\" as a } from \"b\"\n",
        "the name of an export",
        "\"$t\"",
    ),
    plain_text(
        "test \"§\" { assert 1 == 1 }\n",
        "the name of a test",
        "test \"adds two numbers\"",
    ),
];

const fn a_path(code: &'static str) -> Place {
    plain_text(code, "the path of an import", "\"~/lib/words\"")
}

const fn pattern(code: &'static str) -> Place {
    Place {
        entry: Entry::Body,
        code,
        holds: Holds::Pattern,
    }
}

const fn plain_text(code: &'static str, what: &'static str, example: &'static str) -> Place {
    Place {
        entry: Entry::File,
        code,
        holds: Holds::PlainText(what, example),
    }
}

impl Place {
    /// Where the string's text starts.
    fn start(&self) -> usize {
        self.code.find('§').expect("a place for the text")
    }

    /// The error at the `hole` that starts at byte `start` of the string's text.
    fn takes_none(&self, start: usize, hole: &str) -> Diag {
        let at = self.start() + start..self.start() + start + hole.len();
        match self.holds {
            Holds::Pattern => diag(
                Code::S143,
                at,
                hole,
                "A case of a `match` has to be a fixed text, so you can't insert a value into it",
                "To compare with a text that has a value in it, use an `if`, for example: \
                 `if (name == fullName) { … }`.\nTo write the braces as text, put a `\\` in front of each: \
                 `\\{` and `\\}`.",
            ),
            Holds::PlainText(what, example) => diag(
                Code::S160,
                at,
                hole,
                &format!(
                    "You can't insert a value into {what}, because Laros reads it before any of your \
                     code runs"
                ),
                &format!("Write it out in full, for example: `{example}`."),
            ),
        }
    }

    /// The mistakes of `text` in a string that does take values, as if it stood in this one. Those of the
    /// signs, and of the code in the braces, are the same in both.
    fn mistakes_of_any_string(&self, text: &str) -> Vec<Diag> {
        let code = if self.code.contains("\"\"\"") {
            "x = \"\"\"\n  §\n  \"\"\"\n"
        } else {
            "x = \"§\"\n"
        };
        let mut found = check(Entry::Body, &code.replace('§', text)).found;
        let start = code.find('§').expect("a place for the text");
        let moved = |at: usize| at - start + self.start();
        for error in &mut found {
            error.at = moved(error.at.start)..moved(error.at.end);
            error.over = error
                .over
                .take()
                .map(|over| moved(over.start)..moved(over.end));
        }
        found
    }
}

fn places() -> impl Iterator<Item = &'static Place> {
    PATTERNS.iter().chain(&PLAIN_TEXTS)
}

/// A text, and its values, with where each starts.
type Text<'a> = (&'a str, Vec<(usize, &'a str)>);

/// Asserts for each of `texts`, in every place, that people see `seen`, and that what's found is what any
/// string with the text has, and that this one takes none of its values.
#[track_caller]
fn assert_told(texts: &[Text<'_>], seen: impl Fn(&Place, &Text<'_>) -> Vec<Diag>) {
    let mut wrong = Vec::new();
    for place in places() {
        for text in texts {
            let input = place.code.replace('§', text.0);
            let checked = check(place.entry, &input);
            let values = text.1.iter().map(|(at, hole)| place.takes_none(*at, hole));
            let mut found = place.mistakes_of_any_string(text.0);
            found.extend(values);
            found.sort_by_key(|error| error.at.start);
            if checked.diags != seen(place, text) || checked.found != found {
                wrong.push(format!(
                    "{input:?}\n  shows {:?}\n  found {:?}\n  meant {found:?}",
                    checked.diags, checked.found
                ));
            }
        }
    }
    assert_none(&wrong, places().count() * texts.len());
}

/// Values in such strings, with where each starts. What's wrong in the braces isn't shown, since nothing
/// can stand there.
const VALUES: [(&str, &[(usize, &str)]); 19] = [
    ("${b}", &[(0, "${b}")]),
    ("a${b}c", &[(1, "${b}")]),
    ("a${b}c${d}", &[(1, "${b}"), (6, "${d}")]),
    ("a${b}c@{d}", &[(1, "${b}"), (6, "@{d}")]),
    ("a@{b}c${d}", &[(1, "@{b}"), (6, "${d}")]),
    ("${b}${c}", &[(0, "${b}"), (4, "${c}")]),
    ("${b.c + 1}", &[(0, "${b.c + 1}")]),
    ("${f(\"x\")}", &[(0, "${f(\"x\")}")]),
    ("$${b}", &[(1, "${b}")]),
    ("@${b}", &[(1, "${b}")]),
    ("\\\\${b}", &[(2, "${b}")]),
    ("$\\{a\\} ${b}", &[(7, "${b}")]),
    ("\\@{a} ${b}", &[(6, "${b}")]),
    ("{a} ${b}", &[(4, "${b}")]),
    ("${}", &[(0, "${}")]),
    ("a${b + }c", &[(1, "${b + }")]),
    ("${b c}", &[(0, "${b c}")]),
    // Left open before the quote. With a `}` it would still be a mistake.
    ("a${b", &[(1, "${b")]),
    ("a ${b.c", &[(2, "${b.c")]),
];

/// The first is seen, whichever sign it has, and none is told how to insert a value.
#[test]
fn a_value_is_told_that_the_string_takes_none_with_either_sign() {
    for sign in ["${", "@{"] {
        let texts = VALUES.map(|(text, holes)| {
            let holes = holes
                .iter()
                .map(|(at, hole)| (*at, hole.replace("${", sign)));
            (text.replace("${", sign), holes.collect::<Vec<_>>())
        });
        let texts: Vec<Text<'_>> = texts
            .iter()
            .map(|(text, holes)| {
                let holes = holes.iter().map(|(at, hole)| (*at, hole.as_str()));
                (text.as_str(), holes.collect())
            })
            .collect();
        assert_told(&texts, |place, (_, holes)| {
            let (at, hole) = holes[0];
            vec![place.takes_none(at, hole)]
        });
    }
}

#[test]
fn values_on_two_lines_of_a_pattern_are_an_error_on_each() {
    let place = &PATTERNS[1];
    for (first, second) in [("${b}", "${c}"), ("${b}", "@{c}"), ("@{b}", "${c}")] {
        let text = format!("a {first}\n  {second} d");
        let checked = check(place.entry, &place.code.replace('§', &text));
        let takes_none = [place.takes_none(2, first), place.takes_none(9, second)];
        assert_eq!(checked.diags, takes_none, "{text:?}");
        let mut found = place.mistakes_of_any_string(&text);
        found.extend(takes_none);
        found.sort_by_key(|error| error.at.start);
        assert_eq!(checked.found, found, "{text:?}");
    }
}

/// What's missing is the quote, so people see that.
#[test]
fn a_string_left_open_behind_a_value_has_the_same_errors_with_either_sign() {
    for (entry, code) in [
        (Entry::Body, "x = match (a) {\n  \"a§ => 1\n  _ => 2\n}\n"),
        (Entry::File, "import { a } from \"./§\n"),
        (Entry::File, "import { \"a§ as b } from c\n"),
        (Entry::File, "test \"a§ {\n  assert 1 == 1\n}\n"),
    ] {
        let input = code.replace('§', "${b}");
        let checked = check(entry, &input);
        let not_closed = diag(
            Code::S007,
            at(&input, "\"", 0),
            "\"",
            "this string isn't closed before the end of its line",
            "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
        );
        assert_eq!(checked.diags.first(), Some(&not_closed), "{input:?}");
        let mut meant = check(entry, &code.replace('§', "@{b}")).found;
        for error in &mut meant {
            error.text = error.text.replace("@{b}", "${b}");
            error.message = error.message.replace("@{b}", "${b}");
        }
        let is_sign = |error: &Diag| error.code == Code::S193;
        let (signs, others): (Vec<_>, Vec<_>) = checked.found.into_iter().partition(is_sign);
        let signs: Vec<_> = signs.into_iter().map(|sign| sign.at).collect();
        assert_eq!(signs, [at(&input, "${", 0)], "{input:?}");
        assert_eq!(others, meant, "{input:?}");
    }
}

/// The quotes are told first. Once `laros fix` has mended them, the string is one of those above.
#[test]
fn single_quotes_around_a_value_are_told_before_that_the_string_takes_none() {
    let mut wrong = Vec::new();
    let of_one_line = || places().filter(|place| !place.code.contains("\"\"\""));
    for (place, hole) in of_one_line().flat_map(|place| [(place, "${b}"), (place, "@{b}")]) {
        let quoted = format!("'a{hole}'");
        let right = format!("\"a{hole}\"");
        let input = place.code.replace("\"§\"", &quoted);
        let checked = check(place.entry, &input);
        let quotes = diag(
            Code::S006,
            at(&input, &quoted, 0),
            &quoted,
            &format!("strings use double quotes, and {quoted} uses single ones"),
            &format!("Write {right}. laros fix writes it."),
        )
        .safe(&right);
        // JavaScript's sign is found too, and nothing else.
        let others = checked.found.iter().filter(|error| **error != quotes);
        let others: Vec<_> = others.map(|it| (it.code, it.at.start)).collect();
        let sign = input.find("${").map(|start| (Code::S193, start));
        if checked.diags != [quotes] || others != Vec::from_iter(sign) {
            wrong.push(format!("{input:?}\n  {:?}", checked.found));
        }
    }
    assert_none(&wrong, of_one_line().count() * 2);
}

/// Another mistake in the string changes nothing about the value, and the first of them is seen.
#[test]
fn a_value_beside_another_mistake_of_the_string_is_told_the_same() {
    let not_an_escape = |place: &Place| {
        let start = place.start();
        diag(
            Code::S009,
            start..start + 2,
            "\\q",
            "\\q isn't an escape",
            "Write \\\\q for a backslash and a q. The escapes are \\\\, \\\", \\@, \\{, \\}, \\n, \\r, \\t, \\0 \
             and \\u{…}.",
        )
    };
    let behind_it = [
        ("\\q${b}", vec![(2, "${b}")]),
        ("\\q@{b}", vec![(2, "@{b}")]),
    ];
    assert_told(&behind_it, |place, _| vec![not_an_escape(place)]);
    let before_it = [
        ("${b}\\q", vec![(0, "${b}")]),
        ("@{b}\\q", vec![(0, "@{b}")]),
    ];
    assert_told(&before_it, |place, (_, holes)| {
        vec![place.takes_none(0, holes[0].1)]
    });
}

#[test]
fn signs_that_insert_nothing_are_text() {
    let texts = [
        "$b",
        "$ {b}",
        "{b}",
        "$\\{b\\}",
        "$\\{b}",
        "\\@{b}",
        "@\\{b\\}",
        "\\\\\\@{b}",
        "@b/c",
        "me@b.com",
        "$5 @ 5$",
    ];
    assert_told(&texts.map(|text| (text, Vec::new())), |_, _| Vec::new());
}

#[test]
fn a_pattern_and_the_strings_of_a_file_with_javascripts_sign() {
    let input = "x = match (a) {\n  \"a${b}c${d}\" => 1\n  _ => 2\n}\n";
    assert_parse(
        "a_pattern_with_javascripts_sign",
        Entry::Body,
        input,
        &[PATTERNS[0].takes_none(1, "${b}")],
    );
    let input = concat!(
        "import { a } from \"./${b}/${c}\"\n",
        "import { \"d${e}\" as d } from \"d\"\n",
        "test \"f ${g}\" { assert 1 == 1 }\n",
    );
    let error = |place: usize, hole: &str| {
        let mut error = PLAIN_TEXTS[place].takes_none(0, hole);
        error.at = at(input, hole, 0);
        error
    };
    assert_parse(
        "strings_of_a_file_with_javascripts_sign",
        Entry::File,
        input,
        &[error(0, "${b}"), error(4, "${e}"), error(5, "${g}")],
    );
}
