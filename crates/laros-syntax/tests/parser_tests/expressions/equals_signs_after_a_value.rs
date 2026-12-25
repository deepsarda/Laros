//! "A `=` after a value, where no assignment can stand, is one error, and its advice is what's
//! written there in Laros" (Language specification → Expressions, rule 2). So each of these is one
//! error at its `=`: `==` in a condition, `:` before an argument's, a field's or an entry's value,
//! and anywhere else the assignment on a line of its own. What stands around it reads as it does
//! around the right text.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S056, S173},
};
use laros_syntax::SyntaxKind;

use super::first_of_each_line;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What a `=` was written for, by where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Meant {
    Comparison,
    Argument,
    Field,
    /// A field alone in braces with no record's name before them, `{ a = 1 }`: "Lone braces … may be
    /// meant as a block, since other languages write functions so".
    LoneField,
    MapEntry,
    /// A value, which an assignment has none of.
    Value,
}

use Meant::{Argument, Comparison, Field, LoneField, MapEntry, Value};

/// Texts with `§` where the `=` and its two sides stand.
pub(super) const PLACES: [(Meant, Entry, &str); 69] = [
    (Comparison, Entry::Body, "if (§) { d() }\nz = 1\n"),
    (
        Comparison,
        Entry::Body,
        "if (§) { d() } else { e() }\nz = 1\n",
    ),
    (Comparison, Entry::Body, "while (§) { d() }\nz = 1\n"),
    (Comparison, Entry::Body, "if (c && §) { d() }\nz = 1\n"),
    (Comparison, Entry::Body, "if (§ && c) { d() }\nz = 1\n"),
    (
        Comparison,
        Entry::Body,
        "while (!c || § || d) { d() }\nz = 1\n",
    ),
    (
        Comparison,
        Entry::Body,
        "if (c) { d() } else if (§) { e() }\nz = 1\n",
    ),
    (
        Comparison,
        Entry::Body,
        "if (c) { d() } else if (d) { e() } else if (§) { f() } else { g() }\nz = 1\n",
    ),
    (Comparison, Entry::Body, "x = if (§) 1 else 2\nz = 1\n"),
    (
        Comparison,
        Entry::Body,
        "x = if (c) 1 else if (§) 2 else 3\nz = 1\n",
    ),
    (
        Comparison,
        Entry::Body,
        "x = if (§) { d() } else { e() }\nz = 1\n",
    ),
    (Comparison, Entry::Body, "f(if (§) 1 else 2, 3)\nz = 1\n"),
    (
        Comparison,
        Entry::Body,
        "f(() => { if (§) { d() } })\nz = 1\n",
    ),
    (
        Comparison,
        Entry::Content,
        "@if (§) { <p>x</p> }\n<i>z</i>\n",
    ),
    (
        Comparison,
        Entry::Content,
        "@if (c && §) { <p>x</p> } else { <p>y</p> }\n<i>z</i>\n",
    ),
    (
        Comparison,
        Entry::Content,
        "@if (c) { <p>x</p> } else if (§) { <p>y</p> } else { <p>w</p> }\n<i>z</i>\n",
    ),
    (
        Comparison,
        Entry::Content,
        "<p class=@{if (§) \"c\" else \"d\"}>x</p>\n<i>z</i>\n",
    ),
    (
        Comparison,
        Entry::Content,
        "<p class=\"a @{if (§) \"c\" else \"d\"}\">x</p>\n<i>z</i>\n",
    ),
    (Argument, Entry::Body, "f(§)\nz = 1\n"),
    (Argument, Entry::Body, "f(c, §)\nz = 1\n"),
    (Argument, Entry::Body, "f(§, d: 1)\nz = 1\n"),
    (Argument, Entry::Body, "f(c, §, d: 1)\nz = 1\n"),
    (Argument, Entry::Body, "x = f(\n  c,\n  §,\n)\nz = 1\n"),
    (Argument, Entry::Body, "c.f(§).g(1)\nz = 1\n"),
    (Argument, Entry::Body, "x = f<Todo>(§)\nz = 1\n"),
    (Argument, Entry::Body, "if (f(§)) { d() }\nz = 1\n"),
    (Argument, Entry::Body, "f(() => g(§))\nz = 1\n"),
    (Argument, Entry::Content, "<p>@{f(§)}</p>\n<i>z</i>\n"),
    (
        Argument,
        Entry::Content,
        "<button on:click=@{() => f(§)}>x</button>\n<i>z</i>\n",
    ),
    (
        Argument,
        Entry::File,
        "@reads(§)\nexpose function void g() { }\nrecord Below { string s }\n",
    ),
    (
        Argument,
        Entry::File,
        "@rateLimit(5 per 1m, §) @fresh(5m)\nexpose function void g() { }\nrecord Below { string s }\n",
    ),
    (Field, Entry::Body, "x = Todo { § }\nz = 1\n"),
    (Field, Entry::Body, "x = Todo { c: 1, § }\nz = 1\n"),
    (Field, Entry::Body, "x = Todo { §, c: 1 }\nz = 1\n"),
    (
        Field,
        Entry::Body,
        "x = Todo {\n  c: 1\n  §\n  d: 2\n}\nz = 1\n",
    ),
    (Field, Entry::Body, "f(Todo { § }, 1)\nz = 1\n"),
    (Field, Entry::Body, "return Todo { § }\n"),
    (Field, Entry::Body, "x = { c: 1, § }\nz = 1\n"),
    (Field, Entry::Body, "x = { §, c: 1 }\nz = 1\n"),
    (LoneField, Entry::Body, "x = { § }\nz = 1\n"),
    (LoneField, Entry::Body, "x = { §, }\nz = 1\n"),
    (LoneField, Entry::Body, "return { § }\n"),
    (LoneField, Entry::Body, "x = ({ § })\nz = 1\n"),
    (LoneField, Entry::Body, "Todo x = { § }\nz = 1\n"),
    (LoneField, Entry::Body, "x = [{ § }, c]\nz = 1\n"),
    (MapEntry, Entry::Body, "x = { § }\nz = 1\n"),
    (MapEntry, Entry::Body, "x = { \"c\": 1, § }\nz = 1\n"),
    (MapEntry, Entry::Body, "x = { §, \"c\": 1 }\nz = 1\n"),
    (MapEntry, Entry::Body, "f({\n  §,\n  \"c\": 1,\n})\nz = 1\n"),
    (Value, Entry::Body, "x = §\nz = 1\n"),
    (Value, Entry::Body, "number x = §\nz = 1\n"),
    (Value, Entry::Body, "x += §\nz = 1\n"),
    (Value, Entry::Body, "return §\n"),
    (Value, Entry::Body, "x = (§)\nz = 1\n"),
    (Value, Entry::Body, "x = c + (§)\nz = 1\n"),
    (Value, Entry::Body, "f((§), 1)\nz = 1\n"),
    (Value, Entry::Body, "if ((§) != null) { d() }\nz = 1\n"),
    (Value, Entry::Body, "while ((§) != null) { d() }\nz = 1\n"),
    (Value, Entry::Body, "x = [§]\nz = 1\n"),
    (Value, Entry::Body, "x = [c, §, d]\nz = 1\n"),
    (Value, Entry::Body, "x = l[§]\nz = 1\n"),
    (Value, Entry::Body, "x = c + l[§] * 2\nz = 1\n"),
    (Value, Entry::Body, "x = match (§) { _ => 1 }\nz = 1\n"),
    (Value, Entry::Body, "x = if (c) § else 2\nz = 1\n"),
    (Value, Entry::Body, "for (Todo t of §) { d() }\nz = 1\n"),
    (Value, Entry::Body, "x = \"c @{§} d\"\nz = 1\n"),
    (
        Value,
        Entry::Content,
        "@match (§) { _ => <p>x</p> }\n<i>z</i>\n",
    ),
    (
        Value,
        Entry::File,
        "record R {\n  number n = §\n  string s\n}\nrecord Below { string s }\n",
    ),
    (
        Value,
        Entry::File,
        "function void g(number n = §, number m) { }\nrecord Below { string s }\n",
    ),
];

