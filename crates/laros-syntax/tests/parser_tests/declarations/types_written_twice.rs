//! Two ways to declare a value that other languages' habits lead to: `number a: number`, whose type
//! is written twice, and `number a := 1`, with an operator Laros doesn't have. "A type and a name
//! written as in another language are one error, the same one wherever a type and a name can stand"
//! (Language specification → Declarations → Scope), and what's declared stays.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `written`, a type and the name `a` with a type after it.
fn written_twice(start: usize, written: &str, right: &str) -> Diag {
    diag(
        Code::S174,
        start..start + written.len(),
        written,
        "the type of `a` is written twice",
        &format!("Write `{right}`."),
    )
}

/// What's wrong with `before` and `after` around a name in the `§` of `file`, if anything: it's one
/// error, and what's around it reads as it does around `before` alone. A short value that a
/// declaration of a value has is part of the advice; one of a parameter or a field stays where it is.
#[track_caller]
fn wrong_twice(entry: Entry, file: &str, before: &str, after: &str) -> Option<String> {
    let written = format!("{before}{after}");
    let is_value = ["§ = 1\n", "store S {\n  § = 1\n"]
        .iter()
        .any(|start| file.starts_with(start));
    let value = if is_value { " = 1" } else { "" };
    let right = format!("{before}{value}");
    differs((entry, file), &written, before, |start| {
        let expected = written_twice(start, &written, &right);
        let ty = before.trim_start_matches("mut ");
        if ty.starts_with(after.trim_start_matches(": ")) {
            expected.safe(before)
        } else {
            expected
        }
    })
}

#[test]
fn a_type_before_the_name_and_after_it_is_one_error_wherever_a_value_is_declared() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "§ = 1\ny = 2\n"),
        (Entry::Body, "§ = v(1)\ny = 2\n"),
        (Entry::Body, "f((§, string s) => { g(s) })\ny = 2\n"),
        (Entry::Body, "for (§ of l) { b(a) }\ny = 2\n"),
        (Entry::File, "§ = 1\nrecord R { string s }\n"),
        (
            Entry::File,
            "function void f(§, string s) { g(s) }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function void f(string s, § = 1) { g(s) }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "component C(§, string s) {\n  <p>@{s}</p>\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "record P { §; string s }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "record P {\n  § = 1\n  string s\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "union U = One(§, string s) | Two\nrecord R { string s }\n",
        ),
        (
            Entry::Content,
            "<ul>@for (§ of l; key a) { <li>@{a}</li> }</ul>\n",
        ),
    ];
    for (entry, file) in places {
        wrong.extend(wrong_twice(entry, file, "number a", ": number"));
    }
    assert_none(&wrong, places.len());
}

/// A `mut` is part of what's written, so the advice keeps it.
#[test]
fn a_type_written_twice_after_a_mut_keeps_the_mut() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "§ = 1\ny = 2\n"),
        (Entry::Body, "§ = v(1)\ny = 2\n"),
        (
            Entry::File,
            "store S {\n  § = 1\n  string s = \"\"\n}\nrecord R { string s }\n",
        ),
    ];
    for (entry, file) in places {
        wrong.extend(wrong_twice(entry, file, "mut number a", ": number"));
    }
    assert_none(&wrong, places.len());
}

/// The two may differ, or the second may be written as TypeScript writes it. The first one stays,
/// and `laros fix` changes only a type that's the same twice.
#[test]
fn two_different_types_around_a_name_are_the_same_one_error() {
    let types = [
        ("number a", ": string"),
        ("List<string> a", ": string[]"),
        ("List<string> a", ": List<string>"),
        ("string? a", ": string | null"),
        ("Todo a", ": any"),
    ];
    let places = [
        (Entry::Body, "§ = v()\ny = 2\n"),
        (
            Entry::File,
            "function void f(§, string s) { g(s) }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "record P { §; string s }\nrecord R { string s }\n",
        ),
    ];
    let mut wrong = Vec::new();
    for (before, after) in types {
        for (entry, file) in places {
            wrong.extend(wrong_twice(entry, file, before, after));
        }
    }
    assert_none(&wrong, types.len() * places.len());
}

