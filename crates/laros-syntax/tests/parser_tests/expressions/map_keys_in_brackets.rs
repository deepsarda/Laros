//! A key in `[ ]` with a `:` behind it, `{ ["a"]: 1 }`, is right, since `MapEntry = Expression ":" Expression`
//! (Language specification → Expressions → Literals) and a list is an expression.

use laros_diagnostics::messages::S173;

use crate::{Entry, assert_errors, at, check, diag};

const PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "Map<string, number> m = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::File, "Map<string, number> m = §\nnumber z = 1\n"),
];

#[test]
fn a_maps_keys_before_a_colon_have_no_error() {
    for map in [
        "{ \"a\": 1 }",
        "{ k: 1 }",
        "{ [\"a\"]: 1 }",
        "{ [k]: 1 }",
        "{ [\"a\", \"b\"]: 1, [k]: 2 }",
        "{ xs[0]: 1 }",
    ] {
        for (entry, place) in PLACES {
            let input = place.replace('§', map);
            assert_eq!(check(entry, &input).diags, [], "{input}");
        }
    }
}

#[test]
fn an_equals_sign_behind_a_maps_key_is_one_error_whose_quick_fix_writes_a_colon() {
    for (map, sign) in [
        ("{ [\"a\"] = 1 }", "="),
        ("{ \"a\" = 1, b: 2 }", "="),
        ("{ \"a\" := 1 }", ":="),
    ] {
        let input = format!("return {map}\n");
        let expected = diag(S173::Key {}, at(&input, sign, 0), sign).safe(":");
        assert_errors(Entry::Body, &input, &[expected]);
    }
}