/// The two sides of a `=` in a place where it's `meant` so.
pub(super) fn sides(meant: Meant) -> &'static [(&'static str, &'static str)] {
    match meant {
        Comparison => &[
            ("a", "b"),
            ("a.b", "\"c\""),
            ("a[0]", "f(1)"),
            ("f(a)", "null"),
            ("a + 1", "-b"),
        ],
        // A parameter's or a field's name is one word.
        Argument | Field | LoneField => &[
            ("a", "1"),
            ("title", "\"Tea\""),
            ("a", "b.c"),
            ("a", "() => b(1)"),
            ("a", "[1, 2]"),
            ("a", "b == c"),
        ],
        MapEntry => &[("\"a\"", "1"), ("\"tea\"", "b.c + 1")],
        Value => &[("a", "1"), ("a.b", "\"c\""), ("a[0]", "f(1)")],
    }
}

/// The error at the operator `op` of `left op right`, which starts at `start`.
pub(super) fn no_assignment(meant: Meant, start: usize, left: &str, op: &str, right: &str) -> Diag {
    let with_a_colon = || NoteId::WriteAColon.with([left, right]);
    let message = match meant {
        Comparison => Message::from(S173::Test {
            fix: NoteId::WriteAComparison.with([left, right]),
        }),
        Argument => Message::from(S173::Argument {
            fix: with_a_colon(),
        }),
        Field | LoneField => Message::from(S173::Field {
            fix: with_a_colon(),
        }),
        MapEntry => Message::from(S173::Key {
            fix: with_a_colon(),
        }),
        Value => Message::from(S173::InsideAValue {
            fix: NoteId::AssignAbove.with([left, op, right]),
        }),
    };
    let at = start + left.len() + 1;
    let error = diag(message, at..at + op.len(), op);
    // "`laros fix` writes the `:` of a field or a map's entry where nothing else can be meant: after a
    // record's name, beside another entry, or after a key that's no variable".
    match meant {
        Field | MapEntry => error.safe(":"),
        Comparison | Argument | LoneField | Value => error,
    }
}

