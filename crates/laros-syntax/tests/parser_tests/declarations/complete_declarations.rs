//! A declaration that's complete at its line's end is never joined to the line below: "a line break
//! ends a statement when the last token on the line can end one", "a `;` may stand in its place",
//! and only a line that starts "with a token that only ever continues what came before it" goes on
//! (Language specification → Lexical structure → Statements and line breaks). A `(`, a `[`, a `{`
//! and a tag aren't such tokens, though on one line they could go on.

use laros_diagnostics::Code;

use crate::reads_as::{assert_reads_as, without_trivia};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Every kind of declaration that's complete on one line, with each token that can end it.
const COMPLETE: [&str; 40] = [
    "string a = \"x\"",
    "export string a = \"x\"",
    "string a = b",
    "string a = b.c",
    "string a = b.string",
    "string a = b()",
    "string a = b()?",
    "string a = b[0]",
    "number a = 1",
    "Duration a = 5m",
    "boolean a = true",
    "User? a = null",
    "List<string> a = []",
    "User a = User { name: \"x\" }",
    "Markup a = <p>x</p>",
    "boolean a = b is C",
    "boolean a = b is List<string>",
    "boolean a = b is number",
    "a.b()",
    "a.b = c",
    "a.b = c()?",
    "newtype Id(string)",
    "union A = B",
    "union A = B | C(string s)",
    "union A = type User",
    "union A = List<string>",
    "union A = stripe.Event",
    "record R { string s }",
    "interface I { function string a() }",
    "impl A for B { function string a() { return b } }",
    "function void f() { }",
    "expose function void f() requires Viewer { }",
    "page P() { <p>a</p> }",
    "component C() { <p>a</p> }",
    "store S { mut number n = 0 }",
    "tag Todos",
    "tag Todos(string id)",
    "session User",
    "cookie Id last",
    "metric Number count",
];

/// Lines that start a declaration or a setup statement of their own.
const NEXT: [&str; 27] = [
    "b()",
    "b.c()",
    "b = 1",
    "b.c = 1",
    "b[0] = 1",
    "string b = \"y\"",
    "List<string> b = c",
    "export string b = \"y\"",
    "@x string b = \"y\"",
    "@x\nfunction void g() { }",
    "function void g() { }",
    "union B = C",
    "record Q { string s }",
    // A declaration's word that is a name here.
    "page()",
    "store.x()",
    "type.x = 1",
    // "The clause words and `cleanup` are ordinary names anywhere else, so after a complete
    // statement a line that starts with one starts a new statement."
    "where.x()",
    "where = 1",
    "requires.x()",
    "requires()",
    "uses.x = 1",
    "reports()",
    "cleanup()",
    "cleanup.x()",
    "from.x()",
    "of()",
    "as = 1",
];

/// Chains of calls, which are setup statements too, so they're complete at their line's end.
const COMPLETE_CHAINS: [&str; 4] = ["a().b()", "a.b(c).d[0].e()", "a()()", "a\n  .b()\n  .c()"];

#[test]
fn two_complete_lines_are_two_items_of_the_file() {
    assert_two_items(&COMPLETE);
}

#[test]
fn a_chain_of_calls_and_the_line_below_are_two_items_of_the_file() {
    assert_two_items(&COMPLETE_CHAINS);
}

/// Asserts that each line of `NEXT` below each of `firsts` is an item of its own.
#[track_caller]
fn assert_two_items(firsts: &[&str]) {
    for first in firsts {
        let alone = check(Entry::File, first);
        assert_eq!(alone.diags, [], "{first:?}");
        let first_tree = without_trivia(&alone.root());
        for second in NEXT {
            let alone = check(Entry::File, second);
            assert_eq!(alone.diags, [], "{second:?}");
            // The root's own line, then the items of both.
            let mut expected = first_tree.clone();
            expected.extend_from_slice(&without_trivia(&alone.root())[1..]);
            for between in ["\n", "\r\n", "\n\n  ", " <!-- a note -->\n", "; ", ";\n"] {
                let input = format!("{first}{between}{second}\n");
                let checked = check(Entry::File, &input);
                assert_eq!(checked.diags, [], "{input:?}");
                assert_eq!(without_trivia(&checked.root()), expected, "{input:?}");
            }
        }
    }
}

/// The one error of a line that no item of a file starts with, at its first token.
fn no_item(input: &str, line: &str, token: &str) -> Diag {
    let start = at(input, line, 0).start;
    diag(
        Code::S072,
        start..start + token.len(),
        token,
        &format!(
            "a file's top level holds declarations and setup statements, so `{token}` can't stand \
             here"
        ),
        "Move it into the component or function that uses it.",
    )
}

