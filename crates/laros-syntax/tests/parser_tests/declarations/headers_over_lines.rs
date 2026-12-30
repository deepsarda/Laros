//! A declaration's header over several lines: a clause word after a parameter list and "a body's
//! `{`" can start a line, inside `( )` "a line break never ends a statement", and the headers of
//! declarations "whose grammar rule goes on with a body in braces" are "complete only with their
//! body, so a `{` after one of them is that body, on any line" (Language specification → Lexical
//! structure → Statements and line breaks, rules 2 and 3). The parser tests these rules "only where
//! the grammar would let the statement end" (Compiler → 10. The front end → The parser → Where a
//! statement ends), which is nowhere inside a header.

use crate::reads_as::assert_goes_on;
use crate::{Entry, assert_parse};

#[test]
fn the_brace_of_every_declaration_with_a_body_may_start_a_line() {
    for (header, body) in [
        ("function void f()", "{ a() }"),
        ("export function List<string> f()", "{ return a }"),
        ("expose function void f() requires Viewer", "{ a() }"),
        ("function T f<T>(T x) where T is Comparable", "{ return x }"),
        ("function void f() reports NotFound", "{ a() }"),
        ("expose function void f() uses Db, Clock", "{ a() }"),
        ("expose function void f() uses Viewer?", "{ a() }"),
        ("page P()", "{ <p>a</p> }"),
        ("page P(string id) requires Viewer", "{ <p>a</p> }"),
        ("layout L(Markup children)", "{ <p>a</p> }"),
        ("component C()", "{ <p>a</p> }"),
        ("component C<T>(List<T> rows)", "{ <p>a</p> }"),
        ("store S", "{ mut number n = 0 }"),
        ("record R", "{ string s; number n }"),
        ("record R<T>", "{ T value }"),
        ("interface I", "{ function string a() }"),
        ("impl A", "{ function string a() { return b } }"),
        ("impl A for B", "{ function string a() { return b } }"),
        ("impl A for B", "{ }"),
        ("collection Posts from \"posts/*.md\"", "{ string title }"),
        ("tokens", "{ color { ink: \"#111\" } }"),
        ("theme Dark", "{ color { ink: \"#eee\" } }"),
        ("config", "{ name: \"shop\" }"),
        ("test \"adds\"", "{ assert a }"),
    ] {
        assert_goes_on(Entry::File, header, body);
    }
}

#[test]
fn each_clause_may_start_a_line_and_so_may_what_follows_its_word_or_a_comma() {
    let with_requires = [
        ("", "requires Viewer { }"),
        ("", "uses Db requires Viewer { }"),
        ("requires", "Viewer { }"),
        ("requires Viewer", "uses Db { }"),
        ("requires Viewer,", "Admin { }"),
        ("requires Viewer", ", Admin { }"),
        ("requires stripe.Viewer uses", "Db { }"),
    ];
    let with_uses = [
        ("", "uses Db { }"),
        ("uses", "Db { }"),
        ("uses Viewer?", "{ }"),
        ("uses Db,", "Viewer? { }"),
        ("uses Db", ", Viewer? { }"),
    ];
    for (header, clauses) in [
        ("expose function T f<T>(T x)", &with_requires[..]),
        ("page P(string id)", &with_requires),
        ("layout L(Markup children)", &with_requires),
        // It has no `requires`.
        ("component C()", &[]),
    ] {
        for (first, second) in clauses.iter().chain(&with_uses) {
            assert_goes_on(Entry::File, format!("{header} {first}").trim_end(), second);
        }
    }
    let function = "expose function T f<T, U>(T x)";
    for (first, second) in [
        ("", "where T is Comparable { }"),
        ("", "reports NotFound { }"),
        ("where", "T is Comparable { }"),
        ("where T", "is Comparable { }"),
        ("where T is", "Comparable { }"),
        ("where T is Comparable,", "U is Comparable { }"),
        ("where T is Comparable", "requires Viewer { }"),
        ("reports", "NotFound { }"),
        ("reports List<NotFound>", "uses Db { }"),
    ] {
        assert_goes_on(
            Entry::File,
            format!("{function} {first}").trim_end(),
            second,
        );
    }
}

