//! One slip in a tag that has an attribute on each line: a `"` that's missing, or a sign too many. It's one
//! error at the slip, and every attribute below stays in the tag, since recovery leaves "everything around
//! it intact" (Compiler → 10. The front end → The parser → Recovery). A tag that really has no end takes
//! nothing of what stands below it. Tags on one line are in `strings_left_open_in_a_tag`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S021, S078, S120};

use super::braces_in_text::unmark;
use super::{quoted_value_left_open, refused_value};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// A slip with its error between `«` and `»`, what was meant, and what the error says.
type Slip = (&'static str, &'static str, fn() -> Message);

/// A slip in one of a tag's attributes.
const IN_AN_ATTRIBUTE: [Slip; 5] = [
    ("type=«\"»text", "type=\"text\"", || {
        S021::Attribute {}.into()
    }),
    ("title=@{text}«}»", "title=@{text}", || S078 {}.into()),
    (
        "on:click=@{() => { save() }}«}»",
        "on:click=@{() => { save() }}",
        || S078 {}.into(),
    ),
    ("type=\"\"text«\"»", "type=\"text\"", || S078 {}.into()),
    ("title=«What» to do?\"", "title=\"What to do?\"", || {
        S120::NoQuotes {}.into()
    }),
];

/// A slip in an element that's the value of an attribute. Its own tag ends there, and the one around it
/// goes on.
const IN_AN_ATTRIBUTES_ELEMENT: [Slip; 3] = [
    (
        "icon=@{«<»Icon name=\"star\" }",
        "icon=@{<Icon name=\"star\" />}",
        || S021::Tag {}.into(),
    ),
    (
        "icon=@{<Icon name=«\"»star />}",
        "icon=@{<Icon name=\"star\" />}",
        || S021::Attribute {}.into(),
    ),
    (
        "on:click=@{() => { shown = «<»br }}",
        "on:click=@{() => { shown = <br /> }}",
        || S021::Tag {}.into(),
    ),
];

/// Tags with `§` for the attribute that has the slip.
const TAGS: [&str; 4] = [
    "<input\n  §\n  placeholder=\"What?\"\n  disabled\n  value=@{text}\n/>",
    "<button\n  id=\"b\"\n  §\n  disabled\n>\n  Save\n</button>",
    "<Card\n  id=\"b\"\n  §\n/>",
    "<p\n  §\n  class=\"c\">text</p>",
];

/// Where a tag stands, at the `¶`: directly in a component's body, in page text, in an `@if` and in a `@for`.
const PLACES: [&str; 4] = [
    "component C() {\n  ¶\n  <i>z</i>\n}\nrecord Below { string s }\n",
    "component C() {\n  <div>\n    one\n    ¶\n    two\n  </div>\n}\nrecord Below { string s }\n",
    "component C(boolean a) {\n  <div>\n    @if (a) {\n      ¶\n    } else { <i>z</i> }\n  </div>\n}\n",
    "component C(List<Row> rows) {\n  <ul>\n    @for (Row r of rows; key r.id) {\n      ¶\n    }\n  </ul>\n}\n",
];

/// `tag` at the `¶` of `place`, each of its lines as far in as that.
fn put(place: &str, tag: &str) -> String {
    let before = place.split('¶').next().unwrap_or_default();
    let line = before.rsplit('\n').next().unwrap_or_default();
    place.replace('¶', &tag.replace('\n', &format!("\n{line}")))
}

/// What's wrong with a slip in the `§` of `text`, if anything: it isn't its one error, or the tree around it
/// isn't the one around what was meant.
fn slip_differs(text: &str, &(marked, right, says): &Slip) -> Option<String> {
    let (wrong, marks) = unmark(marked);
    let [mark] = &marks[..] else {
        panic!("one mark: {marked}")
    };
    let input = text.replace('§', &wrong);
    differs((Entry::File, text), &wrong, right, |start| {
        diag(
            says(),
            start + mark.start..start + mark.end,
            &wrong[mark.clone()],
        )
        .with_its_edit(Entry::File, &input)
    })
}

