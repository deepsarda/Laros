//! `:=` is how Go and Python give a variable a value, and in a value's place it's the mistake a `=`
//! is there: "A `=` after a value, where no assignment can stand, is one error, and its advice is
//! what's written there in Laros" (Language specification → Expressions, rule 2). In a condition it
//! declares the variable it tests, like `if (let user = find())`.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S059, S065, S103, S149},
};

use super::equals_signs_after_a_value::Meant::{
    Argument, Comparison, Field, LoneField, MapEntry, Value,
};
use super::equals_signs_after_a_value::{Meant, PLACES, no_assignment, repaired, sides};
use super::missing;
use crate::around::{assert_none, differs};
use crate::statements::declarations_in_a_condition::no_declaration;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Values of a variable, with the type that they show, if they do.
const VALUES: [(&str, Option<&str>); 12] = [
    ("1", Some("number")),
    ("\"c\"", Some("string")),
    ("true", Some("boolean")),
    ("false", Some("boolean")),
    ("[1, 2]", Some("List<number>")),
    ("[\"c\"]", Some("List<string>")),
    ("f()", None),
    ("f(1)", None),
    ("b", None),
    ("b.c", None),
    ("1 == b", Some("boolean")),
    ("1 + b", None),
];

/// The error at the `:=` of `left := right`, which starts at `start`: a `=`'s, over both characters.
/// What it gives a variable is that variable's declaration, which in Laros has a type: "Laros has no
/// `:=`", `number a = 1` (Declarations → Scope, the table of types and names written as in another
/// language). So the advice for one is that line, whole where the value is a literal, and otherwise with
/// `…` for the value, and for a type that would be a guess.
fn no_colon_equals(meant: Meant, start: usize, left: &str, right: &str) -> Diag {
    let equals = no_assignment(meant, start, left, "=", right);
    let fix = if meant != Value || left.contains(['.', '[']) {
        equals.fix
    } else {
        let value = VALUES.iter().find(|(value, _)| *value == right);
        match value.expect("a value of the table").1 {
            Some(ty) if !right.contains("==") => {
                format!(
                    "Write `{ty} {left} = {right}` on a line of its own, and use `{left}` here."
                )
            }
            ty => {
                let ty = ty.unwrap_or("…");
                format!(
                    "Write it on a line of its own with its type, like `{ty} {left} = …`, and use `{left}` here."
                )
            }
        }
    };
    Diag {
        at: equals.at.start..equals.at.end + 1,
        text: ":=".to_owned(),
        fix,
        ..equals
    }
}

#[test]
fn a_colon_equals_after_a_value_is_the_one_error_of_an_equals_sign_there() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant == Comparison {
            continue;
        }
        for &(left, right) in sides(meant) {
            for after in [" ", "\n    "] {
                // The code in a string's `@{ }`, or in a quoted value's `@{ }`, stands on one line.
                if after != " " && (text.contains("\"c @{") || text.contains("\"a @{")) {
                    continue;
                }
                all += 1;
                wrong.extend(differs(
                    (entry, text),
                    &format!("{left} :={after}{right}"),
                    &repaired(meant, left, right),
                    |start| no_colon_equals(meant, start, left, right),
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn a_colon_equals_in_a_values_place_is_told_to_declare_its_variable_with_the_values_type() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant != Value {
            continue;
        }
        for (right, _) in VALUES {
            all += 1;
            let written = format!("a := {right}");
            wrong.extend(differs((entry, text), &written, "a", |start| {
                no_colon_equals(Value, start, "a", right)
            }));
        }
    }
    assert_none(&wrong, all);
}

/// Only a variable can be declared: `a.b` and `a[0]` are given a value. Either's value goes on to the
/// end of the condition, a `&&` after it included, so no place here has an operator after it.
#[test]
fn a_colon_equals_in_a_condition_declares_a_variable_or_gives_a_member_a_value() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if meant != Comparison || text.contains("§ &&") || text.contains("§ ||") {
            continue;
        }
        for (left, right) in [
            ("a", "f(1)"),
            ("a", "b.c && d"),
            ("a.b", "\"c\""),
            ("a[0]", "1"),
        ] {
            let declares = left == "a";
            // What stands before a `&&` isn't given a value with the member after it.
            if !declares && text.contains("&& §") {
                continue;
            }
            all += 1;
            let written = format!("{left} := {right}");
            wrong.extend(differs((entry, text), &written, left, |start| {
                if declares {
                    no_declaration(start, &written, left)
                } else {
                    no_colon_equals(Value, start, left, right)
                }
            }));
        }
    }
    assert_none(&wrong, all);
}

