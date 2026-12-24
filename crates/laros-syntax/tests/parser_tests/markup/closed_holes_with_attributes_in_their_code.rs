//! Holes whose `}` is written, and whose own code holds what a tag's attribute looks like: a name, a
//! `=` and a value, or a tag. All of it is the hole's (`Insertion = "@{" { ConstDecl end } Expression
//! "}"`, Language specification → Markup → Attributes), and white space around a `=` changes nothing.
//! Only a hole with no `}` ends before the next attribute: `holes_left_open_before_another_attribute`.

use laros_diagnostics::Code;

use crate::around::{around, assert_none};
use crate::reads_as::without_trivia;
use crate::{Checked, Entry, assert_parse, at, check, diag};

/// Code with no space around its `=` or before its tag, and the same code with one.
type Written = (&'static str, &'static str);

const ON_ONE_LINE: [Written; 17] = [
    ("string x=\"b\"; x", "string x = \"b\"; x"),
    ("string x=\"b\"; x ", "string x = \"b\"; x "),
    (
        "string x=\"b\"; string y=\"c\"; x + y",
        "string x = \"b\"; string y = \"c\"; x + y",
    ),
    ("T x=f(\"b\"); x.name", "T x = f(\"b\"); x.name"),
    ("boolean b=\"x\" > y; b", "boolean b = \"x\" > y; b"),
    ("x==\"b\"", "x == \"b\""),
    ("a && x!=\"b\"", "a && x != \"b\""),
    ("() => q=\"b\"", "() => q = \"b\""),
    ("() => { q=\"b\" }", "() => { q = \"b\" }"),
    (
        "() => { q=\"b\"; open=true }",
        "() => { q = \"b\"; open = true }",
    ),
    (
        "if (a) b else<b class=\"c\">x</b>",
        "if (a) b else <b class=\"c\">x</b>",
    ),
    ("if (a) b else<b/>", "if (a) b else <b/>"),
    (
        "if (a) b else<Icon name=\"c\"/>",
        "if (a) b else <Icon name=\"c\" />",
    ),
    (
        "if (a)<b class=\"c\">x</b> else c",
        "if (a) <b class=\"c\">x</b> else c",
    ),
    ("<b class=\"c\" id=@{d}/>", "<b class=\"c\" id=@{d} />"),
    (
        "l.map((T t) =><li class=\"c\">@{t}</li>)",
        "l.map((T t) => <li class=\"c\">@{t}</li>)",
    ),
    ("f(a,<b class=\"c\"/>)", "f(a, <b class=\"c\" />)"),
];

/// Its `}` stands on a line below the first one that looks like an attribute.
const OVER_LINES: [Written; 6] = [
    ("string x=\"b\"\n  x", "string x = \"b\"\n  x"),
    ("\n  string x=\"b\"\n  x\n", "\n  string x = \"b\"\n  x\n"),
    (
        "\n  string x=\"b\"\n\n  string y=\"c\"\n  x + y\n",
        "\n  string x = \"b\"\n\n  string y = \"c\"\n  x + y\n",
    ),
    (
        "() => {\n    q=\"b\"\n    r=\"c\"\n  }",
        "() => {\n    q = \"b\"\n    r = \"c\"\n  }",
    ),
    (
        "if (a) b\n  else<b class=\"c\">x</b>",
        "if (a) b\n  else <b class=\"c\">x</b>",
    ),
    (
        "f(a,\n  <b\n    class=\"c\"\n  />)",
        "f(a,\n  <b\n    class = \"c\"\n  />)",
    ),
];

/// Code that's an error in a hole, and an assignment or a constant with nothing after it all the
/// same.
const REFUSED: [Written; 6] = [
    ("body=\"b\"", "body = \"b\""),
    ("b=@{b}", "b = @{b}"),
    ("t body=\"b\"", "t body = \"b\""),
    ("t body=@{b} ", "t body = @{b} "),
    ("string x=@{b}; x", "string x = @{b}; x"),
    ("body=\"b\"; id=\"c\"; x", "body = \"b\"; id = \"c\"; x"),
];

