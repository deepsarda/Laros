//! Which declarations "lost a part": those with a syntax error where others read them, so in "all but the braces of a
//! function or a component" (Compiler → 10. The front end → Name resolution, `has_lost_part`).

use laros_hir::{Item, ItemName, lower_item_tree, mark_lost_parts};
use laros_syntax::parse_file;

use crate::{fp, syntax_range};

const LIB: &str = "lib/a.lr";
const STORE: &str = "ui/cart.store.lr";
const CARD: &str = "ui/card.component.lr";

/// A file, a text with a mistake, and every declaration in it with a `*` behind each that lost a part. Then what's
/// wrong in the text and what's right there. With that, none lost a part.
type Row = (&'static str, &'static str, &'static str, [&'static str; 2]);

const IN_A_HEAD: &[Row] = &[
    (
        LIB,
        "record Above { string s }\nfunction number area(number width { return width }\nfunction void below() { }\n",
        "Above, area*, below",
        ["width {", "width) {"],
    ),
    // What's missing stands right in front of the `{`, and not in the braces.
    (
        LIB,
        "function number one{ return 1 }\nfunction void below() { }\n",
        "one*, below",
        ["one{", "one(){"],
    ),
    (
        CARD,
        "component Card{ <p>a</p> }\ncomponent Below() { <Card /> }\n",
        "Card*, Below",
        ["Card{", "Card(){"],
    ),
    (
        LIB,
        "function number area(number width = ) { return width }\n",
        "area*",
        ["= )", "= 1)"],
    ),
];

/// The braces of a store hold what it declares, and those of an `impl` its functions.
const IN_BRACES_THAT_OTHERS_READ: &[Row] = &[
    (
        STORE,
        "store Cart {\n  mut number count =\n  function void add() { count += 1 }\n}\n",
        "Cart*",
        [" =\n", " = 0\n"],
    ),
    (
        LIB,
        "record A { string x }\nimpl A {\n  function string loud(string mark { return self.x }\n  function string calm() { return self.x }\n}\n",
        "A, impl A*, loud*, calm",
        ["mark {", "mark) {"],
    ),
    // Between two functions, so in neither.
    (
        LIB,
        "record A { string x }\nimpl A {\n  function string loud() { return self.x }\n  string mark\n  function string calm() { return self.x }\n}\n",
        "A, impl A*, loud, calm",
        ["  string mark\n", ""],
    ),
];

const IN_THE_BRACES_OF_A_FUNCTION: &[Row] = &[
    (
        LIB,
        "function number area(number width) {\n  number half =\n  return half\n}\nfunction void below() { }\n",
        "area, below",
        ["half =\n", "half = width / 2\n"],
    ),
    (
        CARD,
        "component Card(string title) { <p title=>@{title}</p> }\ncomponent Below() { <p>a</p> }\n",
        "Card, Below",
        ["title=>", "title=\"b\">"],
    ),
    // Behind braces in the function's own.
    (
        LIB,
        "function number area(boolean wide) {\n  if (wide) { return 2 }\n  return add(1\n}\n",
        "area",
        ["add(1", "add(1)"],
    ),
    // The `{` itself, which is never closed.
    (
        LIB,
        "function void above() { }\nfunction number area(number width) {\n  return width\n",
        "above, area",
        ["return width\n", "return width\n}\n"],
    ),
    (
        STORE,
        "store Cart {\n  mut number count = 0\n  function void add() { count += }\n}\n",
        "Cart",
        ["+= }", "+= 1 }"],
    ),
    (
        LIB,
        "record A { string x }\nimpl A {\n  function string loud() { return add(1 }\n  function string calm() { return self.x }\n}\n",
        "A, impl A, loud, calm",
        ["add(1 }", "add(1) }"],
    ),
];

/// Every declaration of `text`, those in an `impl` too, with a `*` behind each that lost a part. And whether the text
/// has a syntax error.
fn marked(path: &str, text: &str) -> (String, bool) {
    let parsed = parse_file(&fp(path), text);
    let root = parsed.syntax();
    assert_eq!(root.text(), text);
    let (mut tree, places) = lower_item_tree(&fp(path), &root);
    let errors: Vec<_> = parsed.errors().iter().map(syntax_range).collect();
    let is_wrong = !errors.is_empty();
    mark_lost_parts(&mut tree, &places, &root, errors);
    let name = |item: &Item| {
        let name = if let ItemName::Impl(of) = &item.key.name {
            format!("impl {}", of.target_type)
        } else {
            item.name.to_string()
        };
        format!("{name}{}", if item.has_lost_part { "*" } else { "" })
    };
    let names: Vec<_> = tree.all_items().map(name).collect();
    (names.join(", "), is_wrong)
}

#[track_caller]
fn assert_marks(rows: &[Row]) {
    for &(path, text, marks, [wrong, right]) in rows {
        assert_eq!(marked(path, text), (marks.to_owned(), true), "{text}");
        assert_eq!(text.matches(wrong).count(), 1, "{text}");
        let text = text.replace(wrong, right);
        assert_eq!(
            marked(path, &text),
            (marks.replace('*', ""), false),
            "{text}"
        );
    }
}

#[test]
fn a_mistake_in_a_head_loses_a_part_of_that_declaration_alone() {
    assert_marks(IN_A_HEAD);
}

#[test]
fn a_mistake_among_what_a_store_or_an_impl_declares_loses_a_part_of_it() {
    assert_marks(IN_BRACES_THAT_OTHERS_READ);
}

#[test]
fn a_mistake_in_the_braces_of_a_function_or_a_component_loses_nothing() {
    assert_marks(IN_THE_BRACES_OF_A_FUNCTION);
}