/// A `{` after a `=>`, an `if`'s condition or an `else` "opens a block, unless what's inside it is a
/// map's entries", and "an entry, `key: value`" has its `:` with no `=`. So a `:=` there stands in a
/// statement, which declares its variable.
#[test]
fn a_colon_equals_in_a_block_that_gives_a_value_is_told_to_declare_its_variable() {
    let places = [
        "x = match (c) {\n  3 => { § }\n  _ => d\n}\nz = 1\n",
        "match (c) {\n  3 => { § }\n  _ => d()\n}\nz = 1\n",
        "x = () => { § }\nz = 1\n",
        "f(() => { § }, 1)\nz = 1\n",
        "f(() => {\n  §\n  g()\n})\nz = 1\n",
        "if (c) { § }\nz = 1\n",
        "x = if (c) { § } else { d }\nz = 1\n",
        "x = if (c) { d } else { § }\nz = 1\n",
    ];
    let mut wrong = Vec::new();
    let declarations = [
        ("y := 2", "number y = 2"),
        ("y := \"c\"", "string y = \"c\""),
        ("y := true", "boolean y = true"),
    ];
    for text in places {
        for (written, right) in declarations {
            wrong.extend(differs((Entry::Body, text), written, right, |start| {
                diag(
                    S149 {
                        word: ":=",
                        fix: NoteId::WriteType.with([right]),
                    },
                    start + 2..start + 4,
                    ":=",
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * declarations.len());
}

/// Behind a `=` or a `return` and in a list, braces hold fields in Laros, and so do those with a field
/// beside the `:=`, wherever they stand. Only the second kind has an edit: "Lone braces … may be meant
/// as a block". Alone in an argument's braces, the advice is a lambda
/// (`statements_in_an_arguments_braces`).
#[test]
fn a_colon_equals_in_braces_that_hold_fields_is_told_to_write_a_colon() {
    let mut wrong = Vec::new();
    let places = [
        (LoneField, "x = { § }\nz = 1\n"),
        (LoneField, "Map<string, number> x = { § }\nz = 1\n"),
        (LoneField, "return { § }\n"),
        (LoneField, "x = [{ § }, b]\nz = 1\n"),
        (Field, "x = { c: 1, § }\nz = 1\n"),
        (Field, "return { §, c: 1 }\n"),
        (Field, "f({ c: 1, § })\nz = 1\n"),
        (Field, "while (f({ c: 1, § })) { g() }\nz = 1\n"),
        (Field, "x = if (c) f({ c: 1, § }) else d\nz = 1\n"),
        (Field, "if (f(Todo { § })) { g() }\nz = 1\n"),
    ];
    for (meant, text) in places {
        wrong.extend(differs((Entry::Body, text), "y := 2", "y: 2", |start| {
            no_colon_equals(meant, start, "y", "2")
        }));
    }
    assert_none(&wrong, places.len());
}

/// What stands in parentheses ends at "a `{` … that follows the brackets" (Compiler → 10. The front end
/// → The parser → Recovery, item 1), so a condition with no `)` has one error there, and its block's
/// statement has its own.
#[test]
fn a_colon_equals_in_the_block_after_an_unclosed_condition_declares_its_variable() {
    let input = "if (f( {\n  y := 2 }\nz = 1\n";
    assert_parse(
        "colon_equals_after_an_unclosed_condition",
        Entry::Body,
        input,
        &[
            missing(at(input, "f(", 0).end, "`)`", "`{`"),
            diag(
                S149 {
                    word: ":=",
                    fix: NoteId::WriteType.with(["number y = 2"]),
                },
                at(input, ":=", 0),
                ":=",
            ),
        ],
    );
}

#[test]
fn the_trees_of_colon_equals_in_a_values_place() {
    let input = concat!(
        "g(b := 1)\n",
        "x = Todo { c := 1 }\n",
        "x = { \"d\" := 1 }\n",
        "x = (h := 1)\n",
        "x = [i := 1]\n",
        "x = j := 1\n",
        "while ((k := f()) != null) { g() }\n",
        "if (l := f()) { g(l) }\n",
        "return m := 1\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    assert_parse(
        "colon_equals_in_a_values_place",
        Entry::Body,
        input,
        &[
            no_colon_equals(Argument, start("b :="), "b", "1"),
            no_colon_equals(Field, start("c :="), "c", "1"),
            no_colon_equals(MapEntry, start("\"d\" :="), "\"d\"", "1"),
            no_colon_equals(Value, start("h :="), "h", "1"),
            no_colon_equals(Value, start("i :="), "i", "1"),
            no_colon_equals(Value, start("j :="), "j", "1"),
            no_colon_equals(Value, start("k :="), "k", "f()"),
            no_declaration(start("l :="), "l := f()", "l"),
            no_colon_equals(Value, start("m :="), "m", "1"),
        ],
    );
}

/// `x = y = 1` "is one error" however long the chain: the last sign's, whose side is the first to
/// write above. A `:=` anywhere in it "gives the same error", and `c && a := 1` gives a value to a
/// variable inside a value.
#[test]
fn a_chain_with_a_colon_equals_is_one_error_at_its_last_sign() {
    let mut wrong = Vec::new();
    let chains = [
        ("x = y = §\nz = 1\n", Value, "a", ":=", "1"),
        ("x = y := §\nz = 1\n", Value, "a", "=", "1"),
        ("x = y := §\nz = 1\n", Value, "a", ":=", "1"),
        ("return x := §\n", Value, "a", ":=", "\"c\""),
        ("number x = y := §\nz = 1\n", Value, "a", ":=", "f(1)"),
        ("if (x = §) { g() }\nz = 1\n", Value, "a", ":=", "1"),
        ("x = !§\nz = 1\n", Value, "a", ":=", "b"),
        ("x = y = c && !§\nz = 1\n", Value, "a", ":=", "1"),
        ("x = y := c && §\nz = 1\n", Value, "a", ":=", "1"),
        ("c && §\nz = 1\n", Value, "a", ":=", "1"),
        ("x = y := §\nz = 1\n", Comparison, "1", "=", "2"),
        ("x = y := §\nz = 1\n", Comparison, "1", ":=", "2"),
        ("x = y := c && a := §\nz = 1\n", Comparison, "1", "=", "2"),
    ];
    for (text, meant, left, op, right) in chains {
        let start = text.find('§').expect("a place for the last one");
        let input = text.replace('§', &format!("{left} {op} {right}"));
        let expected = if op == ":=" && meant == Value {
            no_colon_equals(meant, start, left, right)
        } else {
            no_assignment(meant, start, left, op, right)
        };
        let found = check(Entry::Body, &input).diags;
        if found != [expected] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, chains.len());
}

/// What `:=` gives a value may have a mistake of its own, and so may what stands around it.
#[test]
fn a_colon_equals_beside_another_mistake_is_still_an_error() {
    let input = concat!(
        "x = (y :=\n  (a := 1))\n",
        "if (y := b = 1) { g() }\n",
        "x = c ?\n  y := 1 : 2\n",
        "x = y :=\n  (d) => b\n",
        "x = { e: 1, c && y := 2 }\n",
        "x = (a.b\n  .c := 2)\n",
        "z = 1\n",
    );
    let start = |text: &str| at(input, text, 0).start;
    // Neither value shows its type.
    let with_no_type = |text: &str| no_colon_equals(Value, start(text), "y", "b");
    assert_parse(
        "colon_equals_beside_another_mistake",
        Entry::Body,
        input,
        &[
            with_no_type("y :=\n  (a"),
            no_colon_equals(Value, start("a := 1"), "a", "1"),
            // Its text holds the assignment, so it stands for the error of that too.
            no_declaration(start("y := b"), "y := b = 1", "y"),
            diag(
                S059 {
                    instead: "if (c) … else 2",
                },
                at(input, "?", 0),
                "?",
            ),
            no_colon_equals(Value, start("y := 1 :"), "y", "1"),
            with_no_type("y :=\n  (d"),
            diag(
                S103 {
                    name: "d",
                    what: NoteId::Type,
                    fix: NoteId::WriteItBeforeTheName.with(["string d"]),
                },
                at(input, "(d", 0).start + 1..at(input, "(d", 0).end,
                "d",
            ),
            no_colon_equals(MapEntry, start("c && y"), "c && y", "2"),
            // A line break in the code quoted is one space.
            Diag {
                fix: "Write a.b .c = 2 on a line of its own, and use `a.b .c` here.".to_owned(),
                ..no_colon_equals(Value, start(".c :="), ".c", "2")
            },
        ],
    );
}

/// "A value missing at a line's end is one error there, after the `=` or the operator": what's
/// written is a `:=`, and without its `=` a `:` would be left.
#[test]
fn a_value_missing_after_a_colon_equals_names_the_colon_equals() {
    let mut wrong = Vec::new();
    let texts = [
        "x = (y :=)\nz = 1\n",
        "x = [y :=]\nz = 1\n",
        "x = l[y :=]\nz = 1\n",
        "x = (f() :=)\nz = 1\n",
        "x = y :=\nz = 1\n",
        "x = y = a :=\nz = 1\n",
        "number x = y :=\nz = 1\n",
        "return y :=\nz = 1\n",
    ];
    for input in texts {
        let end = at(input, ":=", 0).end;
        let expected = diag(
            S065 {
                sign: ":=",
                what: NoteId::MissingValue,
            },
            end..end,
            "",
        );
        let diags = check(Entry::Body, input).diags;
        if diags != [expected] {
            wrong.push(format!("{input:?}\n  {diags:?}"));
        }
    }
    assert_none(&wrong, texts.len());

    // In a condition it declares a variable, so the `:=` itself comes first on the line.
    let input = "if (y :=) { g() }\nz = 1\n";
    let no_sign = diag(
        S149 {
            word: ":=",
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("… y")]),
        },
        at(input, ":=", 0),
        ":=",
    );
    assert_eq!(check(Entry::Body, input).diags, [no_sign]);
}
