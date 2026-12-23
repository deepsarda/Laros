//! Literal tokens (`Literal`, Language specification → Expressions → Grammar; Lexical structure
//! → Literals → Numbers, and → Unit literals), a pattern's literal (`SinglePattern`, Patterns →
//! Grammar: a literal, or `-` and a number), and a rate (`RateLit = decimal_lit "per"
//! duration_lit`, Unit literals). Every unit is checked in
//! `unit_table.rs`; here each literal form is.

use laros_syntax::SyntaxKind;
use laros_syntax::ast::{LiteralExpr, LiteralKind, LiteralPat, RateExpr};
use laros_syntax::lexer::{DurationUnit, SizeUnit, Unit};

use crate::{all, clean_body, clean_file, errors, parse_body_snippet, text};

/// Each literal of `src`'s literal expressions: its kind, its digits, and its token's kind.
fn literals(src: &str) -> Vec<(LiteralKind, Option<String>, SyntaxKind)> {
    all::<LiteralExpr>(&clean_body(src))
        .iter()
        .map(|expr| {
            let literal = expr.literal().expect("a literal");
            (
                literal.kind(),
                literal.digits().map(str::to_owned),
                literal.syntax().kind(),
            )
        })
        .collect()
}

#[test]
fn each_number_form_is_a_number_whose_digits_are_as_written() {
    // The values table of Numbers, and an exponent with each sign.
    let forms = [
        "42",
        "3.14",
        "1_000_000",
        "1.5e3",
        "0xFF",
        "0b1010",
        "0o17",
        "0",
        "0.5",
        "2E-3",
        "1e+6",
    ];
    let src: String = forms.iter().map(|n| format!("x = {n}\n")).collect();
    let expected: Vec<_> = forms
        .iter()
        .map(|n| {
            (
                LiteralKind::Number(None),
                Some((*n).to_owned()),
                SyntaxKind::NUMBER,
            )
        })
        .collect();
    assert_eq!(literals(&src), expected);
}

#[test]
fn true_and_false_are_booleans_with_no_digits() {
    assert_eq!(
        literals("x = true\ny = false\n"),
        [
            (LiteralKind::Bool(true), None, SyntaxKind::KW_TRUE),
            (LiteralKind::Bool(false), None, SyntaxKind::KW_FALSE),
        ]
    );
}

#[test]
fn a_unit_literal_is_a_number_with_its_unit() {
    assert_eq!(
        literals("a = 1_500ms\nb = 2kB\nc = 40pct\nd = 0B\n"),
        [
            (
                LiteralKind::Number(Some(Unit::Duration(DurationUnit::Ms))),
                Some(String::from("1_500")),
                SyntaxKind::DURATION_LIT
            ),
            (
                LiteralKind::Number(Some(Unit::Size(SizeUnit::KB))),
                Some(String::from("2")),
                SyntaxKind::SIZE_LIT
            ),
            (
                LiteralKind::Number(Some(Unit::Percent)),
                Some(String::from("40")),
                SyntaxKind::PERCENT_LIT
            ),
            (
                LiteralKind::Number(Some(Unit::Size(SizeUnit::B))),
                Some(String::from("0")),
                SyntaxKind::SIZE_LIT
            ),
        ]
    );
}

#[test]
fn a_placeholder_stands_where_a_value_goes_and_is_no_literal() {
    let parse = parse_body_snippet("x = ...\n");
    assert_eq!(errors(&parse), []);
    let [expr] = all::<LiteralExpr>(&parse)
        .try_into()
        .expect("one literal expression");
    assert_eq!(expr.literal(), None);
}

#[test]
fn a_patterns_literal_and_its_sign() {
    let src = concat!(
        "function string f(number n) {\n",
        "  return match (n) {\n",
        "    0 => \"zero\"\n",
        "    -1 => \"minus one\"\n",
        "    -2.5 => \"minus two and a half\"\n",
        "    0xFF => \"hex\"\n",
        "    500ms => \"a duration\"\n",
        "    true => \"yes\"\n",
        "    \"a\" => \"a string\"\n",
        "    _ => \"other\"\n",
        "  }\n",
        "}\n",
    );
    let parse = clean_file(src);
    let pats: Vec<PatView> = all::<LiteralPat>(&parse)
        .iter()
        .map(|pat| {
            let literal = pat.literal();
            PatView {
                text: text(pat),
                kind: literal.as_ref().map(|l| l.kind()),
                digits: literal.as_ref().and_then(|l| l.digits().map(str::to_owned)),
                negative: pat.is_negative(),
                string: pat.string_expr().is_some(),
            }
        })
        .collect();
    let number = |text: &str, digits: &str, negative, unit| PatView {
        text: text.to_owned(),
        kind: Some(LiteralKind::Number(unit)),
        digits: Some(digits.to_owned()),
        negative,
        string: false,
    };
    assert_eq!(
        pats,
        [
            number("0", "0", false, None),
            number("-1", "1", true, None),
            number("-2.5", "2.5", true, None),
            number("0xFF", "0xFF", false, None),
            number(
                "500ms",
                "500",
                false,
                Some(Unit::Duration(DurationUnit::Ms))
            ),
            PatView {
                text: String::from("true"),
                kind: Some(LiteralKind::Bool(true)),
                digits: None,
                negative: false,
                string: false,
            },
            PatView {
                text: String::from("\"a\""),
                kind: None,
                digits: None,
                negative: false,
                string: true,
            },
        ]
    );
}

/// What a literal pattern's accessors read: its text, its literal's kind and digits, whether
/// a `-` leads it, and whether it is a string.
#[derive(Debug, PartialEq)]
struct PatView {
    text: String,
    kind: Option<LiteralKind>,
    digits: Option<String>,
    negative: bool,
    string: bool,
}

#[test]
fn a_rate_is_a_count_per_a_duration() {
    let src = "a = 10 per 1m\nb = 100 per 1h\nc = 1.5 per 500ms\nd = 1_000 per 7d\n";
    let rates: Vec<_> = all::<RateExpr>(&clean_body(src))
        .iter()
        .map(|rate| {
            let count = rate.count().expect("a count");
            let period = rate.period().expect("a period");
            (
                count.kind(),
                count.digits().map(str::to_owned),
                period.kind(),
                period.digits().map(str::to_owned),
            )
        })
        .collect();
    let rate = |count: &str, unit, digits: &str| {
        (
            LiteralKind::Number(None),
            Some(count.to_owned()),
            LiteralKind::Number(Some(Unit::Duration(unit))),
            Some(digits.to_owned()),
        )
    };
    assert_eq!(
        rates,
        [
            rate("10", DurationUnit::M, "1"),
            rate("100", DurationUnit::H, "1"),
            rate("1.5", DurationUnit::Ms, "500"),
            rate("1_000", DurationUnit::D, "7"),
        ]
    );
}