#[test]
fn a_parameter_list_may_break_anywhere() {
    for (start, body) in [
        ("function void f", "{ }"),
        ("page P", "{ }"),
        ("layout L", "{ }"),
        ("component C<T>", "{ }"),
        ("union A = B", ""),
        ("tag T", ""),
    ] {
        for (first, second) in [
            ("(", "string a, List<string> b)"),
            ("(string", "a)"),
            ("(string a", ", List<string> b)"),
            ("(string a,", "List<string> b)"),
            ("(string a, List<string> b", ")"),
            ("(string a, List<string> b,", ")"),
        ] {
            assert_goes_on(
                Entry::File,
                &format!("{start}{first}"),
                format!("{second} {body}").trim_end(),
            );
        }
    }
    for (first, second) in [
        ("function void f(string a =", "\"x\") { }"),
        ("function void f(string a", "= \"x\") { }"),
        ("function void f(number a = b", "- 1) { }"),
        ("component C(number compare(", "T a, T b)) { }"),
        ("union A = B(@owner", "UserId id)"),
    ] {
        assert_goes_on(Entry::File, first, second);
    }
}

/// `ImplDecl = "impl" [ TypeName "for" ] TypeName "{" … "}"`, and the other headers before their
/// parameters or their braces. No declaration ends at any of these breaks.
#[test]
fn a_header_may_break_between_any_two_of_its_words() {
    for (first, second) in [
        ("impl", "A for B { }"),
        ("impl A", "for B { }"),
        ("impl A for", "B { }"),
        ("impl", "A { }"),
        ("page", "P() { }"),
        ("page P", "() { }"),
        ("layout", "L() { }"),
        ("component", "C<T>() { }"),
        ("component C<T>", "() { }"),
        ("store", "S { }"),
        ("record", "R { }"),
        ("interface", "I { }"),
        ("function", "void f() { }"),
        ("function void", "f() { }"),
        ("function string", "f() { }"),
        ("function List<string>", "f() { }"),
        ("function void f", "() { }"),
        ("export", "function void f() { }"),
        ("expose", "function void f() { }"),
        ("newtype", "Id(string)"),
        ("newtype Id", "(string)"),
        ("newtype Id(", "string)"),
        ("newtype Id(string", ")"),
        ("theme", "Dark { }"),
        ("test", "\"adds\" { }"),
        ("collection", "Posts from \"x\" { }"),
        ("collection Posts", "from \"x\" { }"),
        ("collection Posts from", "\"x\" { }"),
        ("import", "{ a } from \"b\""),
        ("import {", "a } from \"b\""),
        ("import { a", "} from \"b\""),
        ("import { a,", "b as c } from \"b\""),
        ("import { a }", "from \"b\""),
        ("import { a } from", "\"b\""),
        ("import a from", "\"b\""),
    ] {
        assert_goes_on(Entry::File, first, second);
    }
}

#[test]
fn headers_with_each_part_on_a_line_of_its_own() {
    assert_parse(
        "headers_over_lines",
        Entry::File,
        concat!(
            "page Todos()\n",
            "  requires Viewer\n",
            "{\n",
            "  <h1>Todos</h1>\n",
            "}\n",
            "expose function List<T> largest<\n",
            "  T,\n",
            "  U,\n",
            ">(\n",
            "  List<T> items,\n",
            "  number count = 10,\n",
            ")\n",
            "  where T is Comparable,\n",
            "    U is Comparable\n",
            "  requires Viewer,\n",
            "    Admin\n",
            "  uses Db?\n",
            "  reports NotFound\n",
            "{\n",
            "  return items\n",
            "}\n",
            "layout Main(\n",
            "  Markup children\n",
            ") {\n",
            "  <p>x</p>\n",
            "}\n",
            "component Table<T>(\n",
            "  List<T> rows,\n",
            "\n",
            "  <!-- which of two rows is first -->\n",
            "  number compare(T a, T b),\n",
            ")   <!-- no clause -->\n",
            "\n",
            "{\n",
            "  <p>x</p>\n",
            "}\n",
            "store Cart\n",
            "{\n",
            "  mut number count = 0\n",
            "}\n",
            "record Below { string s }\n",
        ),
        &[],
    );
}

#[test]
fn braces_of_types_and_of_other_declarations_on_the_next_line() {
    assert_parse(
        "braces_of_declarations_on_the_next_line",
        Entry::File,
        concat!(
            "record Page<T>\n",
            "{\n",
            "  List<T> items\n",
            "  string? next\n",
            "}\n",
            "interface Named\n",
            "{\n",
            "  function string name()\n",
            "}\n",
            "impl Named for\n",
            "  User\n",
            "{\n",
            "  function string name()\n",
            "    reports NotFound\n",
            "  {\n",
            "    return self.first\n",
            "  }\n",
            "}\n",
            "collection Posts from \"posts/*.md\"\n",
            "{\n",
            "  string title\n",
            "}\n",
            "tokens\n",
            "{\n",
            "  color\n",
            "  {\n",
            "    ink: \"#111\"\n",
            "  }\n",
            "}\n",
            "test \"adds\"\n",
            "{\n",
            "  assert a\n",
            "}\n",
            "record Below { string s }\n",
        ),
        &[],
    );
}
