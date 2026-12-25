//! Statements in braces where a value goes, as in `on:click=@{{ open = true }}` and `list.each({
//! done = true })`. The braces there are a map's, so nothing in them can run, and what was meant is
//! a lambda whose body is that block: `() => { open = true }` (Language specification → Expressions
//! → Lambdas). It's one error, which writes the whole lambda. `laros fix` writes the `:` of a field
//! or an entry only "where nothing else can be meant" (Expressions, rule 2), and here an
//! assignment can: with a `:` it would be gone without a word. So there's no automatic fix.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S173},
};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, diag_in_full};

/// Texts with `§` for a value that's a function's to run.
pub(super) const PLACES: [(Entry, &str); 12] = [
    (
        Entry::Content,
        "<button on:click=@{§}>x</button>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<button class=\"a\" on:click=@{§} disabled>x</button>\n<i>z</i>\n",
    ),
    (Entry::Content, "<input on:input=@{§}>\n<i>z</i>\n"),
    (Entry::Content, "<Card on:pick=@{§} />\n<i>z</i>\n"),
    (
        Entry::Content,
        "@if (a) {\n  <button\n    on:click=@{§}\n  >x</button>\n}\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "component A() {\n  <button on:click=@{§}>x</button>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "list.each(§)\nz = 1\n"),
    (Entry::Body, "g(1, §)\nz = 1\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "g(then: §)\nz = 1\n"),
    (Entry::Body, "x = g(1).each(§).size\nz = 1\n"),
    (Entry::Content, "<p>@{g(§)}</p>\n<i>z</i>\n"),
];

/// An assignment, with what's left of its operator, and the operator.
const ASSIGNMENTS: [(&str, &str, &str); 9] = [
    ("open", "=", "true"),
    ("open", "=", "!open"),
    ("a.b", "=", "\"c: d\""),
    ("a[0]", "=", "f(b: 1)"),
    ("n", "+=", "1"),
    ("a.n", "-=", "b"),
    ("n", "*=", "2"),
    ("n", "/=", "2"),
    ("n", "%=", "2"),
];

/// The error at the operator `op`, which starts at `start`. The specification has the advice's code
/// and says that it has no automatic fix. It has no other words for it.
fn no_value(start: usize, op: &str, lambda: &str) -> Diag {
    diag(
        S173::InsideAValue {
            fix: NoteId::WriteTheCode.with([lambda]),
        },
        start..start + op.len(),
        op,
    )
}

/// The error at byte `end`, right behind the call that stands where an entry would have its `:`, with
/// `found` after it. The advice is the lambda here too.
pub(super) fn no_entry(end: usize, found: &str, lambda: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with([":"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteInstead.with([lambda]),
        },
        end..end,
        "",
    )
}

/// `differs` compares the whole error, and `None` for its automatic fix is a part of it.
#[test]
fn an_assignment_in_braces_is_one_error_that_writes_a_lambda_and_changes_nothing_itself() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (left, op, right) in ASSIGNMENTS {
            let written = format!("{{ {left} {op} {right} }}");
            let lambda = format!("() => {written}");
            wrong.extend(misleads(place, Slip::whole(&written, &lambda), |start| {
                no_value(start + "{ ".len() + left.len() + 1, op, &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * ASSIGNMENTS.len());
}

/// Go's and Python's `:=` "gives the same error" as a `=` (Expressions, rule 2), and with a `:` its
/// variable would be gone too. After a plain name the advice is "a declaration, as `:=` declares in
/// other languages", and a member is given its value.
#[test]
fn a_colon_equals_in_an_arguments_braces_is_one_error_that_writes_a_lambda_and_changes_nothing() {
    let mut wrong = Vec::new();
    let in_a_condition = [
        (Entry::Body, "if (f(§)) { g() }\nz = 1\n"),
        (Entry::Body, "x = if (c) f(§) else d\nz = 1\n"),
    ];
    let rows = [
        ("n", "2", "number n = 2"),
        ("s", "\"c: d\"", "string s = \"c: d\""),
        ("open", "true", "boolean open = true"),
        ("l", "[1, 2]", "List<number> l = [1, 2]"),
        ("a.b", "2", "a.b = 2"),
        ("a[0]", "f()", "a[0] = f()"),
    ];
    for place in PLACES.into_iter().chain(in_a_condition) {
        for (left, right, statement) in rows {
            let written = format!("{{ {left} := {right} }}");
            let lambda = format!("() => {{ {statement} }}");
            wrong.extend(misleads(place, Slip::whole(&written, &lambda), |start| {
                no_value(start + "{ ".len() + left.len() + 1, ":=", &lambda)
            }));
        }
    }
    let all = (PLACES.len() + in_a_condition.len()) * rows.len();
    assert_none(&wrong, all);
}

/// Only a literal shows its type, so a `…` stands for any other's.
#[test]
fn a_colon_equals_in_an_arguments_braces_leaves_out_the_type_that_its_value_does_not_tell() {
    let mut wrong = Vec::new();
    let values = ["g()", "g(1)", "b", "b.c", "1 + b"];
    for place in PLACES {
        for value in values {
            let written = format!("{{ y := {value} }}");
            let shown = format!("() => {{ … y = {value} }}");
            let followed = format!("() => {{ string y = {value} }}");
            let slip = Slip {
                written: &written,
                shown: &shown,
                followed: &followed,
            };
            wrong.extend(misleads(place, slip, |start| {
                no_value(start + "{ y ".len(), ":=", &shown)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * values.len());
}

/// The block goes on after its first statement, so the lambda holds all of it.
#[test]
fn an_assignment_and_more_statements_in_braces_are_one_error_that_writes_them_all() {
    let mut wrong = Vec::new();
    let blocks = [
        "{ open = true; n = 2 }",
        "{ open = true; save() }",
        "{ open = true; n += 1; save(n) }",
        "{ open = true; if (a) { n = 2 } }",
    ];
    for place in PLACES {
        for written in blocks {
            let lambda = format!("() => {written}");
            wrong.extend(misleads(place, Slip::whole(written, &lambda), |start| {
                no_value(start + "{ open ".len(), "=", &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * blocks.len());
}

#[test]
fn a_call_in_braces_is_one_error_that_writes_a_lambda() {
    let mut wrong = Vec::new();
    let calls = [
        "{ save() }",
        "{ save(1, 2) }",
        "{ cart.items.add(item) }",
        "{ save(a)? }",
    ];
    for place in PLACES {
        for written in calls {
            let lambda = format!("() => {written}");
            wrong.extend(misleads(place, Slip::whole(written, &lambda), |start| {
                no_entry(start + written.len() - " }".len(), "}", &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * calls.len());
}

/// The `;` tells that the braces are a block, so the lambda holds what follows it too. A member may
/// have a keyword's name (Expressions → Member access and indexing, rule 4), and it's a call all the
/// same.
#[test]
fn a_call_and_what_follows_it_in_braces_are_one_error_that_writes_them_all() {
    let mut wrong = Vec::new();
    let blocks = [
        "{ save(); close() }",
        "{ e.preventDefault(); save(1, 2); close() }",
        "{ x.break(); save() }",
        "{ save(); n = 1 }",
        "{ save(); number n = 1; close(n) }",
        "{ save(); }",
    ];
    for place in PLACES {
        for written in blocks {
            let lambda = format!("() => {written}");
            let semicolon = written.find(';').expect("the end of the call");
            wrong.extend(misleads(place, Slip::whole(written, &lambda), |start| {
                no_entry(start + semicolon, ";", &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * blocks.len());
}

/// A declaration with a type is no entry whose key is the type.
#[test]
fn a_declaration_in_braces_is_one_error_that_writes_a_lambda() {
    let mut wrong = Vec::new();
    let blocks = [
        "{ number n = 1 }",
        "{ number n = 1; save(n) }",
        "{ mut number n = 1; n += 1 }",
        "{ Todo t = Todo { id: 1 }; save(t) }",
        "{ List<number> l = [1, 2]; save(l) }",
    ];
    for place in PLACES {
        for written in blocks {
            let lambda = format!("() => {written}");
            let equals = written.find('=').expect("the declaration's sign");
            wrong.extend(misleads(place, Slip::whole(written, &lambda), |start| {
                no_value(start + equals, "=", &lambda)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * blocks.len());
}

/// Each pair of braces is a mistake of its own, told behind the call in it, and a line shows the first of
/// them. The outer one's lambda would hold the inner one's mistake, so it's left out there.
#[test]
fn braces_in_braces_are_an_error_on_each_line_where_a_call_ends() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        let start = text.find('§').expect("a place");
        let inner = no_entry(start + "{ g({ save()".len(), "}", "() => { save() }");
        for (braces, is_below) in [
            ("{ g({ save() }) }", false),
            ("{ g({ save() })\n}", false),
            ("{ g({ save() },\n  1) }", true),
        ] {
            let input = text.replace('§', braces);
            let mut expected = vec![inner.clone()];
            if is_below {
                let end = start + braces.len() - " }".len();
                expected.push(no_entry(end, "}", "() => { … }"));
            }
            let checked = check(entry, &input);
            if checked.diags != expected {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, 3 * PLACES.len());
}

/// A block is no statement of its own (Statements → Grammar, `Statement`), so what's in the braces
/// goes on without them. What the fix line calls the braces is left open, and that `laros fix`
/// leaves them alone isn't.
#[test]
fn an_assignment_in_braces_as_a_statement_is_one_error_that_keeps_the_assignment() {
    let mut wrong = Vec::new();
    let places = [
        (Entry::Body, "§\ny = 2\n"),
        (Entry::Body, "g()\n§\ny = 2\n"),
        (Entry::Body, "if (a) {\n  §\n}\ny = 2\n"),
        (
            Entry::File,
            "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
        ),
    ];
    for place in places {
        for (left, op, right) in ASSIGNMENTS {
            let statement = format!("{left} {op} {right}");
            let written = format!("{{ {statement} }}");
            wrong.extend(misleads(
                place,
                Slip::whole(&written, &statement),
                |start| no_value(start + "{ ".len() + left.len() + 1, op, &statement),
            ));
        }
    }
    assert_none(&wrong, places.len() * ASSIGNMENTS.len());
}

/// The error at the `=` of `left = right`, which `laros fix` turns into the `:` of what `what` is.
fn no_colon(start: usize, what: &str, left: &str, right: &str) -> Diag {
    let at = start + left.len() + 1;
    diag_in_full(
        Code::S173,
        at..at + 1,
        "=",
        &format!("{what} takes `:`, not `=`"),
        &format!("Write {left}: {right}."),
    )
    .safe(":")
}

/// After a type's name the braces hold fields, and a string can't be assigned, so "nothing else can
/// be meant" there, wherever the value stands.
#[test]
fn a_records_field_and_a_quoted_key_with_an_equals_sign_keep_their_automatic_fix() {
    let mut wrong = Vec::new();
    let statement = (Entry::Body, "§\ny = 2\n");
    let rows = [
        ("Point { ", "a field", "x", "1", " }"),
        ("Point { y: 2, ", "a field", "x", "a.b", " }"),
        ("Point { inner: Point { ", "a field", "x", "1", " } }"),
        ("{ ", "a map's entry", "\"a\"", "1", " }"),
        ("{ \"b\": 2, ", "a map's entry", "\"a\"", "b.c", " }"),
    ];
    for place in PLACES.into_iter().chain([statement]) {
        for (open, what, left, right, close) in rows {
            let written = format!("{open}{left} = {right}{close}");
            let meant = format!("{open}{left}: {right}{close}");
            wrong.extend(differs(place, &written, &meant, |start| {
                no_colon(start + open.len(), what, left, right)
            }));
        }
    }
    assert_none(&wrong, (PLACES.len() + 1) * rows.len());
}

/// The code that the advice writes, in a handler and in a call.
#[test]
fn a_lambda_with_the_same_braces_has_no_error() {
    let input = concat!(
        "<button on:click=@{() => { open = true }}>x</button>\n",
        "<button on:click=@{() => { save() }}>x</button>\n",
        "<button on:click=@{() => open = true}>x</button>\n",
        "<button on:click=@{() => { open = true; n += 2 }}>x</button>\n",
        "<p>@{list.each((Todo t) => { t.done = true })}</p>\n",
    );
    let checked = check(Entry::Content, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 5);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 5);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}

#[test]
fn the_tree_of_statements_in_braces_in_a_components_handlers() {
    let input = concat!(
        "component C() {\n",
        "  mut boolean open = false\n",
        "  todos.each({ done = true })\n",
        "  <button on:click=@{{ open = true }}>x</button>\n",
        "  <button on:click=@{{ save() }}>y</button>\n",
        "  <Chart at=@{Point { x = 1 }} />\n",
        "}\n",
        "record R { string s }\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "statements_in_braces_in_a_components_handlers",
        Entry::File,
        input,
        &[
            no_value(start("= true })"), "=", "() => { done = true }"),
            no_value(start("= true }}"), "=", "() => { open = true }"),
            no_entry(at(input, "save()", 0).end, "}", "() => { save() }"),
            no_colon(start("x = 1"), "a field", "x", "1"),
        ],
    );
}
