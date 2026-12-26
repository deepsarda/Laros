//! A union that breaks off where a member goes, `union Z =` or `union Z = A |`, above another
//! declaration (`UnionDecl = "union" type_identifier [ TypeParams ] "=" [ "|" ] UnionMember {
//! "|" UnionMember }`, Language specification → Types → Unions). "A value missing at a line's end
//! is one error there … when the next line starts a declaration or a statement" (Compiler → 10.
//! The front end → The parser → Recovery, item 3), and so is a member: the word below is never
//! one, though each word that starts a declaration may be a name. "A declaration below an
//! unfinished one is kept whole, with its attributes" (the same item), below a union as below a
//! `newtype` or an `import`.

use laros_diagnostics::{NoteId, messages::S065};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, check, diag, one_error_on};

/// Declarations with attributes, on their own line and on one above.
const WITH_ATTRIBUTES: [&str; 5] = [
    "@public expose function void f() { }",
    "@public\nexpose function void f() { }",
    "@title(\"a\") page P() { <p>a</p> }",
    "@masked\n@sealed\nrecord R { string s }",
    "@named(\"n\") export union U = A | B",
];

/// The two ways a union breaks off where a member goes, on the line above.
const UNIONS: [&str; 2] = ["union Z =", "union Z = A |"];

/// Every node and every token under `node`, trivia too, with its text.
fn whole(node: &SyntaxNode) -> Vec<(SyntaxKind, String)> {
    node.descendants_with_tokens()
        .map(|element| match element.as_token() {
            Some(token) => (token.kind(), token.text().to_owned()),
            None => (element.kind(), String::new()),
        })
        .collect()
}

/// Asserts that a union with no member above `below` is one error, at the union's end, and that both are
/// kept as [`assert_both_kept`] says.
#[track_caller]
fn assert_kept_whole(below: &str) {
    for union in UNIONS {
        let input = format!("{union}\n{below}\n");
        let expected = one_error_on(1, Entry::File, &input);
        assert_both_kept(union, SyntaxKind::UNION_DECL, below, expected);
    }
}

/// Asserts that the line `unfinished` above `below` has the one error `expected`, that it's a `kind`
/// that ends where it breaks off, and that `below` is read as it is in a file of its own.
#[track_caller]
fn assert_both_kept(unfinished: &str, kind: SyntaxKind, below: &str, expected: Diag) {
    let alone = check(Entry::File, &format!("{below}\n"));
    assert_eq!(alone.diags, [], "diagnostics for {below:?}");
    let alone: Vec<SyntaxNode> = alone.root().children().collect();
    assert_eq!(alone.len(), 1, "{below:?}");
    let input = format!("{unfinished}\n{below}\n");
    let checked = check(Entry::File, &input);
    assert_eq!(checked.diags, [expected], "{input:?}");
    let items: Vec<SyntaxNode> = checked.root().children().collect();
    assert_eq!(items.len(), 2, "{input:?}");
    assert_eq!(items[0].kind(), kind, "{input:?}");
    assert_eq!(items[0].text().to_string(), unfinished);
    assert_eq!(whole(&items[1]), whole(&alone[0]), "{input:?}");
}

#[test]
fn a_union_with_no_member_above_any_declaration_is_one_error_and_the_declaration_is_whole() {
    for below in [
        "function void f() { }",
        "record R { string s }",
        "union U = A | B",
        "newtype Id(string)",
        "interface I { function void f() }",
        "impl R { function void f() { } }",
        "impl I for R { }",
        "impl number { }",
        "component C() { <p>a</p> }",
        "page P() { <p>a</p> }",
        "layout L(Markup children) { <main>@{children}</main> }",
        "store S { mut number n = 1 }",
        "tag T(string a)",
        "session User",
        "cookie string seen",
        "collection P from \"x/*.md\" { string a }",
        "tokens { color { a: 4px } }",
        "theme Dark { color { a: 4px } }",
        "config { }",
        "metric Counter hits",
        "test \"x\" { }",
        "export record R { string s }",
        "expose function void f() { }",
    ] {
        assert_kept_whole(below);
    }
}

/// Its type could be a member: `string` and `List<string>` are types, `User` is a new case, and
/// `stripe.Event` names a package's type. The name after it makes it a declaration.
#[test]
fn a_union_with_no_member_above_a_constant_is_one_error_and_the_constant_is_whole() {
    for below in [
        "number n = 1",
        "string? s = null",
        "List<string> l = []",
        "User u = first()",
        "stripe.Event e = first()",
        "(number) => void f = g",
        "export string s = \"\"",
    ] {
        assert_kept_whole(below);
    }
}

#[test]
fn a_union_with_no_member_above_a_setup_statement_is_one_error_and_the_statement_is_whole() {
    for below in ["page.title = \"x\"", "chart.register(a)"] {
        assert_kept_whole(below);
    }
}

/// `UnionMember = { Attribute } ( … )`, so an attribute may start a member. Above a declaration it's
/// the declaration's, and an exposed function that lost its `@public` would get a second error: it
/// `requires` a provider "or it says `@public`. Writing neither is a compile error" (Effects and
/// contexts → Clauses → requires, rule 1).
#[test]
fn a_union_with_no_member_leaves_the_declaration_below_its_attributes() {
    for below in WITH_ATTRIBUTES {
        assert_kept_whole(below);
    }
}

/// None of these takes an attribute where it breaks off.
#[test]
fn a_newtype_an_import_or_a_union_with_no_equals_sign_leaves_the_declaration_below_its_attributes()
{
    for (unfinished, kind) in [
        ("newtype Id", SyntaxKind::NEWTYPE_DECL),
        ("import", SyntaxKind::IMPORT_DECL),
        ("union Z", SyntaxKind::UNION_DECL),
    ] {
        for below in WITH_ATTRIBUTES {
            let expected = one_error_on(1, Entry::File, &format!("{unfinished}\n{below}\n"));
            assert_both_kept(unfinished, kind, below, expected);
        }
    }
}

/// A line that starts no declaration goes on with the union, and may hold any of the words.
#[test]
fn a_member_on_the_line_below_is_the_unions() {
    let input = concat!(
        "union A =\n",
        "  Small | Large\n",
        "union B = Small |\n",
        "  @status(402) Large(number n) |\n",
        "  List<string> |\n",
        "  page.Kind\n",
        "record R { string s }\n",
    );
    let checked = assert_parse("unions_that_go_on_below", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::UNION_MEMBER), 6);
}

#[test]
fn unions_with_no_member_keep_every_part_they_have() {
    let input = concat!(
        "union Z =\n",
        "record R { string s }\n",
        "union Y = A(number n) |\n",
        "impl number { }\n",
        "union X = |\n",
        "number n = 1\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S065::Value {
                    sign: "=",
                    what: NoteId::MissingCase,
                },
                behind(input, "=", 0),
                "",
            ),
            diag(
                S065::Value {
                    sign: "|",
                    what: NoteId::MissingCase,
                },
                behind(input, "|", 0),
                "",
            )
            .not_safe_over(at(input, " |", 0), ""),
            diag(
                S065::Value {
                    sign: "|",
                    what: NoteId::MissingCase,
                },
                behind(input, "|", 1),
                "",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 3);
}
