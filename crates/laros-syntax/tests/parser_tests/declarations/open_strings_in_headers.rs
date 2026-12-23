//! A string left open in a declaration's header. It ends at its line (Language specification →
//! Lexical structure → Literals → Strings, rule 5), with what it swallowed there, the `{` of the
//! body too: "What a broken string swallowed ends at that line too, with no error of its own"
//! (Compiler → 10. The front end → The parser → Recovery, rule 3). So the body on the lines below is
//! still the declaration's, and the declaration after it starts afresh.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The string's own error, at the `nth` `"` of the input.
fn left_open(input: &str, nth: usize) -> Diag {
    diag(
        Code::S007,
        at(input, "\"", nth),
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    )
}

/// A string may stand here, so it's the one mistake.
#[test]
fn a_tests_name_or_a_collections_path_left_open_is_one_error_and_keeps_the_body() {
    let input = concat!(
        "test \"adds {\n",
        "  assert 1 == 1\n",
        "}\n",
        "test \"adds (x) {\n",
        "  function void h() { }\n",
        "  h()\n",
        "}\n",
        "test \"adds\n",
        "{\n",
        "  assert 1 == 1\n",
        "}\n",
        "collection Post from \"c/*.md {\n",
        "  string a\n",
        "}\n",
        "collection Page from \"c/(x).md) {\n",
        "  string a\n",
        "}\n",
        "test \"adds { assert 1 == 1 }\n",
        "function void ok() { }\n",
    );
    let checked = assert_parse(
        "names_and_paths_left_open",
        Entry::File,
        input,
        &[0, 1, 2, 3, 4, 5].map(|nth| left_open(input, nth)),
    );
    assert_eq!(checked.count(SyntaxKind::TEST_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::COLLECTION_DECL), 2);
}

#[test]
fn a_default_value_left_open_is_one_error_and_keeps_the_body() {
    let input = concat!(
        "function void f(string a = \"x) {\n",
        "  log.info(a)\n",
        "}\n",
        "component C(string a = \"x) {\n",
        "  <p>@{a}</p>\n",
        "}\n",
        "function void g(string a = \"x) {\n",
        "log.info(a)\n",
        "}\n",
        "record A {\n",
        "  string a = \"x\n",
        "  string b\n",
        "}\n",
        "tokens { color {\n",
        "  a: \"x\n",
        "  b: 4px\n",
        "} }\n",
        "function void ok() { }\n",
    );
    let checked = assert_parse(
        "default_values_left_open",
        Entry::File,
        input,
        &[0, 1, 2, 3, 4].map(|nth| left_open(input, nth)),
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 3);
}

#[test]
fn an_import_path_left_open_is_one_error_and_the_next_line_is_read_as_usual() {
    let input = "import { a } from \"./b\nimport { c } from \"./d\"\nfunction void ok() { }\n";
    let checked = assert_parse(
        "import_path_left_open",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::IMPORT_DECL), 2);
}

/// The name's error is its own mistake.
#[test]
fn a_missing_name_and_a_default_value_left_open_are_two_errors() {
    let input = "component (string a = \"x) {\n  <p>@{a}</p>\n}\nfunction void ok() { }\n";
    assert_parse(
        "nameless_component_with_a_default_value_left_open",
        Entry::File,
        input,
        &[
            diag(
                Code::S020,
                at(input, "(", 0),
                "(",
                "expected a name, found `(`",
                "Add a name here.",
            ),
            left_open(input, 0),
        ],
    );
}

/// Each header up to the place where a string can't stand, and a line its body may hold.
const HEADERS: [(&str, &str); 25] = [
    ("function ", "a()"),
    ("function void ", "a()"),
    ("function void f ", "a()"),
    ("function void f(", "a()"),
    ("function void f(number n, ", "a()"),
    ("function void f() ", "a()"),
    ("component ", "<p>a</p>"),
    ("component C ", "<p>a</p>"),
    ("component C(", "<p>a</p>"),
    ("component C() ", "<p>a</p>"),
    ("page ", "<p>a</p>"),
    ("page P() ", "<p>a</p>"),
    ("layout ", "<p>a</p>"),
    ("store ", "number n = 1"),
    ("store S ", "number n = 1"),
    ("record ", "string a"),
    ("record A ", "string a"),
    ("interface ", "function void h()"),
    ("interface N ", "function void h()"),
    ("impl ", "function void h() { }"),
    ("impl A ", "function void h() { }"),
    ("collection P ", "string a"),
    ("config ", "a: 1"),
    ("tokens ", "color { a: 4px }"),
    ("theme ", "color { a: 4px }"),
];

/// Asserts that the string of `input` is its one error, and that the declaration it's in ends with
/// `body`, above the whole record `Below`.
#[track_caller]
fn assert_one_error_above_a_whole_record(input: &str, body: &str) {
    let checked = check(Entry::File, input);
    assert_eq!(checked.diags, [left_open(input, 0)], "{input}");
    let items: Vec<String> = checked
        .root()
        .children()
        .map(|node| node.text().to_string())
        .collect();
    assert_eq!(items.len(), 2, "{items:#?}");
    assert!(items[0].ends_with(body), "{items:#?}");
    assert_eq!(items[1], "record Below { string b }");
}

