//! `:=` gives a value in Go and Python, where Laros writes `=`: `a := 1`, "Laros has no `:=`",
//! `number a = 1` (Language specification → Declarations → Scope, the table of types and names
//! written as in another language). Where nothing can be declared, as after `a.b` or `l[0]`, in a
//! lambda's body with no braces and in a setup statement, only a `=` can be meant, and in `config`
//! only a `:`. So `laros fix` writes it.

use laros_diagnostics::{
    NoteId,
    messages::{S159, S173},
    words::Place::Between,
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

/// The error at a `:=` that starts at `start`, where Laros writes a `=`.
fn no_colon_equals(start: usize) -> Diag {
    of_word(":=", Between, start..start + 2).safe("=")
}

/// Asserts that each of `forms`, a text with its `:=` and what's meant, has the one error at its
/// `:=` in each of `places`, and that what's around it reads as it does around the right text.
#[track_caller]
fn assert_one_error_at_the_colon_equals(places: &[(Entry, &str)], forms: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for &place in places {
        for (written, meant) in forms {
            wrong.extend(differs(place, written, meant, |start| {
                no_colon_equals(start + at(written, ":=", 0).start)
            }));
        }
    }
    assert_none(&wrong, places.len() * forms.len());
}

#[test]
fn a_member_or_an_item_given_a_value_with_a_colon_equals_is_one_error() {
    assert_one_error_at_the_colon_equals(
        &[
            (Entry::Body, "§\ny = 2\n"),
            (Entry::Body, "if (a) { § }\ny = 2\n"),
            (Entry::Body, "f(() => {\n  §\n  g()\n})\ny = 2\n"),
            (
                Entry::Body,
                "match (s) {\n  1 => { § }\n  _ => { g() }\n}\ny = 2\n",
            ),
            (
                Entry::File,
                "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
            ),
            (
                Entry::File,
                "store S {\n  function void f() { § }\n  number n = 1\n}\n",
            ),
            (
                Entry::Content,
                "<button on:click=@{() => { § }}>a</button>\n<p>b</p>\n",
            ),
        ],
        &[
            ("a.b := 1", "a.b = 1"),
            ("a.b.c := f(1)", "a.b.c = f(1)"),
            ("l[0] := 1", "l[0] = 1"),
            ("l[i + 1].b := \"x\"", "l[i + 1].b = \"x\""),
            ("a.b[0] := [1, 2]", "a.b[0] = [1, 2]"),
            ("a.b :=\n    1", "a.b =\n    1"),
        ],
    );
}

/// A lambda's body with no braces is an expression or an assignment (Expressions → Lambdas), and
/// never a declaration, so a variable is given a value there too.
#[test]
fn an_assignment_with_a_colon_equals_as_a_lambdas_body_is_one_error() {
    assert_one_error_at_the_colon_equals(
        &[
            (Entry::Body, "f(§)\ny = 2\n"),
            (Entry::Body, "f(1, §)\ny = 2\n"),
            (Entry::Body, "() => void g = §\ny = 2\n"),
            (
                Entry::Content,
                "<button on:click=@{§}>a</button>\n<p>b</p>\n",
            ),
            (
                Entry::File,
                "component A() {\n  <button on:click=@{§} class=\"a\">a</button>\n}\nnumber n = 1\n",
            ),
        ],
        &[
            ("() => a := 1", "() => a = 1"),
            ("() => a.b := 1", "() => a.b = 1"),
            ("() => l[0] := a + 1", "() => l[0] = a + 1"),
            ("(Event e) => a := e.b", "(Event e) => a = e.b"),
            ("() =>\n    a := 1", "() =>\n    a = 1"),
        ],
    );
}

/// "The setting of a field of a package's object, at a file's top level" (Declarations → The order
/// of parts).
#[test]
fn a_setup_statement_with_a_colon_equals_is_one_error() {
    assert_one_error_at_the_colon_equals(
        &[
            (Entry::File, "§\nrecord R { string s }\n"),
            (
                Entry::File,
                "import { app } from \"p\"\n§\napp.run()\nnumber n = 1\n",
            ),
            (Entry::File, "component A() { <p>a</p> }\n§"),
        ],
        &[
            ("app.title := \"x\"", "app.title = \"x\""),
            ("app.a.b := f(1)", "app.a.b = f(1)"),
            ("app[\"x\"] := 1", "app[\"x\"] = 1"),
            ("app.l[0].b := [1, 2]", "app.l[0].b = [1, 2]"),
        ],
    );
}

/// The error of a setting at a `:=` that starts at `start`: the one that a `=` has there.
fn setting_with_equals(start: usize) -> Diag {
    let fix = NoteId::WriteTheColon;
    diag(S173::Setting { fix }, start..start + 2, ":=").safe(":")
}

/// A setting is a name, a `:` and its value (Declarations → Other declarations).
#[test]
fn a_setting_with_a_colon_equals_is_one_error_that_writes_a_colon() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Config, "§\nport: 1\n"),
        (Entry::Config, "port: 1\ndb { § }\n"),
        (
            Entry::File,
            "config {\n  §\n  port: 1\n}\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "config {\n  port: 1\n  db { a: 1, § }\n  b: 2\n}\n",
        ),
    ];
    let forms = [
        ("name := \"x\"", "name: \"x\""),
        ("\"a-b\" := 1", "\"a-b\": 1"),
        ("name := [1, 2]", "name: [1, 2]"),
        ("name := Redis(env.url)", "name: Redis(env.url)"),
    ];
    for place in places {
        for (written, meant) in forms {
            wrong.extend(differs(place, written, meant, |start| {
                setting_with_equals(start + at(written, ":=", 0).start)
            }));
        }
    }
    assert_none(&wrong, places.len() * forms.len());
}

