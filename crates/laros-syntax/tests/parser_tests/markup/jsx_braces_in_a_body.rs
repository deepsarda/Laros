//! JSX's braces outside of a tag, where a body holds code: `{children}`, `{open && <p>Open</p>}` or
//! `{tags.map(…)}` on a line of its own. "In a block that produces markup, every markup statement is shown, in
//! order" (Language specification → Markup → Markup statements), so a value stands there without them. Braces that
//! hold no map are one error (`S191`), which stands for all that's in them, and the lines around them are read as
//! usual.

use laros_diagnostics::{
    messages::{S021, S191, S201},
    words::Place,
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag, of_word};

/// Blocks that produce markup, with lines above and below.
const PLACES: [&str; 8] = [
    "component A(Markup children) {\n  §\n}\nrecord R { string s }\n",
    "component A(Markup children) {\n  <h1>x</h1>\n  §\n  <p>y</p>\n}\nrecord R { string s }\n",
    "layout A(Markup children) {\n  <h1>x</h1>\n  §\n  <p>y</p>\n}\nrecord R { string s }\n",
    "page A() {\n  §\n  <p>y</p>\n}\nrecord R { string s }\n",
    "component A(boolean late) {\n  if (late) {\n    §\n  } else {\n    <p>y</p>\n  }\n  <p>z</p>\n}\n",
    "component A(List<Todo> todos) {\n  for (Todo t of todos; key t.id) {\n    §\n  }\n  <p>z</p>\n}\n",
    "component A(string? name) {\n  match (name) {\n    null => { § }\n    string s => <p>y</p>\n  }\n  <p>z</p>\n}\n",
    "component A(boolean late) {\n  <div>@if (late) {\n    §\n  }</div>\n  <p>z</p>\n}\n",
];

/// The error over `braces`, which start at `start`. The quick fix for a name alone in them writes only the name, and
/// that changes what the code does.
fn not_needed(start: usize, braces: &str) -> Diag {
    let error = diag(S191::AroundCode {}, start..start + braces.len(), braces);
    let inside = braces[1..braces.len() - 1].trim();
    if inside.chars().all(|c| c.is_ascii_alphanumeric()) {
        error.not_safe(inside)
    } else {
        error
    }
}

#[test]
fn braces_around_code_are_one_error_in_each_block_that_shows_markup() {
    let list = "for (string tag of tags; key tag) { <li>@{tag}</li> }";
    let one_of_two = "if (open) { <p>a</p> } else { <p>b</p> }";
    let rows = [
        ("{children}", "children"),
        ("{ children }", "children"),
        ("{open && <p>Open</p>}", "if (open) { <p>Open</p> }"),
        (
            "{open && (\n      <p>Open</p>\n    )}",
            "if (open) { <p>Open</p> }",
        ),
        ("{tags.map((tag) => <li key={tag}>{tag}</li>)}", list),
        (
            "{tags.map((tag) => (\n      <li key={tag}>{tag}</li>\n    ))}",
            list,
        ),
        ("{open ? <p>a</p> : <p>b</p>}", one_of_two),
        ("{open ? (<p>a</p>) : (<p>b</p>)}", one_of_two),
        (
            "{open ? (\n      <p>a</p>\n    ) : (\n      <p>b</p>\n    )}",
            one_of_two,
        ),
        ("{ a, b }", "a"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (braces, right) in rows {
            wrong.extend(differs((Entry::File, place), braces, right, |start| {
                not_needed(start, braces)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// The braces are an error node that holds what they'd hold as a block. With no `}`, the `{` is the one mistake, and
/// the lines below it stand in the body.
#[test]
fn the_tree_of_braces_around_code_and_of_a_brace_left_open() {
    let input = concat!(
        "component A(Markup children, boolean open) {\n",
        "  {children}\n",
        "  {open && <p>Open</p>}\n",
        "  <p>a</p>\n",
        "}\n",
        "component B(Markup children) {\n",
        "  {children\n",
        "  <p>b</p>\n",
        "}\n",
        "record R { string s }\n",
    );
    let error = |braces: &str| not_needed(at(input, braces, 0).start, braces);
    let left_open = at(input, "{children\n", 0).start;
    let checked = assert_parse(
        "jsx_braces_in_a_body",
        Entry::File,
        input,
        &[
            error("{children}"),
            error("{open && <p>Open</p>}"),
            diag(S021::Brace {}, left_open..left_open + 1, "{"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::COMPONENT_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 3);
}

/// Where the braces belong: around a map that's a value or a part of one, and around a block. With or without a
/// blank in front of its `?`, `load()?(a)` in a map's key is a call of what `load` gives.
#[test]
fn a_value_alone_and_the_braces_of_maps_and_blocks_have_no_error() {
    let input = concat!(
        "component A(Markup children, string title, string? name, boolean open, string a, string b) {\n",
        "  children\n",
        "  { load() ? (a): title }.get(1) ?? \"\"\n",
        "  Map<string, string> one = { \"title\": title }\n",
        "  Map<string, string> two = { a: b }\n",
        "  Map<number, number> three = { load() ? (a): 1 }\n",
        "  Map<number, number> four = { load()?(a): 1 }\n",
        "  if (open) { a }\n",
        "  match (name) {\n",
        "    null => { children }\n",
        "    string s => {s}\n",
        "  }\n",
        "}\n",
    );
    let checked = assert_parse(
        "braces_of_maps_and_blocks_in_a_body",
        Entry::File,
        input,
        &[],
    );
    assert_eq!(
        checked.count(SyntaxKind::MAP_EXPR) + checked.count(SyntaxKind::BRACES_EXPR),
        5
    );
    assert_eq!(checked.count(SyntaxKind::TRY_EXPR), 3);
}

/// In a function a value is given back, so there the braces are most likely JavaScript's object. Three dots are
/// never code of Laros, whatever stands around them.
#[test]
fn a_name_alone_in_a_functions_braces_and_three_dots_keep_their_own_errors() {
    let input = "function Map<string, string> f(string title) {\n  return { title }\n}\n";
    let name = diag(
        S201::NameAloneInAMap { name: "title" },
        at(input, "title", 1),
        "title",
    );
    assert_errors(Entry::File, input, &[name]);
    let input = "component A(Todo a) {\n  { ...a }\n  <p>x</p>\n}\n";
    let dots = of_word("...", Place::Record, at(input, "...", 0));
    assert_errors(Entry::File, input, &[dots]);
}