/// The edit takes the second type out, so a third one would be the second then, and the same error
/// would be there again: `string a:a` for `string a: string:a`.
#[test]
fn a_type_written_twice_has_no_edit_where_a_third_type_follows() {
    let written = "string a: string";
    let twice = |start| written_twice(start, written, "string a");
    for file in [
        "record R { §; number b }\n",
        "function void f(§, number b) { }\n",
        "component C(§) { }\n",
        "union U = One(§) | Two\n",
    ] {
        let start = at(file, "§", 0).start;
        let errors = |third: &str| {
            let input = file.replace('§', &format!("{written}{third}"));
            check(Entry::File, &input).diags
        };
        assert_eq!(errors(""), [twice(start).safe("string a")], "{file:?}");
        for third in [":a", ": string"] {
            assert_eq!(errors(third), [twice(start)], "{third:?} in {file:?}");
        }
    }
    // The field above has an edit of its own.
    let input = "record R {\n  string a: string\n  string a: string: a\n}\n";
    let [first, second] = [0, 1].map(|nth| twice(at(input, written, nth).start));
    let expected = [first.safe("string a"), second];
    assert_eq!(check(Entry::File, input).diags, expected);
}

/// The whole tree: the first type is the declaration's, and the second one follows the `:` that
/// has no place there.
#[test]
fn a_declaration_keeps_the_first_of_its_two_types() {
    let input = concat!(
        "number a: string = 1\n",
        "function void f(number b: number) {\n  mut number c := 2 }\n",
        "d := 3\n",
        "record R { string s }\n",
    );
    let twice = |written: &str, name: &str, right: &str| {
        let message = format!("the type of `{name}` is written twice");
        Diag {
            message,
            ..written_twice(at(input, written, 0).start, written, right)
        }
    };
    let no_operator = |nth: usize, fix: &str| {
        diag(
            Code::S149,
            at(input, ":=", nth),
            ":=",
            "Laros has no `:=`",
            fix,
        )
    };
    assert_parse(
        "types_written_twice",
        Entry::File,
        input,
        &[
            twice("number a: string", "a", "number a = 1"),
            twice("number b: number", "b", "number b").safe("number b"),
            no_operator(0, "Write `mut number c = 2`.").safe("="),
            no_operator(1, "Write `number d = 3`."),
        ],
    );
}

/// The error at `:=`.
fn no_walrus(input: &str, fix: &str) -> Diag {
    diag(
        Code::S149,
        at(input, ":=", 0),
        ":=",
        "Laros has no `:=`",
        fix,
    )
}

#[test]
fn a_colon_and_an_equals_sign_after_a_declared_name_are_one_error() {
    for (entry, file, right) in [
        (Entry::Body, "number a § 1\ny = 2\n", "number a = 1"),
        (Entry::Body, "mut number a § 1\ny = 2\n", "mut number a = 1"),
        (Entry::Body, "string a § \"x\"\ny = 2\n", "string a = \"x\""),
        (
            Entry::Body,
            "List<string> a § f(1)\ny = 2\n",
            "List<string> a = …",
        ),
        (
            Entry::File,
            "number a § 1\nrecord R { string s }\n",
            "number a = 1",
        ),
        (
            Entry::File,
            "record P { number a § 1; string s }\nrecord R { string s }\n",
            "number a = …",
        ),
        (
            Entry::File,
            "function void f(string s, number a § 1) { g(s) }\nrecord R { string s }\n",
            "number a = …",
        ),
    ] {
        let input = file.replace('§', ":=");
        let expected = no_walrus(&input, &format!("Write `{right}`.")).safe("=");
        assert_reads_as(entry, &input, &file.replace('§', "="), &[":"], &[expected]);
    }
}

/// With no type before the name, the advice has the one the value tells, and `…` for what it doesn't
/// tell, so nobody is sent to a type that's a guess. `laros fix` leaves it.
#[test]
fn a_colon_and_an_equals_sign_after_a_name_with_no_type_show_the_type() {
    let written = [
        ("x := 1", "number x = 1", "Write `number x = 1`."),
        (
            "x := \"a\"",
            "string x = \"a\"",
            "Write `string x = \"a\"`.",
        ),
        ("x := true", "boolean x = true", "Write `boolean x = true`."),
        (
            "x := [1, 2]",
            "List<number> x = [1, 2]",
            "Write `List<number> x = …`.",
        ),
        (
            "x := [\"a\"]",
            "List<string> x = [\"a\"]",
            "Write `List<string> x = …`.",
        ),
        ("x := f()", "string x = f()", "Write a type, like … x."),
        (
            "x := []",
            "List<string> x = []",
            "Write a type, like List<…> x.",
        ),
    ];
    let places = [
        (Entry::Body, "§\ny = 2\n"),
        (Entry::Body, "if (a) { § }\ny = 2\n"),
        (Entry::File, "§\nrecord R { string s }\n"),
        (
            Entry::File,
            "function void f() {\n  §\n  g(x)\n}\nnumber a = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (slip, right, fix) in written {
            wrong.extend(differs(place, slip, right, |start| {
                let at = start + "x ".len();
                diag(Code::S149, at..at + 2, ":=", "Laros has no `:=`", fix)
            }));
        }
    }
    assert_none(&wrong, places.len() * written.len());
}