/// What Laros writes in place of `left = right`.
pub(super) fn repaired(meant: Meant, left: &str, right: &str) -> String {
    match meant {
        Comparison => format!("{left} == {right}"),
        Argument | Field | LoneField | MapEntry => format!("{left}: {right}"),
        Value => left.to_owned(),
    }
}

#[test]
fn an_equals_sign_after_a_value_is_one_error_whose_advice_fits_its_place() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        for &(left, right) in sides(meant) {
            let repaired = repaired(meant, left, right);
            // A line that breaks beside the `=` goes on, in brackets or out of them.
            for (before, after) in [(" ", " "), (" ", "\n    "), ("\n    ", " ")] {
                // The code in a string's `@{ }`, or in a quoted value's `@{ }`, stands on one line.
                let one_line = text.contains("\"c @{") || text.contains("\"a @{");
                if one_line && (before, after) != (" ", " ") {
                    continue;
                }
                all += 1;
                wrong.extend(differs(
                    (entry, text),
                    &format!("{left}{before}={after}{right}"),
                    &repaired,
                    |start| {
                        let moved = start + before.len() - 1;
                        no_assignment(meant, moved, left, "=", right)
                    },
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// "`+=` and its kin give" the error of an assignment in a value's place "wherever they stand like
/// this".
#[test]
fn an_assignment_with_an_operator_in_a_values_place_goes_on_a_line_of_its_own() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        // `"a" += 1` gives nothing a value, and beside a `&&` it isn't clear what's added.
        if meant == MapEntry
            || ["§ &&", "&& §", "|| §"]
                .iter()
                .any(|part| text.contains(part))
        {
            continue;
        }
        for op in ["+=", "-=", "*=", "/=", "%="] {
            all += 1;
            wrong.extend(differs(
                (entry, text),
                &format!("a {op} 1"),
                &repaired(meant, "a", "1"),
                |start| no_assignment(Value, start, "a", op, "1"),
            ));
        }
    }
    assert_none(&wrong, all);
}

/// No parameter is called `a.b` or `a[0]`, so there an assignment was meant.
#[test]
fn an_equals_sign_after_a_member_in_an_argument_is_an_assignment_in_a_values_place() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant != Argument || text.contains("d: 1") {
            continue;
        }
        for left in ["a.b", "a[0]"] {
            all += 1;
            wrong.extend(differs(
                (entry, text),
                &format!("{left} = 1"),
                left,
                |start| no_assignment(Value, start, left, "=", "1"),
            ));
        }
    }
    assert_none(&wrong, all);
}

