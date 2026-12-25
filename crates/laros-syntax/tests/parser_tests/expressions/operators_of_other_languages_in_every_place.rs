//! Every operator between two values that Laros has none of, in every place a value stands. Each of
//! JavaScript's "is one compile error, whose fix is the table's right column", and where another
//! language's word or sign "stands as the operator, it's one compile error there" (Language
//! specification → Lexical structure → Operators and punctuation). "A line that starts with a token
//! that only ever continues what came before it continues the line above", a binary operator among
//! them (Statements and line breaks, rule 2), so each is that one error on the line below too.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Each operator, its right side after an `a`, and its error.
pub(super) fn operators() -> Vec<(&'static str, &'static str, Diag)> {
    let bitwise = |op: &'static str, name: &str, function: &str| {
        let message = format!("`{op}` is JavaScript's {name} operator, which Laros doesn't have");
        let fix = if matches!(op, "&" | "|") {
            format!("Write math.{function}(a, b) for whole numbers, or a {op}{op} b for booleans.")
        } else {
            format!("Write math.{function}(a, b).")
        };
        let code = if matches!(op, "&" | "|") {
            Code::S058
        } else {
            Code::S057
        };
        (op, "b", diag(code, 0..0, op, &message, &fix))
    };
    let strict = |op: &'static str, instead: &str| {
        let message = format!("`{op}` is JavaScript's. Laros's `{instead}` always compares values");
        let fix = format!("Write a {instead} b.");
        let error = diag(Code::S014, 0..0, op, &message, &fix).safe(instead);
        (op, "b", error)
    };
    let foreign = |op: &'static str, right: &'static str, fix: &str| {
        let message = format!("Laros has no `{op}`");
        (op, right, diag(Code::S149, 0..0, op, &message, fix))
    };
    let written = |op: &'static str, right: &'static str, instead: &str| {
        let (op, right, error) = foreign(op, right, &format!("Write `{instead}` instead."));
        (op, right, error.safe(instead))
    };
    let power = "`**` is JavaScript's, and Laros has no exponent operator";
    vec![
        bitwise("<<", "shift", "shiftLeft"),
        bitwise(">>", "shift", "shiftRight"),
        bitwise(">>>", "shift", "shiftRightUnsigned"),
        bitwise("^", "bitwise XOR", "bitXor"),
        bitwise("&", "bitwise AND", "bitAnd"),
        bitwise("|", "bitwise OR", "bitOr"),
        (
            "**",
            "b",
            diag(Code::S056, 0..0, "**", power, "Write math.pow(a, b)."),
        ),
        strict("===", "=="),
        strict("!==", "!="),
        written("and", "b", "&&"),
        written("or", "b", "||"),
        written("instanceof", "B", "is"),
        written("<>", "b", "!="),
        written("?:", "b", "??"),
        foreign("in", "b", "Write b.has(a). In a text, write b.includes(a)."),
        foreign(
            "not in",
            "b",
            "Write !b.has(a). In a text, write !b.includes(a).",
        ),
        foreign(
            "as",
            "B",
            "Remove `as B` where the value has that type. To test whether it does, use `is` or `match`.",
        ),
    ]
}

