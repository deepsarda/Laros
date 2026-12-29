//! Where either an expression or a block may follow, directly after `=>`, after an `if`'s
//! condition and after `else`, a `{` opens a block, unless what's inside it is a map's entries
//! (Language specification → Expressions: "An entry, `key: value`, can't start a statement, so
//! the compiler knows which it's reading by the first `:`"). Each map below parses as a map with
//! no error, and each block beside it as a block.

use laros_syntax::SyntaxKind;

use crate::{Checked, Entry, assert_parse, check};

/// How many maps, map entries and blocks `checked` holds.
fn maps_entries_blocks(checked: &Checked) -> (usize, usize, usize) {
    (
        checked.count(SyntaxKind::MAP_EXPR),
        checked.count(SyntaxKind::MAP_ENTRY),
        checked.count(SyntaxKind::BLOCK),
    )
}

/// The spec's own line: the `if`'s branch is a map of one entry. The `else {}` is empty, which
/// is a map only where a `Map` is expected, so which it is waits for the types; it's no error.
#[test]
fn an_ifs_branch_of_entries_is_a_map() {
    let checked = assert_parse(
        "map_after_if_condition",
        Entry::Body,
        "Map<string, number> ages = if (known) { \"Asha\": 21 } else {}\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 1);
}

#[test]
fn an_elses_branch_of_entries_is_a_map() {
    let checked = assert_parse(
        "map_after_else",
        Entry::Body,
        "x = if (k) 1 else { \"a\": 1 }\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
}

#[test]
fn an_arms_value_of_entries_is_a_map() {
    let checked = assert_parse(
        "map_after_arm_arrow",
        Entry::Body,
        "x = match (k) { _ => { \"a\": 1 } }\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
}

/// The spec's lambda: `(Task t) => { "id": t.id }` returns a map of one entry. `() => {}` is
/// empty braces, a map where a `Map` is expected and a block anywhere else, which the parser
/// can't tell, so it's neither yet.
#[test]
fn a_lambdas_body_of_entries_is_a_map_and_empty_braces_are_neither_map_nor_block() {
    let checked = assert_parse(
        "map_after_lambda_arrow",
        Entry::Body,
        "f((Task t) => { \"id\": t.id })\ng(() => {})\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 1);
}

/// The same places with a statement inside the braces read a block: an `if`'s, an `else`'s, an
/// arm's and a lambda's.
#[test]
fn the_same_places_with_a_statement_inside_are_blocks() {
    let checked = assert_parse(
        "blocks_where_a_map_could_be",
        Entry::Body,
        concat!(
            "if (k) { g() }\n",
            "if (k) { g() } else { h() }\n",
            "match (k) { _ => { g() } }\n",
            "f(() => { g() })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (0, 0, 5));
}

/// Empty braces where an `if`'s value or an arm's goes are neither yet: the types decide, as for
/// the lambda's above. The `if` that is a statement has blocks, empty ones too.
#[test]
fn empty_braces_as_an_ifs_value_and_as_an_arms_value_are_neither_map_nor_block() {
    let checked = assert_parse(
        "empty_braces_of_an_if_and_of_arms",
        Entry::Body,
        concat!(
            "Map<string, number> a = if (k) {} else {}\n",
            "Map<string, number> b = match (k) {\n",
            "  Some(v) => {}\n",
            "  _ => { }\n",
            "}\n",
            "f(if (k) {} else { \"a\": 1 })\n",
            "match (k) { _ => {} }\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 6);

    let statement = assert_parse(
        "empty_braces_of_an_if_statement",
        Entry::Body,
        "if (k) {} else {}\n",
        &[],
    );
    assert_eq!(maps_entries_blocks(&statement), (0, 0, 2));
    assert_eq!(statement.count(SyntaxKind::EMPTY_BRACES_EXPR), 0);
}

/// "A field whose name is a reserved word is written quoted there, beside the bare ones:
/// `{ mode: Payment, "function": tool }`" (Expressions → Literals), in any order.
#[test]
fn a_bare_key_and_a_quoted_one_stand_in_one_map() {
    let checked = assert_parse(
        "bare_and_quoted_keys_in_one_map",
        Entry::Body,
        concat!(
            "Tool a = { mode: 1, \"function\": tool }\n",
            "Tool a = { \"function\": tool, mode: 1 }\n",
            "f({ mode: { \"if\": 1, count: 2 }, \"function\": tool })\n",
            "f(() => { mode: 1, \"function\": tool })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (5, 5, 0));
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 5);
}

/// "In braces, a bare name in front of a `:` is always a name, never a variable" (Expressions → Literals). In
/// parentheses the name is a value, so the braces are a map's, and with no `:` behind it it's a block's statement.
#[test]
fn a_name_alone_is_a_fields_and_one_in_parentheses_is_a_maps_key_in_every_place_of_a_brace() {
    let checked = assert_parse(
        "names_and_values_in_front_of_a_colon",
        Entry::Body,
        concat!(
            "x = { id: 1 }\n",
            "x = { (id): 1 }\n",
            "f(() => { id: 1 })\n",
            "f(() => { (id): 1 })\n",
            "f(() => { id })\n",
            "f(() => { (id) })\n",
            "x = if (a) { id: 1 } else { Red: 1 }\n",
            "x = if (a) { (id): 1 } else { (Red): 1 }\n",
            "x = if (a) { id } else { (id) }\n",
            "x = match (a) {\n",
            "  1 => { id: 1 }\n",
            "  2 => { (id): 1 }\n",
            "  _ => { id }\n",
            "}\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (10, 5, 5));
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 5);
}

/// In parentheses, an `if` and a call with type arguments are a map's keys like any other value.
/// Below them stand blocks that start the same way, and maps with everyday keys.
#[test]
fn an_if_and_a_call_with_type_arguments_may_be_keys_in_parentheses() {
    let checked = assert_parse(
        "keys_in_parentheses_beside_maps_and_blocks",
        Entry::Body,
        concat!(
            "x = { (if (a) 1 else 2): 1, (get<A, B>(1)): 2 }\n",
            "f(() => { (if (a) 1 else 2): 1 })\n",
            "f(() => { (get<A, B>(1)): 2 })\n",
            "f(() => { if (a) { b() } })\n",
            "f(() => { get<A, B>(1) })\n",
            "f(() => { name: 1 })\n",
            "f(() => { \"a\": 1 })\n",
            "f(() => { xs.first: 1 })\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (6, 6, 3));
    // A name alone in front of the `:` is a field's name. Whether a type's fields are meant there is for the types.
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 1);
}

#[test]
fn an_if_as_a_key_without_its_parentheses_is_an_error() {
    let checked = check(Entry::Body, "f(() => { if (a) 1 else 2: 1 })\n");
    assert!(!checked.diags.is_empty());
}

/// Where no block can stand, a key may be an `if` with no parentheses, and in an event's `@{ }` an entry still
/// makes a map.
#[test]
fn a_map_that_starts_like_a_block_or_stands_where_one_could_is_a_map() {
    let checked = assert_parse(
        "maps_that_look_like_blocks",
        Entry::Body,
        concat!(
            "x = { if (a) b else c: 1 }\n",
            "x = { if (a) { 1 } else { 2 }: 1 }\n",
            "x = {\n",
            "  \"a\": 1,\n",
            "  \"b\":\n",
            "    2\n",
            "}\n",
            "x = match (a) {\n",
            "  1 => { \"b\": 2 }\n",
            "  _ => {}\n",
            "}\n",
            "<Card on:click=@{{ \"a\": b }} />\n",
        ),
        &[],
    );
    assert_eq!(maps_entries_blocks(&checked), (5, 6, 2));
}

#[test]
fn markup_is_a_maps_key_in_braces_on_a_line_of_their_own() {
    let name = "markup_as_a_key_on_a_line_of_its_own";
    let checked = assert_parse(name, Entry::Body, "{ <p></p>: 1 }\n", &[]);
    assert_eq!(maps_entries_blocks(&checked), (1, 1, 0));
}

/// A look ahead to the `:` alone tells that such a map isn't statements in braces, so it reads the elements in
/// the key as they are: a `</p>` in a string of an `@if`'s test closes nothing, also behind braces in that
/// test, and neither does one in a `"""` string behind a `}`. A quoted value may go on over a line.
#[test]
fn an_if_with_an_element_in_it_is_a_maps_key_whatever_the_element_holds() {
    let checked = assert_parse(
        "maps_with_an_if_and_an_element_in_their_key",
        Entry::Body,
        concat!(
            "x = { if (a) f(<p>@if (b == \"</p>\") { <i>x</i> }</p>) else \"b\": 1 }\n",
            "x = { if (a) f(<p>@if (g({ \"a\": 1 }) == \"</p>\") { <i>x</i> }</p>) else \"b\": 1 }\n",
            "x = { if (a) f(<p title=\"a\n  b\">x</p>) else \"b\": 1 }\n",
            "x = { if (a) f(<p>@{\"\"\"\n  } </p>\n  \"\"\"}</p>) else \"b\": 1 }\n",
        ),
        &[],
    );
    // Those of the four lines, and the one in the second line's test.
    assert_eq!(maps_entries_blocks(&checked), (5, 5, 2));
}