#[test]
fn the_trees_of_a_colon_equals_that_gives_a_value() {
    let input = concat!(
        "a.b := 1\n",
        "l[0] := f(1)\n",
        "g(() => c := 2)\n",
        "d = 3\n",
    );
    let expected = [0, 1, 2].map(|nth| no_colon_equals(at(input, ":=", nth).start));
    assert_parse(
        "assignments_with_a_colon_equals",
        Entry::Body,
        input,
        &expected,
    );

    let input = concat!(
        "app.title := \"x\"\n",
        "config {\n",
        "  name := \"x\"\n",
        "  port: 1\n",
        "}\n",
        "record R { string s }\n",
    );
    assert_parse(
        "setup_statement_and_setting_with_a_colon_equals",
        Entry::File,
        input,
        &[
            no_colon_equals(at(input, ":=", 0).start),
            setting_with_equals(at(input, ":=", 1).start),
        ],
    );
}

/// The error over a loop of `keyword` up to the `)` of its `header`, which counts through `list`. An item
/// in markup has a `key`.
fn counts(input: &str, keyword: &str, header: &str, list: &str) -> Diag {
    let key = if keyword == "@for" { "; key i" } else { "" };
    let written = format!("{keyword} ({header})");
    diag(
        S159 {
            word: format!("{keyword} (…; …; …)"),
            fix: NoteId::WriteInstead
                .with([format!("{keyword} (number i of {list}{key}) {{ … }}")]),
        },
        at(input, &written, 0),
        &written,
    )
}

/// Go's `for i := 0; …` is C's loop, and its `:=` is part of that one mistake.
#[test]
fn a_header_that_counts_from_a_colon_equals_is_the_error_of_one_that_counts() {
    let input = concat!(
        "for (i := 0; i < 3; i++) { g(i) }\n",
        "for (number i := 1; i < l.length; i += 1) {\n  g(i)\n}\n",
        "for (let i := 2; i > 0; i--) { g(i) }\n",
        "h()\n",
    );
    assert_parse(
        "for_headers_that_count_from_a_colon_equals",
        Entry::Body,
        input,
        &[
            counts(input, "for", "i := 0; i < 3; i++", "List.range(0, 3)"),
            counts(
                input,
                "for",
                "number i := 1; i < l.length; i += 1",
                "List.range(1, l.length)",
            ),
            counts(
                input,
                "for",
                "let i := 2; i > 0; i--",
                "List.range(1, 3).reversed()",
            ),
        ],
    );

    let input = "<ul>@for (i := 0; i < 3; i++) { <li>@{i}</li> }</ul>\n<p>b</p>\n";
    assert_parse(
        "for_block_that_counts_from_a_colon_equals",
        Entry::Content,
        input,
        &[counts(
            input,
            "@for",
            "i := 0; i < 3; i++",
            "List.range(0, 3)",
        )],
    );
}
