//! A map's key is any expression (Language specification → Expressions → Grammar: "`MapEntry =
//! Expression ":" Expression`"), and the `,` between two type arguments separates no entries: the
//! `:` after the whole key makes the braces a map, wherever a block could stand instead.

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse};

#[test]
fn an_arms_braces_hold_a_map_whose_first_key_has_two_type_arguments() {
    let checked = assert_parse(
        "maps_with_type_arguments_in_a_key_of_an_arm",
        Entry::MatchArms,
        "1 => { g<A, B>(1): 2 }\n_ => { b is Map<A, B>: 2 }\n",
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 2);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
}

/// The other places where a map or a block may follow, and an entry after the first.
#[test]
fn a_lambdas_an_ifs_and_an_elses_braces_hold_such_maps_too() {
    let checked = assert_parse(
        "maps_with_type_arguments_in_a_key_elsewhere",
        Entry::Body,
        concat!(
            "f(() => { g<A, B>(1): 2, h<A, B>(1): 3 })\n",
            "x = if (a) { b is Map<A, B>: 2 } else { g<A, B>(1): 2 }\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 3);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 4);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
}

/// With no `:` after them, the same first expressions are statements of a block.
#[test]
fn the_same_braces_with_no_colon_are_blocks() {
    let checked = assert_parse(
        "blocks_with_type_arguments_in_an_arm",
        Entry::MatchArms,
        "1 => { g<A, B>(1) }\n_ => { b is Map<A, B> }\n",
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
}
