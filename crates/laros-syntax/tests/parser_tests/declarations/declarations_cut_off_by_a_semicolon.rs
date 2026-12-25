//! A declaration that a `;` cuts off after any part of its header: `union A;`. A `;` ends a
//! declaration as a line break does (`end = newline | ";"`, Language specification → How to read
//! this specification → Grammar notation), so what the header still lacks is one error, right behind the
//! last token before the `;` (docs/errors.md → What an error looks like). It says what was expected, as
//! it does at the end of the file, and the declaration below stays.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::missing_before;
use crate::reads_as::outline;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The declaration below each one that's cut off.
const BELOW: &str = "function void below(A a) { b(a) }\n";

/// A header up to one of its parts, what goes next, and the rest of a declaration that has it.
type Header = (&'static str, &'static str, &'static str);

/// Headers of the declarations with a body in braces.
const WITH_A_BODY: [Header; 27] = [
    ("record A", "`{`", " { string s }"),
    ("record A<T>", "`{`", " { T t }"),
    ("interface A", "`{`", " { function void f() }"),
    ("impl A", "`{`", " { function void f() { } }"),
    ("impl A for", "a type", " B { }"),
    ("impl A for B", "`{`", " { }"),
    ("store A", "`{`", " { mut number n = 1 }"),
    ("theme Dark", "`{`", " { color { a: 4px } }"),
    ("test \"a\"", "`{`", " { assert b }"),
    (
        "collection Posts",
        "`from`",
        " from \"a/*.md\" { string s }",
    ),
    (
        "collection Posts from",
        "a content path string",
        " \"a/*.md\" { string s }",
    ),
    ("collection Posts from \"a/*.md\"", "`{`", " { string s }"),
    ("component A", "`(`", "() { <p>a</p> }"),
    ("component A<T>", "`(`", "(T t) { <p>a</p> }"),
    ("component A()", "`{`", " { <p>a</p> }"),
    ("component A() uses", "a type", " Db { <p>a</p> }"),
    ("component A() uses Db", "`{`", " { <p>a</p> }"),
    ("page A", "`(`", "() { <p>a</p> }"),
    ("page A()", "`{`", " { <p>a</p> }"),
    ("page A() requires", "a type", " Viewer { <p>a</p> }"),
    ("page A() requires Viewer", "`{`", " { <p>a</p> }"),
    ("layout A", "`(`", "(Markup children) { <p>a</p> }"),
    ("layout A(Markup children)", "`{`", " { <p>a</p> }"),
    ("function", "a type", " void f() { }"),
    ("function void", "a name", " f() { }"),
    ("function void f", "`(`", "() { }"),
    ("function void f<T>", "`(`", "(T t) { }"),
];

/// Headers of the ones with none.
const WITH_NO_BODY: [Header; 14] = [
    ("union A", "`=`", " = B | C"),
    ("union A<T>", "`=`", " = B(T t) | C"),
    ("union A =", "a union member", " B | C"),
    ("union A = |", "a union member", " B | C"),
    ("union A = B |", "a union member", " C"),
    ("newtype A", "`(`", "(string)"),
    ("cookie string", "a name", " seen"),
    ("metric Counter", "a name", " hits"),
    ("import", "an imported name", " { a } from \"./a\""),
    ("import { a }", "`from`", " from \"./a\""),
    ("import { a } from", "a module path string", " \"./a\""),
    ("import *", "`as`", " as a from \"./a\""),
    ("import * as", "a name", " a from \"./a\""),
    ("import * as a", "`from`", " from \"./a\""),
];

/// What a bound of a `where` lacks.
const IN_A_BOUND: [Header; 3] = [
    ("function void f<T>(T t) where", "a name", " T is Eq { }"),
    ("function void f<T>(T t) where T", "`is`", " is Eq { }"),
    ("function void f<T>(T t) where T is", "a type", " Eq { }"),
];

/// What's wrong with `head` cut off by a `;` above another declaration, if anything: its errors are
/// not `expected`, or what's below isn't read as it is alone.
fn wrong_above(head: &str, expected: impl Fn(&str) -> Diag) -> Option<String> {
    let alone: Vec<_> = check(Entry::File, BELOW).root().children().collect();
    for between in [";\n", " ;\n", "; ", ";\r\n\r\n"] {
        let input = format!("{head}{between}{BELOW}");
        let checked = check(Entry::File, &input);
        let last = checked.root().last_child();
        let stays = last.is_some_and(|last| outline(&last) == outline(&alone[0]));
        if checked.diags != [expected(&input)] || !stays {
            let below = if stays {
                ""
            } else {
                " (the one below is lost)"
            };
            return Some(format!("{input:?}{below}\n  {:?}", checked.diags));
        }
    }
    None
}

/// Asserts that no header of `headers`, each after `prefix`, is told anything but what goes next.
#[track_caller]
fn assert_each_says_what_goes_next(prefix: &str, headers: &[Header]) {
    let mut wrong = Vec::new();
    for (head, item, rest) in headers {
        let whole = format!("{prefix}{head}{rest}\n");
        assert_eq!(check(Entry::File, &whole).diags, [], "{whole:?}");
        let head = format!("{prefix}{head}");
        wrong.extend(wrong_above(&head, |input| {
            missing_before(input, item, ";", 0)
        }));
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        headers.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_declaration_with_a_body_says_what_goes_where_the_semicolon_stands() {
    assert_each_says_what_goes_next("", &WITH_A_BODY);
}

#[test]
fn a_declaration_with_no_body_says_what_goes_where_the_semicolon_stands() {
    assert_each_says_what_goes_next("", &WITH_NO_BODY);
}

#[test]
fn a_bound_says_what_goes_where_the_semicolon_stands() {
    assert_each_says_what_goes_next("", &IN_A_BOUND);
}

/// `Declaration = { Attribute } [ "export" | "expose" ] DeclarationBody`, so a header lacks the same
/// after either.
#[test]
fn an_exported_declaration_says_what_goes_where_the_semicolon_stands() {
    let exported = |(head, ..): &Header| {
        let word = head.split([' ', '(']).next().expect("a first word");
        matches!(
            word,
            "record" | "interface" | "store" | "component" | "function" | "union" | "newtype"
        )
    };
    let headers: Vec<Header> = [&WITH_A_BODY[..], &WITH_NO_BODY, &IN_A_BOUND]
        .concat()
        .into_iter()
        .filter(exported)
        .collect();
    assert_eq!(headers.len(), 22);
    assert_each_says_what_goes_next("export ", &headers);
    assert_each_says_what_goes_next("@named(\"a\") export ", &headers);
}

/// With all of its header there, a function lacks its body, which is said at its name.
#[test]
fn a_function_with_only_its_body_missing_is_one_error_at_its_name() {
    for head in [
        "function void f()",
        "export function void f()",
        "function void f(number a) requires Viewer",
        "function void f<T>(T t) where T is Eq",
    ] {
        let wrong = wrong_above(head, |input| {
            let end = at(input, "void f", 0).end;
            diag(
                Code::S100,
                end - 1..end,
                "f",
                "`f` has no body",
                "Write its body after its header, between `{` and `}`.",
            )
        });
        assert_eq!(wrong, None);
    }
}

/// Nothing is missing here, so a `;` is only the declaration's end.
#[test]
fn a_whole_declaration_with_no_body_takes_a_semicolon() {
    for whole in [
        "tag A",
        "tag A(string a)",
        "session User",
        "cookie string seen",
        "metric Counter hits",
        "newtype A(string)",
        "union A = B",
        "union A = B | C(string s)",
        "import \"./a\"",
        "import a from \"./a\"",
    ] {
        let input = format!("{whole};\n{BELOW}");
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input:?}");
    }
}

#[test]
fn the_tree_of_unions_cut_off_keeps_their_names_and_the_function_below() {
    let input = concat!(
        "union A;\n",
        "union B<T>;\n",
        "export union C;\n",
        "function void f(A a) { g(a) }\n",
    );
    let expected = [0, 1, 2].map(|nth| missing_before(input, "`=`", ";", nth));
    assert_parse(
        "unions_cut_off_by_a_semicolon",
        Entry::File,
        input,
        &expected,
    );
}
