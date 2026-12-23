//! Literal forms whose lexing crosses modes.

use crate::{Entry, assert_parse};

#[test]
fn a_map_key_string_holding_an_interpolation_with_quotes_is_one_entry() {
    assert_parse(
        "map_key_with_interpolated_quotes",
        Entry::Body,
        "fn1 = () => { \"${g(\"a\")}\": 1 }\n",
        &[],
    );
}