/// What the header needs in the string's place, a name or its `{`, may be what the string
/// swallowed, so it's no second error.
#[test]
fn a_string_left_open_where_a_header_needs_something_else_is_one_error() {
    for (header, line) in HEADERS {
        let in_parentheses = header.ends_with('(') || header.ends_with(", ");
        // Inside the parentheses, the string closes them before its `{`.
        let strings: &[&str] = if in_parentheses {
            &["\"x) {"]
        } else {
            &["\"x) {", "\"{"]
        };
        for string in strings {
            let input = format!("{header}{string}\n  {line}\n}}\nrecord Below {{ string b }}\n");
            assert_one_error_above_a_whole_record(&input, &format!("{line}\n}}"));
        }
    }
}

/// On the line below, as far as the header is complete without it.
#[test]
fn a_string_left_open_on_the_line_below_a_header_is_the_headers() {
    for (header, line) in HEADERS {
        if header.contains('(') {
            // Inside the parentheses, and after a function's, the string is on a line of its own.
            continue;
        }
        let input = format!(
            "{}\n  \"x) {{\n  {line}\n}}\nrecord Below {{ string b }}\n",
            header.trim_end()
        );
        assert_one_error_above_a_whole_record(&input, &format!("{line}\n}}"));
    }
}

/// A declaration with no body ends at the string's line.
#[test]
fn a_string_left_open_in_a_declaration_of_one_line_is_one_error() {
    for header in [
        "tag ",
        "tag T(",
        "tag T(string ",
        "tag T(string a ",
        "tag T(string a, ",
        "newtype ",
        "newtype Id",
        "newtype Id(",
        "newtype Id(string",
        "union ",
        "union U ",
        "union U = ",
        "union U = A | ",
        "union U = A(",
        "union U = A(number ",
        "session ",
        "cookie ",
        "cookie string ",
        "metric ",
        "metric Counter ",
        "metric Counter<",
        "number ",
    ] {
        for string in ["\"x", "\"x)", "\""] {
            let input = format!("{header}{string}\nrecord Below {{ string b }}\n");
            assert_one_error_above_a_whole_record(&input, string);
        }
    }
}

/// `List<` at a line's start opens type arguments, and the string among them has its error there
/// as anywhere.
#[test]
fn a_string_left_open_among_the_first_type_arguments_of_a_line_is_one_error() {
    for line in [
        "List<\"x",
        "Map<string, \"x",
        "List<\"x> a = b",
        "List<List<\"x",
    ] {
        let input = format!("{line}\nrecord Below {{ string b }}\n");
        assert_one_error_above_a_whole_record(&input, line);
        let input = format!("{line}\nb()\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [left_open(&input, 0)], "{input}");
    }
}

#[test]
fn the_trees_of_headers_with_a_string_left_open_keep_every_body() {
    let input = concat!(
        "function void f(\"x) {\n",
        "  log.info(a)\n",
        "}\n",
        "component \"C {\n",
        "  <p>a</p>\n",
        "}\n",
        "record A \"x) {\n",
        "  string a\n",
        "}\n",
        "function void g(r\"x) {\n",
        "  log.info(a)\n",
        "}\n",
        "tag \"x\n",
        "tag T(string \"x)\n",
        "newtype Id(\"x)\n",
        "union U = A | \"x\n",
        "session \"x\n",
        "cookie string \"x\n",
        "metric \"x\n",
        "function void ok() { }\n",
    );
    assert_parse(
        "headers_with_a_string_left_open",
        Entry::File,
        input,
        &(0..11).map(|nth| left_open(input, nth)).collect::<Vec<_>>(),
    );
}

/// The header above the string is complete, and the string swallowed the body's `{`, so the
/// function has its body: the lines below, up to their `}`.
#[test]
fn a_string_left_open_below_a_complete_functions_header_is_one_error_and_the_body_stays() {
    let input = "function void f()\n  \"x) {\n  a()\n}\nrecord Below { string b }\n";
    let checked = assert_parse(
        "string_left_open_below_a_functions_header",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
    assert_eq!(checked.root().children().count(), 2);
}

/// The string swallowed the lambda's `{`, so the lines below, up to their `}`, are its body, and the
/// field after them is the record's.
#[test]
fn a_field_left_open_before_a_lambdas_body_is_one_error_and_the_next_field_stays() {
    let input = concat!(
        "record Q {\n",
        "  string a = \"a, () => {\n",
        "    b()\n",
        "  }\n",
        "  string c\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "field_left_open_before_a_lambdas_body",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::FIELD_DECL), 3);
}

/// The string swallowed the loop's name, its list and its `{`, so the lines below are its body, and
/// the statement after them is the function's.
#[test]
fn a_loops_type_with_a_string_left_open_is_one_error_and_the_loop_keeps_its_body() {
    let input = concat!(
        "function void f() {\n",
        "  for (List<\"x> a of xs) {\n",
        "    b()\n",
        "  }\n",
        "  c()\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "string_left_open_in_a_loops_type",
        Entry::File,
        input,
        &[left_open(input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