/// Tags and text with `§` for a hole.
const PLACES: [(Entry, &str); 8] = [
    (Entry::Content, "<Card title=§ />\n<i>z</i>\n"),
    (
        Entry::Content,
        "<Card title=§ body=\"d\" on:click=@{save} />\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<p id=\"d\" title=§ class=@{e} open>w</p>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<p\n  title=§\n  class=\"d\"\n>w</p>\n<i>z</i>\n",
    ),
    // In content, what follows it is text.
    (Entry::Content, "<p>§ e=\"d\"</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>a §</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C() {\n  <Card title=§ body=@{d} />\n  <p>w</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <Card title=§ body=\"d\" />\ny = 1\n"),
];

/// In a quoted value, a hole ends on its line.
const QUOTED: [(Entry, &str); 2] = [
    (
        Entry::Content,
        "<p title=\"§\" class=\"d\">w</p>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<p title=\"d @{e} § f\" class=\"d\">w</p>\n<i>z</i>\n",
    ),
];

/// A hole with `code` in the `§` of `text`: the input, how it's read, and whether the tree around the
/// hole is the one around `@{v}`.
fn hole_in((entry, text): (Entry, &str), code: &str) -> (String, Checked, bool) {
    let hole = format!("@{{{code}}}");
    let input = text.replace('§', &hole);
    let checked = check(entry, &input);
    let start = text.find('§').expect("a place for the hole");
    let whole = check(entry, &text.replace('§', "@{v}"));
    assert_eq!(whole.diags, [], "{text:?}");
    let same_around = around(&checked.root(), &(start..start + hole.len()))
        == around(&whole.root(), &(start..start + "@{v}".len()));
    (input, checked, same_around)
}

#[test]
fn a_closed_hole_keeps_code_that_looks_like_an_attribute() {
    let mut wrong = Vec::new();
    let mut all = 0;
    let mut assert_the_same = |place, codes: &[Written]| {
        for (tight, spaced) in codes {
            all += 1;
            let (_, meant, _) = hole_in(place, spaced);
            assert_eq!(meant.diags, [], "{spaced:?} in {place:?}");
            let (input, checked, same_around) = hole_in(place, tight);
            let same =
                same_around && without_trivia(&checked.root()) == without_trivia(&meant.root());
            if !checked.diags.is_empty() || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  {:?}",
                    checked.diags
                ));
            }
        }
    };
    for place in PLACES {
        assert_the_same(place, &ON_ONE_LINE);
        assert_the_same(place, &OVER_LINES);
    }
    for place in QUOTED {
        assert_the_same(place, &ON_ONE_LINE);
    }
    assert_none(&wrong, all);
}

/// Its errors are the code's own, and never that the hole is open: it isn't.
#[test]
fn a_closed_hole_with_refused_code_that_looks_like_an_attribute_is_still_closed() {
    let mut wrong = Vec::new();
    for place in PLACES.into_iter().chain(QUOTED) {
        for (tight, spaced) in REFUSED {
            let codes = |checked: &Checked| -> Vec<Code> {
                checked.diags.iter().map(|error| error.code).collect()
            };
            let (_, meant, _) = hole_in(place, spaced);
            let (input, checked, same_around) = hole_in(place, tight);
            let same =
                same_around && without_trivia(&checked.root()) == without_trivia(&meant.root());
            let found = codes(&checked);
            let still_closed = !found.is_empty() && !found.contains(&Code::S021);
            if found != codes(&meant) || !still_closed || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  {:?}\n  with spaces: {:?}",
                    checked.diags, meant.diags
                ));
            }
        }
    }
    assert_none(&wrong, (PLACES.len() + QUOTED.len()) * REFUSED.len());
}

/// "A `mut`, an assignment or a loop there is a syntax error, with one message" (Language
/// specification → Markup → Inserting values).
#[test]
fn an_assignment_alone_in_a_closed_hole_of_a_tag_is_the_assignments_one_error() {
    for (name, input) in [
        (
            "assignment_alone_in_an_attributes_hole",
            "<Card title=@{body=\"b\"} id=\"c\" />\n<i>z</i>\n",
        ),
        (
            "assignment_alone_in_a_hole_before_the_slash_of_its_tag",
            "<Card title=@{body=\"b\"} />\n<i>z</i>\n",
        ),
    ] {
        let expected = diag(
            Code::S031,
            at(input, "body=\"b\"", 0),
            "body=\"b\"",
            "a @{ } block holds constants and then its value, so `body=\"b\"` can't stand here. Code inside markup can't change variables",
            "Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}.",
        );
        assert_parse(name, Entry::Content, input, &[expected]);
    }
}