/// A member or an item can be given a value too, so alone in braces it "may be meant as a block", and
/// "the edit is left to you". Beside another entry it's a map's key.
#[test]
fn an_equals_sign_after_a_member_in_braces_has_an_edit_only_beside_another_entry() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (text, has_edit) in [
        ("x = { § }\nz = 1\n", false),
        ("x = { §, }\nz = 1\n", false),
        ("return { § }\n", false),
        ("x = { c: 1, § }\nz = 1\n", true),
        ("x = { §, c: 1 }\nz = 1\n", true),
    ] {
        for left in ["a.b", "a[0]"] {
            all += 1;
            let error = |start| {
                let error = no_assignment(MapEntry, start, left, "=", "1");
                if has_edit {
                    error
                } else {
                    Diag {
                        safe: None,
                        ..error
                    }
                }
            };
            let written = format!("{left} = 1");
            wrong.extend(differs(
                (Entry::Body, text),
                &written,
                &format!("{left}: 1"),
                error,
            ));
        }
    }
    assert_none(&wrong, all);
}

/// `**` in either side is a mistake of its own, and the advice for the `=` has Laros's form of it: the
/// two errors would undo each other's advice otherwise. On one line, the first of the two shows.
#[test]
fn a_mistake_in_either_side_of_the_equals_sign_is_still_an_error() {
    let no_power = |input: &str| {
        diag(
            S056 {
                instead: "math.pow(c, 2)",
            },
            at(input, "**", 0),
            "**",
        )
    };
    for (meant, text, left, right) in [
        (Comparison, "if (§) { d() }\n", "a", "f(c ** 2)"),
        (Comparison, "if (§) { d() }\n", "f(c ** 2)", "b"),
        (Argument, "f(1, §)\n", "a", "f(c ** 2)"),
        (Field, "x = Todo { § }\n", "a", "f(c ** 2)"),
        (MapEntry, "x = { § }\n", "\"a\"", "f(c ** 2)"),
        (Value, "x = §\n", "a", "f(c ** 2)"),
        (Value, "x = §\n", "a[c ** 2]", "1"),
        (Value, "return (§)\n", "a", "f(c ** 2)"),
    ] {
        let start = text.find('§').expect("a place for the `=`");
        let [told_left, told_right] =
            [left, right].map(|side| side.replace("c ** 2", "math.pow(c, 2)"));
        // The line ends between the `=` and the side with the `**`.
        let over_lines = if left.contains("**") {
            format!("{left}\n= {right}")
        } else {
            format!("{left} =\n{right}")
        };
        for assignment in [format!("{left} = {right}"), over_lines] {
            let input = text.replace('§', &assignment);
            let equals = start + left.len() + 1;
            let equals_sign = Diag {
                at: equals..equals + 1,
                ..no_assignment(meant, start, &told_left, "=", &told_right)
            };
            let expected = first_of_each_line(&input, vec![equals_sign, no_power(&input)]);
            let errors = if assignment.contains('\n') { 2 } else { 1 };
            assert_eq!(expected.len(), errors, "{input:?}");
            assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
        }
    }
}

/// `x = y = z = 1` is one mistake, and the value is the last one's to give.
#[test]
fn a_chain_of_assignments_is_one_error_at_its_last_equals_sign() {
    let input = "a()\nx = y = 1\nx = y = z = 1\nnumber w = x = y = z = 1\nb()\n";
    let error = |name: &str, nth| {
        let start = at(input, &format!("{name} = 1"), nth).start;
        no_assignment(Value, start, name, "=", "1")
    };
    assert_parse(
        "chains_of_assignments",
        Entry::Body,
        input,
        &[error("y", 0), error("z", 0), error("z", 1)],
    );
}

