//! An address without its quotes isn't a comment: "a name with `://` right after it, and neither a
//! space nor the line's end behind that, like `https://example.com/a`. The whole address is one
//! error, and its value is the text as it's written" (Language specification → Lexical structure →
//! Comments, rule 4).

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::first_of_each_line;
use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `address`, which starts at `start`. "`laros fix` leaves it alone."
fn no_quotes(start: usize, address: &str) -> Diag {
    diag(
        Code::S183,
        start..start + address.len(),
        address,
        &format!("`{address}` is a text, and its quotes are missing"),
        &format!("Write \"{}\".", address.replace("${", "@{")),
    )
}

/// More texts with `§` where a text stands: patterns, a map's keys, settings, the value of a
/// function's block, an arm of a component's `match`, and beside operators and a label.
const PLACES_OF_A_TEXT: [(Entry, &str); 21] = [
    (Entry::Body, "string c = §\nz = 1\n"),
    (Entry::Body, "mut string c = §\nz = 1\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = § + c\nz = 1\n"),
    (Entry::Body, "if (c == §) { d() }\nz = 1\n"),
    (Entry::Body, "x = [c, §]\nz = 1\n"),
    (Entry::Body, "f(c:§)\nz = 1\n"),
    // The `:` behind it is the entry's.
    (Entry::Body, "x = { §: 1 }\nz = 1\n"),
    (Entry::Body, "x = { \"c\": 1, §: 2 }\nz = 1\n"),
    (Entry::Body, "f(() => { §: 1 })\nz = 1\n"),
    (
        Entry::Body,
        "x = match (s) {\n  § => 1\n  _ => 2\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "x = match (s) {\n  \"c\" | § => 1\n  _ => 2\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "x = match (s) {\n  Link(§, _) => 1\n  _ => 2\n}\nz = 1\n",
    ),
    (Entry::MatchArms, "§ => 1\n_ => 2\n"),
    (
        Entry::Content,
        "@match (s) {\n  § => <p>x</p>\n  _ => <p>y</p>\n}\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "function string f() {\n  c()\n  §\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component C(string s) {\n  match (s) {\n    \"a\" => §\n    _ => <p>x</p>\n  }\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Content,
        "@match (s) {\n  \"a\" => §\n  _ => <p>x</p>\n}\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "component C(string s = §) {\n  <p>@{s}</p>\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Config,
        "env { public string appUrl = § }\ntarget: Node()\n",
    ),
    (
        Entry::Config,
        "destinations { a: Destination { url: § } }\ntarget: Node()\n",
    ),
];

/// Addresses with nothing in them that ends one, and that close every bracket that they open.
const ADDRESSES: [&str; 17] = [
    "https://example.com/a",
    "https://example.com",
    "https://example.com/",
    "http://localhost:3000",
    "ws://example.com/a",
    "postgres://a@example.com:5432/b",
    "file:///a/b",
    "https://example.com/a-b_c/~d.html",
    "https://example.com/?a=1&b=%20+c#d!e",
    // A `.` or a `:` inside it is part of it.
    "https://example.com:8080/a.b:c.d",
    // And so is what would start a comment.
    "https://example.com//a",
    "https://example.com/*/a",
    "https://web.example/https://example.com/a",
    "https://example.com/a_(b)",
    "https://example.com/(a_(b))/{c}/d[]",
    "https://[::1]:3000/a",
    "https://bücher.example/straße/本",
];

/// "The whole address is one error", wherever a value or a text's pattern stands, and what's around
/// it is read as it is around the text.
#[test]
fn an_address_is_one_error_in_every_place_of_a_value() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let values = PLACES.into_iter().map(|place| (place, "a == b"));
    let texts = PLACES_OF_A_TEXT.into_iter().map(|place| (place, "\"b\""));
    for (place, right) in values.chain(texts) {
        for address in ADDRESSES {
            all += 1;
            wrong.extend(differs(place, address, right, |start| {
                no_quotes(start, address)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// "A `${id}` in it" is JavaScript's, so the advice writes it as Laros's `@{id}`.
#[test]
fn an_address_with_a_hole_is_quoted_with_the_sign_of_laros() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in PLACES {
        for address in [
            "https://example.com/${b}",
            "https://example.com/${b.c}/d?e=${f(1)}",
        ] {
            all += 1;
            wrong.extend(differs(place, address, "a == b", |start| {
                no_quotes(start, address)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Texts with an address for `§`: "It ends before a space, a line's end, a quote, a `<`, a `,`, a
/// `;`, or a closing bracket that it didn't open; a `.` or a `:` at its end isn't part of it".
const ENDS: [(Entry, &str); 27] = [
    // A space, a line's end and the file's.
    (Entry::Body, "x = § \nz = 1\n"),
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "x = §\r\nz = 1\r\n"),
    (Entry::Body, "x = §"),
    // A quote.
    (Entry::Body, "x = §\"\nz = 1\n"),
    // A `<`, which may start a comment or a closing tag.
    (Entry::Body, "f(§<b)\nz = 1\n"),
    (Entry::Body, "x = §<!-- b -->\nz = 1\n"),
    (Entry::Content, "<p>@{§</p>\n<i>z</i>\n"),
    // A bracket that it didn't open, which may be one that nothing opened.
    (Entry::Body, "f(§)\nz = 1\n"),
    (Entry::Body, "x = [§]\nz = 1\n"),
    (Entry::Body, "x = { \"b\": §}\nz = 1\n"),
    (Entry::Body, "x = \"b @{§}\"\nz = 1\n"),
    (Entry::Content, "<p title=@{§}>x</p>\n"),
    (Entry::Body, "x = §)\nz = 1\n"),
    (Entry::Body, "f([§)\nz = 1\n"),
    // A `,` or a `;`, whatever is behind it.
    (Entry::Body, "f(§, b)\nz = 1\n"),
    (Entry::Body, "f(§,b)\nz = 1\n"),
    (Entry::Body, "f(\n  §,\n  b\n)\nz = 1\n"),
    (Entry::Body, "x = [§,]\nz = 1\n"),
    (Entry::Body, "x = [§,\"b\"]\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "x = §;z = 1\n"),
    (Entry::Body, "x = §;\nz = 1\n"),
    (Entry::Body, "x = §;"),
    // A `.` or a `:` at its end.
    (Entry::Body, "f(§.)\nz = 1\n"),
    (Entry::Body, "f(§., b)\nz = 1\n"),
    (Entry::Body, "x = §:\nz = 1\n"),
];

/// `error`, whose text has the text `quoted` in quotes, where the text has none.
fn without_the_quotes(error: Diag, quoted: &Range<usize>) -> Diag {
    let moved = |range: Range<usize>| {
        if range.end <= quoted.start {
            return range;
        }
        assert!(range.start >= quoted.end, "an error over the text itself");
        range.start - 2..range.end - 2
    };
    Diag {
        at: moved(error.at),
        over: error.over.map(moved),
        ..error
    }
}

/// So behind an address, code goes on as it does behind the text in quotes: a mistake there is the
/// same one, and there's no other. The line shows the first of them.
#[test]
fn an_address_ends_where_the_text_was_meant_to_end() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in ENDS {
        for address in ["https://example.com/a", "https://example.com/a_(b)"] {
            all += 1;
            let start = text.find('§').expect("a place for the address");
            let quoted = format!("\"{address}\"");
            let in_quotes = start..start + quoted.len();
            let meant = check(entry, &text.replace('§', &quoted));
            let mut expected: Vec<Diag> = meant
                .found
                .iter()
                .map(|error| without_the_quotes(error.clone(), &in_quotes))
                .collect();
            expected.push(no_quotes(start, address));
            expected.sort_by_key(|error| error.at.start);
            let input = text.replace('§', address);
            let mut checked = check(entry, &input);
            checked.found.sort_by_key(|error| error.at.start);
            let shown = first_of_each_line(&input, expected.clone());
            let same = around(&checked.root(), &(start..start + address.len()))
                == around(&meant.root(), &in_quotes);
            if checked.found != expected || checked.diags != shown || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  expected {expected:?}\n  found    {:?}\n  shown    {:?}",
                    checked.found, checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// "A run of broken text is one error", and "a broken statement resumes at the next line" (Compiler →
/// 10. The front end → The parser → Recovery, rules 1 and 3): what's left over right behind an address
/// gives no error of its own, and nothing of it or below it is lost. Below a line that ends with a
/// `.`, the statement goes on, as it does behind any value (Lexical structure → Statements and line
/// breaks, rule 1).
#[test]
fn what_is_left_over_right_behind_an_address_is_part_of_its_one_error() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (text, behind, statements) in [
        ("x = §\"b\"\nz = 1\n", "\"b\"", 3),
        ("f(§\"b\")\nz = 1\n", "\"b\"", 2),
        ("f(§'b')\nz = 1\n", "'b'", 2),
        ("x = §.\nz = 1\n", ".", 1),
    ] {
        for address in ["https://example.com/a", "https://example.com/a_(b)"] {
            all += 1;
            let start = text.find('§').expect("a place for the address");
            let input = text.replace('§', address);
            let checked = check(Entry::Body, &input);
            let end = start + address.len();
            let kept = checked.root().descendants_with_tokens().any(|part| {
                usize::from(part.text_range().start()) == end && part.to_string() == behind
            });
            let found = checked.root().children().count();
            if checked.diags != [no_quotes(start, address)] || !kept || found != statements {
                wrong.push(format!(
                    "{input:?}, kept: {kept}, statements: {found}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// Only "a `:` at its end isn't part of it", so a `:1` is, as a port is, also where the address was
/// meant to be a map's key.
#[test]
fn a_colon_with_a_digit_behind_it_is_part_of_an_address() {
    let address = "https://example.com/a:1";
    for text in [
        "x = { § }\nz = 1\n",
        "x = {§}\nz = 1\n",
        "f({ \"b\": 1, § })\nz = 1\n",
    ] {
        let start = text.find('§').expect("a place for the address");
        let input = text.replace('§', address);
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [no_quotes(start, address)], "{input:?}");
        assert_eq!(checked.root().children().count(), 2, "{input:?}");
    }
}

/// "A `//` inside a string […] is part of it, not an error", and "in markup text, both are plain
/// text, as in HTML". A quoted attribute value is a string too.
#[test]
fn an_address_in_a_string_or_in_page_text_is_no_error() {
    for (entry, text) in [
        (Entry::Body, "x = \"https://example.com/a\"\n"),
        (
            Entry::Body,
            "x = \"see https://example.com/a // b /* c */ d\"\n",
        ),
        (Entry::Body, "x = \"https://example.com/@{b}/c\"\n"),
        (
            Entry::Body,
            "x = \"\"\"\n  https://example.com/a // b\n  \"\"\"\n",
        ),
        (Entry::Content, "<p>https://example.com/a</p>\n"),
        (
            Entry::Content,
            "<p>see https://example.com/a // b /* c */ d</p>\n",
        ),
        (
            Entry::Content,
            "<p>@{b} https://example.com/a, @{c}//d</p>\n",
        ),
        (Entry::Content, "@if (b) { <p>https://example.com/a</p> }\n"),
        (Entry::Content, "<a href=\"https://example.com/a\">b</a>\n"),
        (
            Entry::Content,
            "<a href=\"https://example.com/@{b}/c\">b</a>\n",
        ),
    ] {
        let checked = check(entry, text);
        assert_eq!(checked.diags, [], "{text:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{text:?}");
        let comments = checked
            .root()
            .descendants_with_tokens()
            .filter(|element| element.kind() == SyntaxKind::COMMENT)
            .count();
        assert_eq!(comments, 0, "{text:?}");
    }
}

#[test]
fn the_tree_of_a_file_with_addresses_in_its_code() {
    let input = concat!(
        "string home = https://example.com/a\n",
        "\n",
        "function string go(string s = http://localhost:3000) {\n",
        "  List<string> all = [https://example.com/b,https://example.com/c_(d),\n",
        "    https://example.com/k_(l)]\n",
        "  f(all, url: https://example.com/e); g()\n",
        "  Map<string, number> hosts = { http://localhost:4000: 1 }\n",
        "  return match (s) {\n",
        "    https://example.com/f => \"a\"\n",
        "    _ => s\n",
        "  }\n",
        "}\n",
        "\n",
        "component C() {\n",
        "  <p title=@{https://example.com/h}>https://example.com/i</p>\n",
        "}\n",
    );
    let expected = [
        "https://example.com/a",
        "http://localhost:3000",
        "https://example.com/b",
        "https://example.com/k_(l)",
        "https://example.com/e",
        "http://localhost:4000",
        "https://example.com/f",
        "https://example.com/h",
    ]
    .map(|address| no_quotes(at(input, address, 0).start, address));
    assert_parse(
        "addresses_without_their_quotes",
        Entry::File,
        input,
        &expected,
    );
}

#[test]
fn the_trees_of_what_is_left_over_right_behind_an_address() {
    let input = concat!(
        "x = https://example.com/a\"b\"\n",
        "f(https://example.com/b'c')\n",
        "y = { https://example.com/c:1 }\n",
        "z = 1\n",
    );
    let expected = ["a", "b", "c:1"].map(|end| {
        let address = format!("https://example.com/{end}");
        no_quotes(at(input, &address, 0).start, &address)
    });
    assert_parse(
        "left_over_right_behind_an_address",
        Entry::Body,
        input,
        &expected,
    );
}
