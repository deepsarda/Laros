//! The value of a number literal. A `number` is a 64-bit floating-point number, so a literal's
//! value is the nearest one, in whatever base it's written and however long it is (Language
//! specification → Lexical structure → Literals → Numbers). A literal the lexer refused has a
//! value only where the mistake leaves one to read: `007`, `3x`, `5min`, `10KB`, `0XFF` and
//! `0b12` are each "one number, whose value is `Unknown`", `1__000` is "read with the `_` left
//! out", and `.5` and `5.` "as if the missing `0` were there" (Compiler → 10. The front end →
//! The lexers → Errors the lexer finds).

use laros_diagnostics::Code;
use laros_hir::{
    BodyOwner, DurationUnit, Expr, Literal, NumberBits, Pat, UnaryOp, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::{fp, shown_codes};

/// Which of the five places of [`lowered`] is the rate's, in written order.
const RATE: usize = 2;

/// Every place a number literal stands, with `literal` there: a value, a negated one, a pattern
/// and a negated one, and a rate's count. Gives the codes of the syntax errors, in written
/// order, and what each place lowered to: the body's whole expression and pattern arenas.
fn lowered(literal: &str) -> (Vec<Code>, Vec<Expr>, Vec<Pat>) {
    let src = format!(
        concat!(
            "function void f(number n) {{\n",
            "  number a = {0}\n",
            "  number b = -{0}\n",
            "  Rate r = {0} per 1m\n",
            "  match (n) {{\n",
            "    {0} => nothing\n",
            "    -{0} => nothing\n",
            "  }}\n",
            "}}\n",
        ),
        literal
    );
    let path = fp("lib/a.lr");
    let parsed = parse_file(&path, src.as_str());
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let decl = map
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl).expect("a declaration"));
    assert_eq!(body.diagnostics, [], "{literal}");
    let exprs = body.exprs.iter().map(|(_, e)| e.clone());
    let numbers = exprs.filter(|e| matches!(e, Expr::Lit(_) | Expr::Unary { .. }));
    (
        shown_codes(&parsed),
        numbers.collect(),
        body.pats.iter().map(|(_, p)| p.clone()).collect(),
    )
}

/// What [`lowered`] gives where `literal` is `value`: `negated` is what a pattern's `-` makes of
/// it. A value's `-` is an operator of its own.
fn everywhere(value: NumberBits, negated: NumberBits, body: &[Expr]) -> (Vec<Expr>, Vec<Pat>) {
    let number = Expr::Lit(Literal::Number(value));
    let Some(Expr::Unary { operand, .. }) = body.get(2) else {
        panic!("no negated number in {body:?}");
    };
    let exprs = vec![
        number.clone(),
        number,
        Expr::Unary {
            op: UnaryOp::Neg,
            operand: *operand,
        },
        Expr::Lit(Literal::Rate {
            count: value,
            per: NumberBits::from_f64(1.0),
            unit: DurationUnit::M,
        }),
    ];
    let pats = vec![
        Pat::Lit(Literal::Number(value)),
        Pat::Lit(Literal::Number(negated)),
    ];
    (exprs, pats)
}

/// The `errors` of `literal` at each place it stands. A rate's number is a decimal one (`RateLit =
/// decimal_lit "per" duration_lit`, in Unit literals), so one with a prefix is an error there, which its line
/// shows in place of `errors`.
fn in_each_place(literal: &str, errors: &[Code]) -> Vec<Code> {
    let mut each = errors.repeat(5);
    let prefix = literal.get(..2).unwrap_or_default().to_ascii_lowercase();
    if ["0x", "0b", "0o"].contains(&prefix.as_str()) {
        let of_the_rate = RATE * errors.len()..(RATE + 1) * errors.len();
        each.splice(of_the_rate, [Code::S141]);
    }
    each
}

/// Asserts that `literal` is `value` in each place it stands, with `errors` at each. One with a prefix has
/// its value in a rate all the same.
fn assert_value(literal: &str, value: f64, errors: &[Code]) {
    let (codes, exprs, pats) = lowered(literal);
    assert_eq!(codes, in_each_place(literal, errors), "{literal}");
    let expected = everywhere(
        NumberBits::from_f64(value),
        NumberBits::from_f64(-value),
        &exprs,
    );
    assert_eq!((exprs, pats), expected, "{literal}");
}

#[test]
fn a_literal_is_its_value_in_every_base_and_every_place() {
    for (literal, value) in [
        ("0", 0.0),
        ("42", 42.0),
        ("3.25", 3.25),
        ("1_000_000", 1_000_000.0),
        ("1.5e3", 1500.0),
        ("1.5E-3", 0.0015),
        ("0xFF", 255.0),
        ("0xff", 255.0),
        ("0xF_F", 255.0),
        ("0b1010", 10.0),
        ("0o17", 15.0),
        ("0x0", 0.0),
    ] {
        assert_value(literal, value, &[]);
    }
}

