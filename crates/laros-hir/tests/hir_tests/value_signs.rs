//! A value with JavaScript's sign, `${x}`, in a string, in page text and in an attribute's quotes: "the rest is
//! read as if an `@{` stood there" (Language specification → Lexical structure → Literals → Strings, rule 2).
//! So the body is the one of the right text, and the names in the value are used and known, or reported, as
//! they are there.

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{Attr, AttrPart, AttrPrefix, AttrValue, Expr, FileKind, Path};
use laros_syntax::parse_file;

use crate::resolve::{full, resolve_first_item};
use crate::{fp, shown_codes, syntax_range};

const PATH: &str = "components/c.component.lr";

/// Each syntax error of `input`, with where it starts.
fn errors_in(input: &str) -> Vec<(Code, usize)> {
    parse_file(&fp(PATH), input)
        .errors()
        .iter()
        .map(|error| (error.code(), syntax_range(error).start().into()))
        .collect()
}

/// Asserts that the body of `input`, which has an error, and what its names resolve to are the ones of
/// `right`, which has none.
#[track_caller]
fn assert_same_body(input: &str, right: &str) {
    let (body, names) = resolve_first_item(PATH, FileKind::Component, input, true);
    let (meant, meant_names) = resolve_first_item(PATH, FileKind::Component, right, false);
    assert_eq!(body, meant, "{input:?}");
    assert_eq!(names, meant_names, "{input:?}");
}

/// Asserts that `marked`, with a `$` at each `§`, has `S193` there and no other syntax error, and that it has
/// [the body](assert_same_body) of `right`.
#[track_caller]
fn assert_reads_as(marked: &str, right: &str) {
    let input = marked.replace('§', "$");
    let shorter = '§'.len_utf8() - "$".len();
    let signs: Vec<(Code, usize)> = marked
        .match_indices('§')
        .enumerate()
        .map(|(nth, (at, _))| (Code::S193, at - nth * shorter))
        .collect();
    assert_eq!(errors_in(&input), signs, "{input:?}");
    assert_same_body(&input, right);
}

/// A component with `value` for an attribute's value.
fn with_value(value: &str) -> String {
    format!(
        "component C(string name) {{\n  string other = \"a\"\n  <a href={value} id=\"b\">@{{other}}</a>\n}}\n"
    )
}

/// A component with `string` for a variable's value.
fn with_string(string: &str) -> String {
    format!(
        "component C(string name) {{\n  string other = \"a\"\n  string s = {string}\n  <p>@{{s}}@{{other}}</p>\n}}\n"
    )
}

/// A component with `text` on its page.
fn with_text(text: &str) -> String {
    format!(
        "component C(string name) {{\n  string other = \"a\"\n  <p>{text}</p>\n  <b>@{{other}}</b>\n}}\n"
    )
}

#[test]
fn a_value_with_the_wrong_sign_in_an_attribute_has_the_value_and_the_names_of_the_right_one() {
    for value in [
        "\"/blog/§{name}\"",
        "\"§{name}§{other}\"",
        "\"$§{name.length} $5\"",
        "\"a §{\"b @{name}\"} c\"",
        "\"a\n    §{name}\n    b\"",
        "\"§{nme}\"",
        "\"/@§{name}\"",
    ] {
        let marked = with_value(value);
        assert_reads_as(&marked, &marked.replace('§', "@"));
    }
    // Behind a `\`, that one is text: "two `\` in front of a sign write one".
    let marked = with_value("\"a\\§{name}\"");
    assert_reads_as(&marked, &marked.replace("\\§{", "\\\\@{"));
}

#[test]
fn a_value_with_the_wrong_sign_in_a_string_has_the_value_and_the_names_of_the_right_one() {
    for string in [
        "\"Hello §{name}\"",
        "\"§{name}§{other}\"",
        "\"$§{name.length} $5 {name}\"",
        "\"a §{\"b @{name}\"} c\"",
        "\"a §{\"b §{name}\"} c\"",
        "\"\"\"\n    §{name}\n      b\n    \"\"\"",
        "\"§{nme}\"",
        "\"\\\\§{name}\\@{name}\"",
    ] {
        let marked = with_string(string);
        assert_reads_as(&marked, &marked.replace('§', "@"));
    }
}

#[test]
fn a_value_with_the_wrong_sign_on_a_page_has_the_value_and_the_names_of_the_right_one() {
    for text in [
        "Hello §{name}!",
        "§{name}§{other}",
        "$§{name.length}, $5",
        "§{\"a §{name}\"}",
        "§{[name].map((string x) => <i>§{x}</i>)}",
        "§{nme}",
        "me@§{name}",
    ] {
        let marked = with_text(text);
        assert_reads_as(&marked, &marked.replace('§', "@"));
    }
    // Behind a `\`, that one is text, as between the quotes of an attribute.
    let marked = with_text("a\\§{name}");
    assert_reads_as(&marked, &marked.replace("\\§{", "\\\\@{"));
}

/// The closed hole's body, and the left open one's: what it holds is read up to the quote, or the tag. Both
/// mistakes are at its `${`, and the sign is told first.
#[test]
fn a_hole_with_the_wrong_sign_that_is_left_open_holds_its_code() {
    for (open, closed) in [
        (
            with_value("\"/blog/${name\""),
            with_value("\"/blog/@{name}\""),
        ),
        (
            with_string("\"Hello ${name\""),
            with_string("\"Hello @{name}\""),
        ),
        (with_text("Hello ${name"), with_text("Hello @{name}")),
    ] {
        let at = open.find("${").expect("the hole");
        assert_eq!(errors_in(&open), [(Code::S193, at), (Code::S021, at)]);
        assert_eq!(shown_codes(&parse_file(&fp(PATH), &open)), [Code::S193]);
        assert_same_body(&open, &closed);
    }
}

#[test]
fn the_parts_of_an_attributes_value_with_the_wrong_sign() {
    let source = "component C(string name) {\n  <a href=\"/@${name}\">c</a>\n}\n";
    let (body, names) = resolve_first_item(PATH, FileKind::Component, source, true);
    assert_eq!(full(&names), []);
    let (_, element) = body.elements.iter().next().expect("the `<a>`");
    let [
        Attr {
            prefix: AttrPrefix::Plain,
            value: AttrValue::TextWithHoles(parts),
            ..
        },
    ] = &element.attrs[..]
    else {
        panic!("one attribute with a value in its text: {element:?}")
    };
    let [AttrPart::Text(before), AttrPart::Hole(value)] = &parts[..] else {
        panic!("a value behind a text: {parts:?}")
    };
    assert_eq!(before, "/@");
    let name = Expr::Path(Path::single(Name::new("name")));
    assert_eq!(body.exprs[*value], name);
}
