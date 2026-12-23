//! A declaration with its name left out (Language specification → Declarations: each kind's
//! production has an `identifier` after its first word).
//!
//! The word is a keyword only before a name (Lexical structure → Keywords → Contextual
//! keywords), so without one it could be a use of a name of yours. What follows tells the two
//! apart: a parameter, a body or a union's members make it a declaration, with one error where the
//! name goes, and everything after it is read as usual. `component(x)` is still a call.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The one error of a missing name: at `found`, the token that stands where the name goes, the
/// `nth` of its kind in the input.
fn no_name(input: &str, found: &str, nth: usize) -> Diag {
    let message = format!("expected a name, found `{found}`");
    diag(
        Code::S020,
        at(input, found, nth),
        found,
        &message,
        "Add a name here.",
    )
}

/// The same error, at the token right after `before`.
fn no_name_after(input: &str, before: &str, nth: usize) -> Diag {
    let start = at(input, before, nth).end;
    let found = &input[start..=start];
    let nth = input[..start].matches(found).count();
    no_name(input, found, nth)
}

#[test]
fn a_component_page_layout_or_function_with_no_name_keeps_its_parameters_and_its_body() {
    let input = concat!(
        "component (string title) { <p>@{title}</p> }\n",
        "page () { <p>a</p> }\n",
        "layout (Markup children) { <main>@{children}</main> }\n",
        "function void (string a) { log.info(a) }\n",
        "function List<string> () { return [] }\n",
        "component Ok(string title) { <p>@{title}</p> }\n",
    );
    let checked = assert_parse(
        "nameless_declarations_with_parameters",
        Entry::File,
        input,
        &[
            no_name_after(input, "component ", 0),
            no_name_after(input, "page ", 0),
            no_name_after(input, "layout ", 0),
            no_name_after(input, "void ", 0),
            no_name_after(input, "List<string> ", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::BLOCK), 6);
}

#[test]
fn a_declaration_with_braces_and_no_name_keeps_its_members() {
    let input = concat!(
        "store { mut number n = 0 }\n",
        "record { string a }\n",
        "interface { function void f() }\n",
        "theme { color { ink: \"#111\" } }\n",
        "component { <p>a</p> }\n",
        "record Ok { string a }\n",
    );
    assert_parse(
        "nameless_declarations_with_braces",
        Entry::File,
        input,
        &[
            no_name_after(input, "store ", 0),
            no_name_after(input, "record ", 0),
            no_name_after(input, "interface ", 0),
            no_name_after(input, "theme ", 0),
            no_name_after(input, "component ", 0),
        ],
    );
}

#[test]
fn a_union_or_a_tag_with_no_name_keeps_its_cases_and_its_parameters() {
    let input = concat!(
        "union = Circle(number radius) | Rect\n",
        "union = | A | B\n",
        "union = type User | Guest\n",
        "tag (string id)\n",
        "tag (@owner UserId owner)\n",
        "union Ok = A | B\n",
        "tag Fine(string id)\n",
    );
    assert_parse(
        "nameless_unions_and_tags",
        Entry::File,
        input,
        &[
            no_name_after(input, "union ", 0),
            no_name_after(input, "union ", 1),
            no_name_after(input, "union ", 2),
            no_name_after(input, "tag ", 0),
            no_name_after(input, "tag ", 1),
        ],
    );
}

#[test]
fn a_missing_name_is_one_error_after_export_or_an_attribute_and_before_a_clause() {
    let input = concat!(
        "export component (string title) { <p>a</p> }\n",
        "@title(\"a\") page (string a) { <p>a</p> }\n",
        "expose function void (string a) requires Viewer { }\n",
        "component () uses Theme { <p>a</p> }\n",
        "component <T>(T a) { <p>a</p> }\n",
        "component <!-- no name --> (string a) { <p>a</p> }\n",
        "export component Ok() uses Theme { <p>a</p> }\n",
    );
    assert_parse(
        "nameless_declarations_with_other_parts",
        Entry::File,
        input,
        &[
            no_name_after(input, "component ", 0),
            no_name_after(input, "page ", 0),
            no_name_after(input, "void ", 0),
            no_name_after(input, "component ", 1),
            no_name_after(input, "component ", 2),
            no_name_after(input, "<!-- no name --> ", 0),
        ],
    );
}

/// A clause may stand on lines of its own, and still shows that the word starts a declaration.
#[test]
fn a_component_with_no_name_and_its_clause_over_lines_is_one_error() {
    let input = concat!(
        "component () requires\n",
        "  Viewer { <p>a</p> }\n",
        "component ()\n",
        "  requires Viewer { <p>b</p> }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "nameless_components_with_a_clause_over_lines",
        Entry::File,
        input,
        &[
            no_name_after(input, "component ", 0),
            no_name_after(input, "component ", 1),
        ],
    );
}

/// `CollectionDecl = "collection" identifier "from" string_lit …`: a `from` with the path right
/// after it isn't the name.
#[test]
fn a_collection_with_no_name_is_one_error_at_its_from_and_keeps_its_path_and_its_fields() {
    let input = concat!(
        "collection from \"content/*.md\" { string title }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "a_collection_with_no_name",
        Entry::File,
        input,
        &[no_name(input, "from", 0)],
    );
}

#[test]
fn a_function_with_no_name_in_a_body_an_interface_or_an_impl_is_one_error() {
    let input = concat!(
        "function void f() {\n",
        "  function void (string a) { log.info(a) }\n",
        "  save()\n",
        "}\n",
        "interface N {\n",
        "  function void (string a)\n",
        "  function void ok()\n",
        "}\n",
        "impl N for R {\n",
        "  function void (string a) { }\n",
        "  function void ok() { }\n",
        "}\n",
    );
    assert_parse(
        "nameless_functions_inside_declarations",
        Entry::File,
        input,
        &[
            no_name_after(input, "function void ", 1),
            no_name_after(input, "function void ", 2),
            no_name_after(input, "function void ", 4),
        ],
    );
}

/// The parameters have mistakes of their own, and each is reported where it stands.
#[test]
fn a_nameless_component_written_as_in_react_has_the_errors_of_its_parameters_too() {
    let input = concat!(
        "component ({ title, size = 1 }) { <p>a</p> }\n",
        "component (label: string) { <p>a</p> }\n",
        "component (name) { <p>a</p> }\n",
    );
    assert_parse(
        "nameless_components_as_in_react",
        Entry::File,
        input,
        &[
            no_name_after(input, "component ", 0),
            diag(
                Code::S108,
                at(input, "{ title, size = 1 }", 0),
                "{ title, size = 1 }",
                "`{ title, size = 1 }` can't stand in for a parameter, which is a type and a name",
                "Write a type and a name, like `Point point`, and read its fields in the body, \
                 like `point.x`.",
            ),
            no_name_after(input, "component ", 1),
            diag(
                Code::S104,
                at(input, "label: string", 0),
                "label: string",
                "`label: string` is in TypeScript's order: in Laros the type comes first",
                "Write `string label`.",
            ),
            no_name_after(input, "component ", 2),
            diag(
                Code::S103,
                at(input, "name", 0),
                "name",
                "`name` has no type",
                "Write it before the name, like `string name`.",
            ),
        ],
    );
}

/// "The grammar takes any `Target` with `=`, a call or a chain of calls at the top level" (Compiler →
/// 10. The front end → The parser → Where the grammar alone can't choose), and no word that starts a
/// declaration is reserved, so a package's import may have any of these names.
#[test]
fn a_call_or_a_setting_of_a_name_that_is_a_declarations_word_is_a_setup_statement() {
    let input = concat!(
        "import { component, page, store, tag, union, record, theme } from \"pkg\"\n",
        "component(x)\n",
        "component(title: \"a\")\n",
        "component((number a) => a)\n",
        "page()\n",
        "page(1)\n",
        "store(\"a\", key: 1)\n",
        "tag(string)\n",
        "union = Circle\n",
        "record({ \"a\": 1 })\n",
        "theme.dark = true\n",
        "page()\n",
        "function void f() { }\n",
    );
    let checked = assert_parse("declaration_words_called_or_set", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::SETUP_STMT), 11);
}