/// Each `=` is a mistake of its own, as each `===` is, and has its error on a line of its own.
#[test]
fn two_equals_signs_in_one_condition_call_record_or_map_are_an_error_each() {
    let input = concat!(
        "if (a = 1 &&\n  b = 2) { c() }\n",
        "f(a = 1,\n  b = 2)\n",
        "x = Todo { a = 1,\n  b = 2 }\n",
        "x = { \"a\" = 1,\n  \"b\" = 2 }\n",
        "z = 1\n",
    );
    let error = |meant, left: &str, right, nth| {
        let start = at(input, &format!("{left} = {right}"), nth).start;
        no_assignment(meant, start, left, "=", right)
    };
    assert_parse(
        "two_equals_signs_in_place_of_others",
        Entry::Body,
        input,
        &[
            error(Comparison, "a", "1", 0),
            error(Comparison, "b", "2", 0),
            error(Argument, "a", "1", 1),
            error(Argument, "b", "2", 1),
            error(Field, "a", "1", 2),
            error(Field, "b", "2", 2),
            error(MapEntry, "\"a\"", "1", 0),
            error(MapEntry, "\"b\"", "2", 0),
        ],
    );
}

#[test]
fn a_field_with_an_equals_sign_is_still_a_field() {
    let input = "x = Todo { a = 1, b: 2 }\ny = 2\n";
    let expected = no_assignment(Field, at(input, "a = 1", 0).start, "a", "=", "1");
    let checked = assert_parse("field_with_an_equals_sign", Entry::Body, input, &[expected]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2);
}

#[test]
fn the_trees_of_equals_signs_in_markup_and_in_a_functions_head() {
    let input = concat!(
        "@if (a = 1) {\n",
        "  <p>x</p>\n",
        "} else if (b && c = d) { <p>y</p> }\n",
        "<Card on:pick=@{() => save(title = \"Tea\")}>@{e}</Card>\n",
        "<i>z</i>\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "equals_signs_after_values_in_markup",
        Entry::Content,
        input,
        &[
            no_assignment(Comparison, start("a = 1"), "a", "=", "1"),
            no_assignment(Comparison, start("c = d"), "c", "=", "d"),
            no_assignment(Argument, start("title"), "title", "=", "\"Tea\""),
        ],
    );

    let input = concat!(
        "@rateLimit(5 per 1m, by = Ip)\n",
        "expose function number f(number n = m = 1) {\n",
        "  return n\n",
        "}\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "equals_signs_after_values_in_a_functions_head",
        Entry::File,
        input,
        &[
            no_assignment(Argument, start("by"), "by", "=", "Ip"),
            no_assignment(Value, start("m = 1"), "m", "=", "1"),
        ],
    );
}

/// "These 28 words can't be used as names" (Lexical structure → Keywords), an argument's name among
/// them, so `for: 10m` would be no better.
#[test]
fn a_reserved_word_before_an_equals_sign_in_an_argument_is_no_named_argument() {
    for (entry, input) in [
        (
            Entry::File,
            "@fresh(for = 10m)\nexpose function void f() { }\n",
        ),
        (Entry::Body, "f(a, for = 1)\nz = 1\n"),
    ] {
        let expected = diag(
            S020 {
                expected: NoteId::AnArgument,
                found: NoteId::Quoted.with(["for ="]),
                fix: NoteId::AddHere.with([NoteId::AnArgument]),
            },
            at(input, "for =", 0),
            "for =",
        );
        assert_eq!(check(entry, input).diags, [expected], "{input:?}");
    }
}

/// "Assignment isn't an expression. It's a statement", and a lambda's body can be one.
#[test]
fn an_assignment_where_one_can_stand_is_no_error() {
    let input = concat!(
        "f(() => a = 1)\n",
        "f(() => a += 1, b)\n",
        "f((number n) => a.b = n)\n",
        "f(c: () => a[0] = 1)\n",
        "x = () => a = 1\n",
        "x = Todo { b: () => a = 1 }\n",
        "x = { \"b\": () => a = 1 }\n",
        "if (f(() => a = b)) { a = 1 }\n",
        "while (a == b) { a -= 1 }\n",
        "x = y\n",
        "z = 1\n",
        "x\n  = 1\n",
    );
    assert_parse("assignments_where_one_can_stand", Entry::Body, input, &[]);
    assert_parse(
        "assignments_in_a_tags_handlers",
        Entry::Content,
        "<button on:click=@{() => a = 1} disabled=@{a == 1}>x</button>\n",
        &[],
    );
}