/// Asserts that `line`, below each of `firsts`, is one error at `token`, its first, and that what's
/// above is what it is alone.
#[track_caller]
fn assert_not_joined(firsts: &[&str], line: &str, token: &str) {
    for first in firsts {
        let alone = check(Entry::File, first);
        let first_tree = without_trivia(&alone.root());
        let input = format!("{first}\n{line}\nend()\n");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [no_item(&input, line, token)], "{input:?}");
        let tree = without_trivia(&checked.root());
        assert_eq!(tree[..first_tree.len()], first_tree, "{input:?}");
        // The error node of the line, and the statement below it.
        assert_eq!(
            checked.root().children().count(),
            alone.root().children().count() + 2,
            "{input:?}"
        );
    }
}

#[test]
fn a_line_that_starts_with_a_bracket_isnt_joined_to_the_declaration_above() {
    assert_not_joined(&COMPLETE, "(below)", "(");
    assert_not_joined(&COMPLETE, "[below]", "[");
    assert_not_joined(&COMPLETE, "{ \"below\": 1 }", "{");
}

#[test]
fn a_line_that_starts_with_a_bracket_isnt_a_call_or_an_index_of_the_chain_above() {
    assert_not_joined(&COMPLETE_CHAINS, "(below)", "(");
    assert_not_joined(&COMPLETE_CHAINS, "[below]", "[");
}

/// "A `<` directly followed by a name starts a tag", so it's no type argument of a name above.
#[test]
fn a_line_that_starts_with_a_tag_isnt_joined_to_the_declaration_above() {
    assert_not_joined(&COMPLETE, "<below>x</below>", "<");
    assert_not_joined(&COMPLETE, "<Below/>", "<");
}

/// Asserts that `line`, which starts with a `-`, is the one error of a line that could subtract, and
/// that `above` and `below` are what they are without it. The fix doesn't offer the value in
/// parentheses, as it does in a body: no value stands alone here.
#[track_caller]
fn assert_could_subtract(above: &str, line: &str, below: &str) {
    let input = format!("{above}\n{line}\n{below}\n");
    let minus = above.len() + 1 + at(line, "-", 0).start;
    assert_reads_as(
        Entry::File,
        &input,
        &format!("{above}\n{below}\n"),
        &[line.trim_start()],
        &[diag(
            Code::S017,
            minus..minus + 1,
            "-",
            "this line starts with `-`, which could subtract from the line above or start a new value",
            "Put the `-` at the end of the line above.",
        )],
    );
}

/// "A line that starts with `-` after a complete statement is a syntax error", for a declaration of
/// a file as for a statement of a body.
#[test]
fn a_minus_below_a_complete_value_is_the_error_of_a_line_that_could_subtract() {
    for above in [
        "number a = b",
        "export number a = b()",
        "a.b = c",
        "number a = 1",
    ] {
        for line in ["- 1", "-c", "  - c.d()"] {
            assert_could_subtract(above, line, "end()");
            assert_could_subtract(above, line, "record Below { string s }");
        }
    }
}

/// "What separates two items of a list, like the fields of a record, is written in its production"
/// (Statements and line breaks), and it's a line break for each of these, whose items end in a
/// value.
#[test]
fn a_minus_below_an_items_value_is_the_error_of_a_line_that_could_subtract() {
    for (above, below) in [
        ("record A {\n  number a = 1", "  number b = 2\n}"),
        ("record A {\n  string b\n  number a = c()", "}"),
        (
            "collection Posts from \"x\" {\n  number a = 1",
            "  string b\n}",
        ),
        ("config {\n  port: 1", "  size: 2\n}"),
        ("config {\n  cookies {\n    age: 1", "    size: 2\n  }\n}"),
        (
            "config {\n  env {\n    number a = 1",
            "    string b\n  }\n}",
        ),
        (
            "config {\n  env {\n    public number a = b",
            "  }\n  port: 1\n}",
        ),
        ("store S {\n  mut number a = 1", "  mut number b = 2\n}"),
        ("store S {\n  number a = b", "  function void f() { }\n}"),
    ] {
        for line in ["  - 1", "  -c", "    - c.d()"] {
            assert_could_subtract(above, line, below);
        }
    }
}

#[test]
fn an_exported_constant_above_lines_that_could_go_on_with_it() {
    let input = concat!(
        "export string a = \"x\"\n",
        "b.c()\n",
        "export string d = \"x\"\n",
        "(e)\n",
        "export string f = g\n",
        "[h]\n",
        "union Size = Small\n",
        "requires.load()\n",
        "tag Todos\n",
        "(string id)\n",
        "record Below { string s }\n",
    );
    assert_parse(
        "complete_declarations_above_lines_that_could_go_on",
        Entry::File,
        input,
        &[
            no_item(input, "(e)", "("),
            no_item(input, "[h]", "["),
            no_item(input, "(string id)", "("),
        ],
    );
}
