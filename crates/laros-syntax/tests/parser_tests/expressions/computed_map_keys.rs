//! A map's key is any expression (Language specification → Expressions → Grammar: "`MapEntry =
//! Expression ":" Expression`"), so where a map or a block may follow, the braces hold a map when
//! a `:` follows their first expression, however long it is, and a block when none does.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, assert_parse, at, diag};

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
            "f(() => { \"a${b}\": 1 })\n",
            "f(() => { \"a\".trim(): 1 })\n",
            "f(() => { md\"x\": 1 })\n",
            "f(() => { [1]: 1 })\n",
            "f(() => { UserId(\"a\"): 1, UserId(\"b\"): 2 })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (15, 17, 0));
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
            "f(() => { if (a) 1 else 2: 1 })\n",
            "f(() => { (number n) => n: 1 })\n",
            "f(() => { \"\"\"\n",
            "  a\n",
            "  \"\"\": 1 })\n",
            "f(() => { a.b\n",
            "  : 1, })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (9, 9, 0));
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

fn expected(found_at: usize, found: &str, needs: &str) -> Diag {
    diag(
        Code::S020,
        found_at..found_at + found.len(),
        found,
        &format!("expected {needs}, found `{found}`"),
        &format!("Add {needs} here."),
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
            expected(at(input, ";", 0).start, ";", "`,` or `}`"),
            expected(at(input, "c.d", 0).start, "c", "`,` or `}`"),
            diag(
                Code::S065,
                at(input, "}", 2),
                "}",
                "a value is missing after `:`",
                "Write the value, or remove the `:`.",
            ),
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
    let expected = diag(
        Code::S065,
        at(input, "}", 0),
        "}",
        "a value is missing after `:`",
        "Write the value, or remove the `:`.",
    );
    let checked = assert_parse(
        "key_that_passes_a_failure_up_with_no_value",
        Entry::Body,
        input,
        &[expected],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 2, 0));
}

/// The braces of an argument hold entries or fields by name, never statements, so an item with no
/// `:` lacks it. A name alone stands for a field and its value in JavaScript, and a call is a
/// statement that a lambda's block would hold, so the advice writes the whole of what was meant,
/// and the tree is the one of that.
#[test]
fn an_arguments_braces_without_a_colon_are_one_error_and_read_as_what_was_meant() {
    let input = "f({ a })\nf({ a, b })\nf({ save() })\ng()\n";
    let no_colon = |found: &str, start: usize, right: &str| Diag {
        fix: format!("Write `{right}` instead."),
        ..expected(start, found, "`:`")
    };
    let checked = assert_parse(
        "maps_without_a_colon",
        Entry::Body,
        input,
        &[
            no_colon("}", at(input, "}", 0).start, "{ a: a }"),
            no_colon(",", at(input, ",", 0).start, "{ a: a, b: b }"),
            no_colon("}", at(input, "}", 2).start, "() => { save() }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 3);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1);
    assert_eq!(maps_entries_blocks(&checked), (0, 0, 1));
}

fn cant_start(input: &str, text: &str, nth: usize) -> Diag {
    diag(
        Code::S077,
        at(input, text, nth),
        text,
        &format!("`{text}` can't start a statement"),
        "Remove it, or complete the statement it belongs to.",
    )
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
    let checked = assert_parse(
        "entries_in_a_block",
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

/// Every bracket the end of the text left open is an error of its own, in text order.
#[test]
fn a_map_and_a_call_that_the_lines_below_never_close_are_an_error_each() {
    let input = "function void f() {\n  f(() => { a.b: 1\n}\n";
    let never_closed = |start: usize, open: &str, fix: &str| {
        diag(
            Code::S021,
            start..start + 1,
            open,
            &format!("this `{open}` is never closed"),
            fix,
        )
    };
    assert_parse(
        "map_with_a_computed_key_left_open",
        Entry::File,
        input,
        &[
            never_closed(at(input, "f(() ", 0).start + 1, "(", "Close it with `)`."),
            never_closed(at(input, "{ a.b", 0).start, "{", "Close it with `}`."),
        ],
    );
}
