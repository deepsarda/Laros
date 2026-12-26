//! A map's key is any expression (Language specification → Expressions → Grammar: "`MapEntry =
//! Expression ":" Expression`"), so where a map or a block may follow, the braces hold a map when
//! a `:` follows their first expression, however long it is, and a block when none does.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065},
};
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, assert_errors, assert_parse, at, behind, diag};

/// How many maps, map entries and blocks `checked` holds.
fn maps_entries_blocks(checked: &Checked) -> (usize, usize, usize) {
    (
        checked.count(SyntaxKind::MAP_EXPR),
        checked.count(SyntaxKind::MAP_ENTRY),
        checked.count(SyntaxKind::BLOCK),
    )
}

#[test]
fn a_lambdas_braces_hold_a_map_whatever_its_first_key_is() {
    let checked = assert_parse(
        "maps_with_computed_keys_after_an_arrow",
        Entry::Body,
        concat!(
            "f(() => { Color.Red: 1, Color.Blue: 2 })\n",
            "f(() => { a.b: 1 })\n",
            "f(() => { -1: 1 })\n",
            "f(() => { !a: 1 })\n",
            "f(() => { a + 1: 1 })\n",
            "f(() => { f(a): 1 })\n",
            "f(() => { (a): 1 })\n",
            "f(() => { a[0]: 1 })\n",
            "f(() => { null: 1 })\n",
            "f(() => { 5m: 1 })\n",
            "f(() => { \"a@{b}\": 1 })\n",
            "f(() => { \"a\".trim(): 1 })\n",
            "f(() => { md\"x\": 1 })\n",
            "f(() => { [1]: 1 })\n",
            "f(() => { UserId(\"a\"): 1, UserId(\"b\"): 2 })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (15, 17, 0));
}

/// A lambda's list of parameters stands in parentheses too, and a `=>` follows further right here. But that
/// belongs to the entry's value: the `:` straight behind the first parentheses is the entry's.
#[test]
fn a_key_in_parentheses_is_no_lambdas_list_though_its_value_is_a_lambda() {
    let checked = assert_parse(
        "maps_with_a_key_in_parentheses",
        Entry::Body,
        concat!(
            "m = { (a): (number b) => b }\n",
            "m = { (a): () => f(), (b.c): (number d, Todo e) => { g(d) } }\n",
            "m = { (a): 1 }\n",
            "f(() => { (a): (number b) => b })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (4, 5, 1));
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 5);
}

/// The key holds braces, a `:` or a line break of its own, and the entry's `:` comes after it.
#[test]
fn a_lambdas_braces_hold_a_map_whose_first_key_holds_braces_or_lines() {
    let checked = assert_parse(
        "maps_with_long_keys_after_an_arrow",
        Entry::Body,
        concat!(
            "f(() => { <p>a: b</p>: 1 })\n",
            "f(() => { Point { x: 1 }: 1 })\n",
            "f(() => { { \"a\": 1 }: 1 })\n",
            "f(() => { match (a) { _ => 1 }: 1 })\n",
            "f(() => { (number n) => n: 1 })\n",
            "f(() => { \"\"\"\n",
            "  a\n",
            "  \"\"\": 1 })\n",
            "f(() => { a.b\n",
            "  : 1, })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (8, 8, 0));
}

#[test]
fn an_ifs_branches_an_arms_value_and_an_argument_hold_such_maps_too() {
    let checked = assert_parse(
        "maps_with_computed_keys_elsewhere",
        Entry::Body,
        concat!(
            "Map<Color, number> f = if (a) { Color.Red: 1 } else { Color.Blue: 2 }\n",
            "Map<Color, number> g = match (a) {\n",
            "  1 => { Color.Red: 1 }\n",
            "  2 => if (b) { Color.Red: 1 } else { Color.Blue: 2 }\n",
            "}\n",
            "f(a, { Color.Red: 1, Color.Blue: 2 })\n",
            "f(x: { Color.Red: 1 })\n",
            "if (f({ Color.Red: 1 })) { a() }\n",
            "while (g(a, { \"a\".trim(): 1 })) { a() }\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (9, 10, 2));
}

/// A `:` inside a value of the first statement, or in a later one, isn't a key's.
#[test]
fn braces_whose_first_statement_has_no_colon_after_it_are_a_block() {
    let checked = assert_parse(
        "blocks_that_hold_colons",
        Entry::Body,
        concat!(
            "f(() => { save() })\n",
            "f(() => { a = 1 })\n",
            "f(() => { log.info(\"a: b\"); c() })\n",
            "f(() => { number a = 1; b(a) })\n",
            "f(() => { <p>a: b</p> })\n",
            "f(() => { g({ \"a\": 1 }) })\n",
            "f(() => { return a })\n",
            "f(() => { if (a) { b(c: 1) } })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 9));
}

/// The error right behind the `:` that ends at byte `end`.
fn no_value(end: usize) -> Diag {
    diag(
        S065::Value {
            sign: ":",
            what: NoteId::MissingValue,
        },
        end..end,
        "",
    )
}

/// The first entry says it's a map, so what breaks after it is a map's mistake.
#[test]
fn what_breaks_after_the_first_entry_is_an_error_of_the_map() {
    let input = concat!(
        "f(() => { a.b: 1; save() })\n",
        "f(() => { a.b: 1 c.d: 2 })\n",
        "f(() => { a.b: })\n",
        "g()\n",
    );
    let checked = assert_parse(
        "broken_maps_with_computed_keys",
        Entry::Body,
        input,
        &[
            diag(
                S020::Instead {
                    right: ",",
                    wrong: ";",
                },
                at(input, ";", 0),
                ";",
            )
            .safe(","),
            diag(
                S020::Comma {
                    place: NoteId::AfterWord.with(["1"]),
                },
                behind(input, "1", 1),
                "",
            )
            .safe(","),
            no_value(at(input, "a.b:", 2).end),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
}

/// "The postfix `?` passes a failure up" (Expressions → Operators), and a key may end with one, so in
/// a map the `:` after it is the entry's.
#[test]
fn a_question_mark_before_an_entrys_colon_belongs_to_its_key() {
    let checked = assert_parse(
        "maps_with_keys_that_pass_a_failure_up",
        Entry::Body,
        "x = { \"c\": 1, a? : 2, b ?: 3 }\nx = {\n  a?: 1\n}\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (2, 4, 0));

    let input = "x = { \"c\": 1, a?: }\nz = 1\n";
    let expected = no_value(at(input, "a?:", 0).end);
    let checked = assert_errors(Entry::Body, input, &[expected]);
    assert_eq!(maps_entries_blocks(&checked), (1, 2, 0));
}

/// The braces of an argument hold entries or fields by name, so an item with no `:` lacks it, also where a
/// lambda's block would hold a call.
#[test]
fn a_call_in_an_arguments_braces_is_a_key_without_its_value() {
    let input = "f({ save() })\ng()\n";
    let expected = diag(
        S020::Colon {
            place: NoteId::Here,
        },
        behind(input, "save()", 0),
        "",
    );
    let checked = assert_errors(Entry::Body, input, &[expected]);
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
}

fn cant_start(input: &str, text: &str, nth: usize) -> Diag {
    diag(
        S020::Leftover {
            found: NoteId::This,
        },
        at(input, text, nth),
        text,
    )
    .not_safe("")
}

/// The braces of an `if` that is a statement, and those whose first item is a statement, are a
/// block's, so an entry in them is broken text.
#[test]
fn an_entry_in_a_block_is_one_error_at_its_colon() {
    let input = concat!(
        "f(() => { a(); b: 1 })\n",
        "if (a) { Color.Red: 2 }\n",
        "f(() => { a = b: 3 })\n",
        "g()\n",
    );
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            cant_start(input, ": 1", 0),
            cant_start(input, ": 2", 0),
            cant_start(input, ": 3", 0),
        ],
    );
    assert_eq!(maps_entries_blocks(&checked), (0, 0, 3));
}

/// Every bracket the end of the text left open is an error of its own, in text order, on a line of its own.
#[test]
fn a_map_and_a_call_that_the_lines_below_never_close_are_an_error_each() {
    let input = "function void f() {\n  f(\n    () => { a.b: 1\n}\n";
    let call = at(input, "f(\n", 0).end - 2;
    let map = at(input, "{ a.b: 1", 0);
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S021::BracketSomeLinesAbove {
                    open: "(",
                    close: ")",
                    line: "4",
                },
                call..call + 1,
                "(",
            ),
            diag(
                S021::Bracket {
                    open: "{",
                    close: "}",
                },
                map.start..map.start + 1,
                "{",
            )
            .safe_over(map.end..map.end, "}"),
        ],
    );
}
