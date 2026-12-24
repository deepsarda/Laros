//! A `return` that chooses what to show by a test with a word or a sign of another language, as in
//! `return a and b ? <p>…</p> : null`. "Some languages write an operator as a word, or with other
//! characters" (Language specification → Lexical structure → Operators and punctuation), and it's part of
//! the one mistake here: the `if` that the advice writes has Laros's own (Declarations → Components, pages
//! and layouts, rule 8).

use super::returns_that_choose_what_to_show::{
    assert_writes_the_if, assert_writes_the_if_and, bodies_without_a_for,
};

#[test]
fn a_test_with_and_or_or_not_is_written_with_laross_signs() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            ("a and b ? null : <p>x</p>", "if (!(a && b)) { <p>x</p> }"),
            ("a and b ? <p>x</p> : null", "if (a && b) { <p>x</p> }"),
            (
                "a and b ? <p>x</p> : <b>y</b>",
                "if (a && b) { <p>x</p> } else { <b>y</b> }",
            ),
            ("a or b ? null : <p>x</p>", "if (!(a || b)) { <p>x</p> }"),
            ("a or b ? <p>x</p> : null", "if (a || b) { <p>x</p> }"),
            (
                "a or b ? <p>x</p> : <b>y</b>",
                "if (a || b) { <p>x</p> } else { <b>y</b> }",
            ),
            ("not a ? null : <p>x</p>", "if (a) { <p>x</p> }"),
            ("not a ? <p>x</p> : null", "if (!a) { <p>x</p> }"),
            (
                "not a ? <p>x</p> : <b>y</b>",
                "if (!a) { <p>x</p> } else { <b>y</b> }",
            ),
        ],
    );
}

#[test]
fn a_markup_behind_and_is_written_in_an_if() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            ("a and <p>x</p>", "if (a) { <p>x</p> }"),
            ("a and b and <p>x</p>", "if (a && b) { <p>x</p> }"),
            ("not a and <p>x</p>", "if (!a) { <p>x</p> }"),
        ],
    );
}

/// "`a is Circle | Square`" is "`a is Circle || a is Square`", and `x is null` is `x == null`
/// (Expressions → is, rule 1).
#[test]
fn a_test_for_several_types_is_written_as_one_test_for_each() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a is Circle | Square ? <p>x</p> : null",
                "if (a is Circle || a is Square) { <p>x</p> }",
            ),
            (
                "a is Circle | Square ? null : <p>x</p>",
                "if (!(a is Circle || a is Square)) { <p>x</p> }",
            ),
            (
                "a is Circle | Square ? <p>x</p> : <b>y</b>",
                "if (a is Circle || a is Square) { <p>x</p> } else { <b>y</b> }",
            ),
            (
                "a is null or Circle ? <p>x</p> : null",
                "if (a == null || a is Circle) { <p>x</p> }",
            ),
            (
                "a is null or Circle ? null : <p>x</p>",
                "if (!(a == null || a is Circle)) { <p>x</p> }",
            ),
            (
                "a is null or Circle ? <p>x</p> : <b>y</b>",
                "if (a == null || a is Circle) { <p>x</p> } else { <b>y</b> }",
            ),
        ],
    );
}

#[test]
fn a_test_for_a_type_that_holds_another_is_written_as_it_is() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a is List<Todo> ? <p>x</p> : null",
                "if (a is List<Todo>) { <p>x</p> }",
            ),
            (
                "a is List<Todo> ? null : <p>x</p>",
                "if (!(a is List<Todo>)) { <p>x</p> }",
            ),
            (
                "a is List<Todo> ? <p>x</p> : <b>y</b>",
                "if (a is List<Todo>) { <p>x</p> } else { <b>y</b> }",
            ),
        ],
    );
}

/// "`x in tags`, `x not in tags`" are "`tags.has(x)`, `!tags.has(x)`; in a text, `text.includes(x)`", and
/// the advice names both, "unless `xs` is written out: a list's literal gets `has` alone, and a text's gets
/// `includes` alone" (Statements → Statements of other languages).
#[test]
fn a_test_with_in_is_written_with_has_and_names_includes_for_a_text() {
    let holds = [
        ("a in l ? <p>x</p> : null", "if (l.has(a)) { <p>x</p> }"),
        ("a not in l ? null : <p>x</p>", "if (l.has(a)) { <p>x</p> }"),
        ("not a in l ? null : <p>x</p>", "if (l.has(a)) { <p>x</p> }"),
        ("!(a in l) ? null : <p>x</p>", "if (l.has(a)) { <p>x</p> }"),
        (
            "a in l ? <p>x</p> : <b>y</b>",
            "if (l.has(a)) { <p>x</p> } else { <b>y</b> }",
        ),
        ("a in l and <p>x</p>", "if (l.has(a)) { <p>x</p> }"),
        ("a in l && <p>x</p>", "if (l.has(a)) { <p>x</p> }"),
        (
            "b and a in l ? <p>x</p> : null",
            "if (b && l.has(a)) { <p>x</p> }",
        ),
        (
            "a in l && b ? <p>x</p> : null",
            "if (l.has(a) && b) { <p>x</p> }",
        ),
    ];
    let holds_not = [
        ("a in l ? null : <p>x</p>", "if (!l.has(a)) { <p>x</p> }"),
        (
            "a not in l ? <p>x</p> : null",
            "if (!l.has(a)) { <p>x</p> }",
        ),
        (
            "not a in l ? <p>x</p> : null",
            "if (!l.has(a)) { <p>x</p> }",
        ),
        (
            "a not in l ? <p>x</p> : <b>y</b>",
            "if (!l.has(a)) { <p>x</p> } else { <b>y</b> }",
        ),
    ];
    for (choices, in_a_text) in [
        (&holds[..], "l.includes(a)"),
        (&holds_not, "!l.includes(a)"),
    ] {
        let has = in_a_text.replace("includes", "has");
        for (_, meant) in choices {
            assert!(
                meant.contains(&has),
                "{in_a_text} stands for no test of {meant}"
            );
        }
        let more = format!(" In a text, write {in_a_text}.");
        assert_writes_the_if_and(&bodies_without_a_for(), choices, &more);
    }
}