/// Neither a number nor zero: what reads the value can tell that there is none.
#[test]
fn a_refused_literal_that_stands_for_no_number_has_an_unknown_value_everywhere() {
    for (literal, code) in [
        ("007", Code::S051),
        ("0_7", Code::S051),
        ("00", Code::S051),
        ("3x", Code::S010),
        ("5min", Code::S048),
        ("10KB", Code::S048),
        ("0XFF", Code::S010),
        ("0b12", Code::S010),
        ("0x", Code::S010),
    ] {
        let (codes, exprs, pats) = lowered(literal);
        assert_eq!(codes, in_each_place(literal, &[code]), "{literal}");
        let expected = everywhere(NumberBits::UNKNOWN, NumberBits::UNKNOWN, &exprs);
        assert_eq!((exprs, pats), expected, "{literal}");
    }
    assert_eq!(NumberBits::UNKNOWN.to_f64(), None);
}

#[test]
fn a_refused_literal_whose_value_is_plain_is_read_past_its_mistake() {
    for (literal, value, code) in [
        ("1__000", 1000.0, Code::S010),
        ("1_", 1.0, Code::S010),
        ("0x_1", 1.0, Code::S010),
        ("5.", 5.0, Code::S012),
        (".5", 0.5, Code::S012),
    ] {
        assert_value(literal, value, &[code]);
    }
}

const TWO: f64 = 2.0;

/// An `f64` holds 53 bits. A whole number with more rounds to the nearest that fits, and one
/// halfway between two rounds to the one whose last bit is 0. A digit far below still tips it.
#[test]
fn a_whole_number_of_more_than_53_bits_is_the_nearest_one_ties_to_even() {
    let exact = TWO.powi(53);
    for (literal, value) in [
        ("0x20_0000_0000_0000", exact),
        // Halfway: down to 2^53, then up to 2^53 + 4.
        ("0x20_0000_0000_0001", exact),
        ("0x20_0000_0000_0003", exact + 4.0),
        ("9007199254740993", exact),
        ("0o400000000000000001", exact),
        // A bit past halfway, and a bit short of it.
        ("0x40_0000_0000_0003", exact * TWO + 4.0),
        ("0x40_0000_0000_0001", exact * TWO),
        ("0x1_0000_0000_0000_0000", 18_446_744_073_709_551_616.0),
        ("18446744073709551616", 18_446_744_073_709_551_616.0),
    ] {
        assert_value(literal, value, &[]);
    }
    // The same halfway numbers with ten more hex digits after them: 40 bits, more than 64 in all.
    let scale = TWO.powi(40);
    for (first, rest, value) in [
        ("20000000000001", "0000000000", exact),
        ("20000000000001", "0000000001", exact + 2.0),
        ("20000000000000", "ffffffffff", exact),
        ("20000000000003", "0000000000", exact + 4.0),
        ("20000000000002", "ffffffffff", exact + 2.0),
    ] {
        assert_value(&format!("0x{first}{rest}"), value * scale, &[]);
    }
}

/// The largest `f64` is 53 one bits and 971 zeros: 1,024 bits in all. From halfway to the next
/// one on, the nearest is infinity.
#[test]
fn a_whole_number_of_1024_bits_and_more_is_the_largest_number_or_infinity() {
    let zeros = |count: usize| "0".repeat(count);
    let ones = |count: usize| "f".repeat(count);
    for (digits, value) in [
        (format!("8{}", zeros(255)), TWO.powi(1023)),
        (format!("{}8{}", ones(13), zeros(242)), f64::MAX),
        // Below halfway to 2^1024, at it, and past it.
        (format!("{}b{}", ones(13), ones(242)), f64::MAX),
        (format!("{}c{}", ones(13), zeros(242)), f64::INFINITY),
        (ones(256), f64::INFINITY),
        // 1,025 bits.
        (format!("1{}", zeros(256)), f64::INFINITY),
        (format!("1{}", zeros(400)), f64::INFINITY),
    ] {
        assert_value(&format!("0x{digits}"), value, &[]);
    }
    assert_value(&format!("0b1{}", zeros(1023)), TWO.powi(1023), &[]);
    assert_value(&format!("0b1{}", zeros(1024)), f64::INFINITY, &[]);
    assert_value("1.7976931348623157e308", f64::MAX, &[]);
    assert_value("1e309", f64::INFINITY, &[]);
}

/// Only a number with no prefix can't have them.
#[test]
fn a_prefixed_numbers_leading_zeros_count_for_nothing() {
    let zeros = "0".repeat(2_000);
    assert_value(&format!("0x{zeros}"), 0.0, &[]);
    assert_value(&format!("0x{zeros}2a"), 42.0, &[]);
    assert_value(&format!("0b{zeros}101"), 5.0, &[]);
    assert_value(&format!("0o{zeros}17"), 15.0, &[]);
    assert_value(&format!("0x{zeros}20000000000003"), TWO.powi(53) + 4.0, &[]);
}
