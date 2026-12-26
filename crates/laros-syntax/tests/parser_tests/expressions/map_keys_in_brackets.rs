//! A key in `[ ]` with a `:` behind it, `{ ["a"]: 1 }`, is right, since `MapEntry = Expression ":" Expression`
//! (Language specification → Expressions → Literals) and a list is an expression.

use crate::{Entry, check};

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
