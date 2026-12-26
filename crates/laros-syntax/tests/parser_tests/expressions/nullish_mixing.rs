//! `??` mixed with `||` or `&&` without parentheses: one error, at the operator of the side that isn't in
//! parentheses, and the tree stays as parsed (Language specification → Expressions → Precedence, rule 5;
//! Compiler → 10. The front end → The parser → Its method). How each two of them group is tested in
//! `ast_views`.

use laros_diagnostics::messages::S018;

use crate::{Entry, assert_parse, at, check, diag};

#[test]
fn a_nullish_operator_beside_an_or_or_an_and_is_one_error_at_that_one() {
    for (input, sign) in [
        ("a = x ?? y || z\n", "||"),
        ("b = x || y ?? z\n", "||"),
        ("c = x ?? y && z\n", "&&"),
        ("d = x && y ?? z\n", "&&"),
    ] {
        let expected = diag(S018 { sign }, at(input, sign, 0), sign);
        assert_eq!(check(Entry::Body, input).diags, [expected], "{input:?}");
    }
}

#[test]
fn a_parenthesised_side_settles_the_mix() {
    let input = concat!(
        "e = (x ?? y) || z\n",
        "f = x ?? (y || z)\n",
        "g = (x && y) ?? z\n",
        "h = x ?? (y && z)\n",
    );
    assert_parse("parenthesised_nullish_mixes", Entry::Body, input, &[]);
}