/// Texts with `§` where a value stands.
pub(super) const PLACES: [(Entry, &str); 37] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "number x = §\nz = 1\n"),
    (Entry::Body, "x += §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "c()\n§\nz = 1\n"),
    (Entry::Body, "if (§) { d() }\nz = 1\n"),
    (
        Entry::Body,
        "if (c) { d() } else if (§) { e() } else { f() }\nz = 1\n",
    ),
    (Entry::Body, "while (§) { d() }\nz = 1\n"),
    (Entry::Body, "for (Todo t of §) { d() }\nz = 1\n"),
    (Entry::Body, "match (§) { _ => c() }\nz = 1\n"),
    (
        Entry::Body,
        "x = match (c) {\n  1 => §\n  _ => d\n}\nz = 1\n",
    ),
    (Entry::Body, "x = if (c) § else d\nz = 1\n"),
    (Entry::Body, "x = if (c) d else §\nz = 1\n"),
    (Entry::Body, "f(§)\nz = 1\n"),
    (Entry::Body, "f(c, §, d)\nz = 1\n"),
    (Entry::Body, "f(c: §, d: 1)\nz = 1\n"),
    (Entry::Body, "x = [c, §, d]\nz = 1\n"),
    (Entry::Body, "x = { \"c\": §, \"d\": 1 }\nz = 1\n"),
    (Entry::Body, "x = Todo {\n  c: §\n  d: 1\n}\nz = 1\n"),
    (Entry::Body, "x = (§)\nz = 1\n"),
    (Entry::Body, "x = !(§)\nz = 1\n"),
    (Entry::Body, "x = l[§]\nz = 1\n"),
    (Entry::Body, "x = () => §\nz = 1\n"),
    (Entry::Body, "f(() => §, 1)\nz = 1\n"),
    (Entry::Body, "f(() => { c(); § })\nz = 1\n"),
    (Entry::Body, "x = \"c ${§} d\"\nz = 1\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=@{§}>x</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=\"c @{§} d\">x</p>\n<i>z</i>\n"),
    (Entry::Content, "@if (§) { <p>x</p> }\n<i>z</i>\n"),
    (Entry::Content, "@match (§) { _ => <p>x</p> }\n<i>z</i>\n"),
    (
        Entry::Content,
        "@for (Todo t of §; key t.id) { <p>x</p> }\n<i>z</i>\n",
    ),
    (Entry::File, "number x = §\nrecord Below { string s }\n"),
    (
        Entry::File,
        "export number x = §\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "record R {\n  number n = §\n  string s\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "function void g(number n = §, number m) { }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "store S {\n  number n = §\n  string s = \"\"\n}\nrecord Below { string s }\n",
    ),
];

/// Asserts that `a op right`, with `before` and `after` around the operator, is that operator's one
/// error in every place.
#[track_caller]
fn assert_one_error_in_every_place(before: &str, after: &str) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let over_lines = before.contains('\n') || after.contains('\n');
    for (entry, text) in PLACES {
        // The code in a string's `${ }`, or in a quoted value's `@{ }`, stands on one line.
        if over_lines && (text.contains("${") || text.contains("\"c @{")) {
            continue;
        }
        for (op, right, error) in operators() {
            // A `|` between an arm and the next is a pattern's, and the advice about `as` quotes it
            // with its type, on one line.
            if (op == "|" && over_lines && text.contains("_ => d"))
                || (op == "as" && after.contains('\n'))
            {
                continue;
            }
            all += 1;
            wrong.extend(differs(
                (entry, text),
                &format!("a{before}{op}{after}{right}"),
                "a == b",
                |start| {
                    let at = start + 1 + before.len();
                    Diag {
                        at: at..at + op.len(),
                        ..error.clone()
                    }
                },
            ));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn an_operator_of_another_language_is_one_error_at_it_in_every_place_a_value_stands() {
    assert_one_error_in_every_place(" ", " ");
}

#[test]
fn an_operator_of_another_language_at_a_lines_start_continues_the_line_above() {
    assert_one_error_in_every_place("\n    ", " ");
}

#[test]
fn an_operator_of_another_language_at_a_lines_end_continues_on_the_line_below() {
    assert_one_error_in_every_place(" ", "\n    ");
}

/// The four that only other languages have, in the values they're written in.
#[test]
fn a_membership_test_an_inequality_and_an_elvis_operator_of_another_language_read_whole() {
    for (name, line, op, fix, safe) in [
        (
            "in_between_members",
            "if (c.d in e.f) { g() }",
            "in",
            "Write e.f.has(c.d). In a text, write e.f.includes(c.d).",
            None,
        ),
        (
            "in_before_a_list",
            "while (c in [1, 2]) { e() }",
            "in",
            "Write [1, 2].has(c).",
            None,
        ),
        (
            "not_in_before_a_name",
            "if (c not in d) { e() }",
            "not in",
            "Write !d.has(c). In a text, write !d.includes(c).",
            None,
        ),
        (
            "less_than_and_greater_than",
            "if (c <> d) { e() }",
            "<>",
            "Write `!=` instead.",
            Some("!="),
        ),
        (
            "question_mark_and_colon",
            "x = c.d ?: \"e\"",
            "?:",
            "Write `??` instead.",
            Some("??"),
        ),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        let spaced = at(&input, &format!(" {op} "), 0);
        let error = diag(
            Code::S149,
            spaced.start + 1..spaced.end - 1,
            op,
            &format!("Laros has no `{op}`"),
            fix,
        );
        let expected = match safe {
            Some(safe) => error.safe(safe),
            None => error,
        };
        assert_parse(name, Entry::Body, &input, &[expected]);
    }
}

/// `in` and `<>` compare, so they bind tighter than `&&` and looser than `+`, as `==` does, and `?:`
/// is `??` (Expressions → Precedence).
#[test]
fn operators_of_other_languages_group_as_the_ones_they_stand_for() {
    let input = concat!(
        "x = a && b in c || d\n",
        "x = a + 1 <> b && c\n",
        "x = !a ?: b\n  ?: c\n",
        "x = a.b not in c.d\n",
        "y = 2\n",
    );
    let error = |op: &str, nth, fix: &str| {
        let message = format!("Laros has no `{op}`");
        diag(Code::S149, at(input, op, nth), op, &message, fix)
    };
    assert_parse(
        "operators_of_other_languages_beside_others",
        Entry::Body,
        input,
        &[
            error("in", 0, "Write c.has(b). In a text, write c.includes(b)."),
            error("<>", 0, "Write `!=` instead.").safe("!="),
            error("?:", 0, "Write `??` instead.").safe("??"),
            error("?:", 1, "Write `??` instead.").safe("??"),
            error(
                "not in",
                0,
                "Write !c.d.has(a.b). In a text, write !c.d.includes(a.b).",
            ),
        ],
    );
}

/// "None of the words is a keyword, so a value or a function of yours may have the name", and a line
/// that is whole with it is a statement of its own.
#[test]
fn a_line_that_uses_one_of_the_words_as_a_name_is_a_statement_of_its_own() {
    for word in ["in", "not", "and", "or", "as", "instanceof"] {
        for line in ["§", "§ = 1", "§ += 1", "§(b)", "§.b()", "§[0] = 1", "§ - 1"] {
            let line = line.replace('§', word);
            let input = format!("x = a\n{line}\ny = 1\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [], "{input:?}");
            let lines: Vec<String> = checked
                .root()
                .children()
                .map(|statement| statement.text().to_string())
                .collect();
            assert_eq!(lines, ["x = a", &line, "y = 1"], "{input:?}");
        }
    }
}

/// A parenthesis after the operator holds its right side, and is no call of a function `in`.
#[test]
fn the_right_side_of_an_operator_of_another_language_may_be_in_parentheses() {
    let input = concat!(
        "x = a <>(b)\n",
        "x = a in (b || c)\n",
        "x = a in b || c\n",
        "x = { a?: 1, b: c ?: 2 }\n",
        "y = 2\n",
    );
    let error = |op: &str, nth, fix: &str| {
        let message = format!("Laros has no `{op}`");
        diag(Code::S149, at(input, op, nth), op, &message, fix)
    };
    assert_parse(
        "operators_of_other_languages_before_parentheses",
        Entry::Body,
        input,
        &[
            error("<>", 0, "Write `!=` instead.").safe("!="),
            error(
                "in",
                0,
                "Write (b || c).has(a). In a text, write (b || c).includes(a).",
            ),
            error("in", 1, "Write b.has(a). In a text, write b.includes(a)."),
            // The first `?:` is a key's `?` and the entry's `:`.
            error("?:", 1, "Write `??` instead.").safe("??"),
        ],
    );
}

/// On a line of its own a word is a name like any other, whatever the line below holds.
#[test]
fn a_word_alone_on_its_line_below_a_value_is_a_statement_of_its_own() {
    for word in ["in", "not", "and", "or", "as", "instanceof"] {
        let input = format!("x = a\n{word}\nb\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        let lines: Vec<String> = checked
            .root()
            .children()
            .map(|statement| statement.text().to_string())
            .collect();
        assert_eq!(lines, ["x = a", word, "b"], "{input:?}");
    }
}