#[test]
fn a_test_with_in_before_a_list_or_a_text_written_out_names_the_one_that_fits() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a in [1, 2] ? <p>x</p> : null",
                "if ([1, 2].has(a)) { <p>x</p> }",
            ),
            (
                "a in [1, 2] ? null : <p>x</p>",
                "if (![1, 2].has(a)) { <p>x</p> }",
            ),
            (
                "a in \"abc\" ? <p>x</p> : null",
                "if (\"abc\".includes(a)) { <p>x</p> }",
            ),
            (
                "a not in \"abc\" ? <p>x</p> : null",
                "if (!\"abc\".includes(a)) { <p>x</p> }",
            ),
        ],
    );
}

/// "`a instanceof Todo`" is "`a is Todo`".
#[test]
fn a_test_with_instanceof_is_written_with_is() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a instanceof B ? <p>x</p> : null",
                "if (a is B) { <p>x</p> }",
            ),
            (
                "a instanceof B ? null : <p>x</p>",
                "if (!(a is B)) { <p>x</p> }",
            ),
            (
                "a instanceof B ? <p>x</p> : <b>y</b>",
                "if (a is B) { <p>x</p> } else { <b>y</b> }",
            ),
        ],
    );
}

/// The words bind as their signs do, and what a word stands for is one part of the test, so the `if` has
/// brackets where `&&` or `!` would take only a half of it.
#[test]
fn a_test_with_several_words_keeps_what_each_of_them_takes() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a or b and c ? null : <p>x</p>",
                "if (!(a || b && c)) { <p>x</p> }",
            ),
            (
                "a and b or c ? null : <p>x</p>",
                "if (!(a && b || c)) { <p>x</p> }",
            ),
            (
                "(a or b) and c ? <p>x</p> : null",
                "if ((a || b) && c) { <p>x</p> }",
            ),
            (
                "not (a or b) ? <p>x</p> : null",
                "if (!(a || b)) { <p>x</p> }",
            ),
            ("not (a or b) ? null : <p>x</p>", "if (a || b) { <p>x</p> }"),
            (
                "not a or b ? null : <p>x</p>",
                "if (!(!a || b)) { <p>x</p> }",
            ),
            (
                "a is Circle and b ? <p>x</p> : null",
                "if (a is Circle && b) { <p>x</p> }",
            ),
            (
                "a is Circle | Square and b ? <p>x</p> : null",
                "if ((a is Circle || a is Square) && b) { <p>x</p> }",
            ),
            (
                "a is Circle | Square && b ? <p>x</p> : null",
                "if ((a is Circle || a is Square) && b) { <p>x</p> }",
            ),
            (
                "b && a is Circle | Square ? null : <p>x</p>",
                "if (!(b && (a is Circle || a is Square))) { <p>x</p> }",
            ),
            (
                "a is null or Circle and b ? <p>x</p> : null",
                "if ((a == null || a is Circle) && b) { <p>x</p> }",
            ),
            (
                "a is Circle | Square and <p>x</p>",
                "if (a is Circle || a is Square) { <p>x</p> }",
            ),
            (
                "a instanceof B && b ? null : <p>x</p>",
                "if (!(a is B && b)) { <p>x</p> }",
            ),
        ],
    );
}

/// "`x is not Admin`" is "`!(x is Admin)`".
#[test]
fn a_test_turned_round_already_is_turned_back_where_its_first_side_is_null() {
    assert_writes_the_if(
        &bodies_without_a_for(),
        &[
            (
                "a is not Circle ? <p>x</p> : null",
                "if (!(a is Circle)) { <p>x</p> }",
            ),
            (
                "a is not Circle ? null : <p>x</p>",
                "if (a is Circle) { <p>x</p> }",
            ),
            (
                "not a is Circle | Square ? <p>x</p> : null",
                "if (!(a is Circle || a is Square)) { <p>x</p> }",
            ),
            (
                "!(a is Circle | Square) ? null : <p>x</p>",
                "if (a is Circle || a is Square) { <p>x</p> }",
            ),
            (
                "a is not null ? <p>x</p> : null",
                "if (a != null) { <p>x</p> }",
            ),
            (
                "a is not null ? null : <p>x</p>",
                "if (a == null) { <p>x</p> }",
            ),
            ("a is null ? null : <p>x</p>", "if (a != null) { <p>x</p> }"),
            (
                "!(a instanceof B) ? null : <p>x</p>",
                "if (a is B) { <p>x</p> }",
            ),
        ],
    );
}