#[test]
fn a_slip_in_an_attribute_is_one_error_and_every_attribute_below_stays_in_the_tag() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for tag in TAGS {
            let text = put(place, tag);
            let slips = IN_AN_ATTRIBUTE.iter().chain(&IN_AN_ATTRIBUTES_ELEMENT);
            wrong.extend(slips.filter_map(|slip| slip_differs(&text, slip)));
        }
    }
    let slips = IN_AN_ATTRIBUTE.len() + IN_AN_ATTRIBUTES_ELEMENT.len();
    assert_none(&wrong, PLACES.len() * TAGS.len() * slips);
}

#[test]
fn the_tree_of_each_way_that_a_tag_goes_on_behind_a_slip() {
    let input = concat!(
        "component C(string text) {\n",
        "  <input\n",
        "    type=\"text\n",
        "    disabled\n",
        "    value=@{text}\n",
        "  />\n",
        "  <button\n",
        "    title=@{text}}\n",
        "    class=\"a\"\n",
        "  >Save</button>\n",
        "  <input\n",
        "    placeholder=What to do?\"\n",
        "    class=\"b\"\n",
        "  />\n",
        "}\n",
    );
    let brace = at(input, "}}", 0).end;
    let no_quotes = refused_value(input, "What", S120::NoQuotes {});
    let errors: [Diag; 3] = [
        quoted_value_left_open(input, 0),
        diag(S078 {}, brace - 1..brace, "}"),
        no_quotes.with_its_edit(Entry::File, input),
    ];
    assert_parse("slips_in_tags_over_lines", Entry::File, input, &errors);
}

/// The first line of a tag that has no end, above each of these: code, page text, another element, or the
/// `}` of what's around it. `x = 5` is never an attribute.
#[test]
fn a_tag_with_no_end_takes_nothing_of_what_stands_below_it() {
    let code = [
        "x = 5",
        "x = \"b\"",
        "x=\"b\"",
        "number n = 1",
        "string s = \"b\"",
        "save(x)",
        "if (a) {\n    save(x)\n  }",
        "<b class=\"c\">d</b>",
    ];
    let page_text = [
        "Some text here",
        "Some text = more",
        "<b class=\"c\">d</b>",
        "@if (a) { <b class=\"c\">d</b> }",
    ];
    let around = |head: &str, below: &str, tail: &str| {
        format!(
            "component C(boolean a) {{\n{head}  §\n  {below}\n{tail}}}\nrecord Below {{ string s }}\n"
        )
    };
    let in_code = code.map(|below| around("", below, "  <i>z</i>\n"));
    let in_text = page_text.map(|below| around("  <div>\n", below, "  </div>\n"));
    let at_a_brace = [
        "component C() {\n  §\n}\nrecord Below { string s }\n".to_owned(),
        "component C(boolean a) {\n  if (a) {\n    §\n  }\n  <i>z</i>\n}\n".to_owned(),
        "component C(boolean a) {\n  <p>@if (a) {\n    §\n  } else { b }</p>\n}\n".to_owned(),
    ];
    let texts: Vec<String> = in_code
        .into_iter()
        .chain(in_text)
        .chain(at_a_brace)
        .collect();
    let slip: Slip = ("<p class=«\"»a", "<p class=\"a\" />", || {
        S021::Attribute {}.into()
    });
    let wrong: Vec<String> = texts
        .iter()
        .filter_map(|text| slip_differs(text, &slip))
        .collect();
    assert_none(&wrong, texts.len());
}

/// "An error node never takes a `)`, `]` or `}` that closes a bracket open around it" (rule 2), whatever
/// stands behind it on its line.
#[test]
fn the_brace_of_a_block_closes_it_behind_a_tag_with_no_end() {
    let texts = [
        "component C(boolean a) {\n  if (a) { § } else { <b>x</b> }\n  <i>z</i>\n}\n",
        "component C(List<Row> rows) {\n  <p>@for (Row r of rows; key r.id) { § } a -> b</p>\n}\n",
        "component C(string? s) {\n  <p>@match (s) { null => § } <b>x</b></p>\n}\n",
    ];
    let slip: Slip = ("«<»p class=\"a\"", "<p class=\"a\" />", || {
        S021::Tag {}.into()
    });
    let wrong: Vec<String> = texts
        .iter()
        .filter_map(|text| slip_differs(text, &slip))
        .collect();
    assert_none(&wrong, texts.len());
}
