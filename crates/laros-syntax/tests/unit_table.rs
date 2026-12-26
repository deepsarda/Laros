//! The one table of units a number can end in (Language specification → Lexical structure → Literals → Unit literals), as
//! the lexer sorts number tokens by it and the typed views read it back: every unit round-trips
//! through its suffix, the longest suffix wins, and units are case-sensitive, so a unit in the
//! wrong case is one error over the unit (Literals → Numbers, rule 5).
//!
//! Errors are asserted by code and range: their wording is checked where the messages are.

use std::ops::Range;

use laros_base::{FilePath, TextSize};
use laros_diagnostics::{Anchor, Code};
use laros_syntax::ast::{AstNode, LiteralExpr, LiteralKind};
use laros_syntax::lexer::{DurationUnit, SizeUnit, Unit};
use laros_syntax::{Mode, SyntaxKind, lex, parse_file};

/// The spec's table, in its order: each unit as written, and what it is.
const UNITS: [(&str, Unit); 10] = [
    ("ms", Unit::Duration(DurationUnit::Ms)),
    ("s", Unit::Duration(DurationUnit::S)),
    ("m", Unit::Duration(DurationUnit::M)),
    ("h", Unit::Duration(DurationUnit::H)),
    ("d", Unit::Duration(DurationUnit::D)),
    ("B", Unit::Size(SizeUnit::B)),
    ("kB", Unit::Size(SizeUnit::KB)),
    ("MB", Unit::Size(SizeUnit::MB)),
    ("GB", Unit::Size(SizeUnit::GB)),
    ("pct", Unit::Percent),
];

/// The token kind the spec's grammar gives a number ending in `unit`.
fn kind_of(unit: Unit) -> SyntaxKind {
    match unit {
        Unit::Duration(_) => SyntaxKind::DURATION_LIT,
        Unit::Size(_) => SyntaxKind::SIZE_LIT,
        Unit::Percent => SyntaxKind::PERCENT_LIT,
    }
}

type Lexed<'a> = (Vec<(SyntaxKind, &'a str)>, Vec<(Code, Range<usize>)>);

/// Every non-trivia token of `input` in Code mode, with every error.
fn lex_code(input: &str) -> Lexed<'_> {
    let file = FilePath::new("lib/a.lr").unwrap();
    let mut tokens = Vec::new();
    let mut errors = Vec::new();
    let mut offset = 0usize;
    loop {
        let lexed = lex(
            &file,
            Mode::Code,
            input,
            TextSize::try_from(offset).unwrap(),
        );
        offset += lexed
            .trivia
            .iter()
            .map(|p| usize::from(p.len))
            .sum::<usize>();
        errors.extend(lexed.errors.iter().map(|e| {
            let Anchor::Syntax { range, .. } = &e.anchor else {
                panic!("a lexer error with no syntax anchor: {e:?}");
            };
            (e.code(), range.start().into()..range.end().into())
        }));
        if lexed.token.kind == SyntaxKind::EOF {
            return (tokens, errors);
        }
        let len = usize::from(lexed.token.len);
        tokens.push((lexed.token.kind, &input[offset..offset + len]));
        offset += len;
    }
}

/// The literal of `number x = <literal>` at a file's top level, with its unit and digits.
fn literal_of(literal: &str) -> (LiteralKind, String) {
    let src = format!("number x = {literal}\n");
    let parse = parse_file(&FilePath::new("lib/a.lr").unwrap(), &src);
    assert_eq!(parse.errors(), &[], "{literal}");
    let expr = parse
        .syntax()
        .descendants()
        .find_map(LiteralExpr::cast)
        .expect("a literal expression");
    let token = expr.literal().expect("a literal");
    (
        token.kind(),
        token.digits().expect("a number has digits").to_owned(),
    )
}

#[test]
fn every_unit_round_trips_through_its_suffix() {
    for (suffix, unit) in UNITS {
        assert_eq!(Unit::from_suffix(suffix), Some(unit), "{suffix}");
        assert_eq!(unit.suffix(), suffix, "{unit:?}");
        assert_eq!(unit.token_kind(), kind_of(unit), "{unit:?}");
        for digits in ["0", "12", "1_000", "12.5", "1.5e3", "2E-1"] {
            let literal = format!("{digits}{suffix}");
            assert_eq!(Unit::split(&literal), Some((digits, unit)), "{literal}");
            assert_eq!(
                lex_code(&literal),
                (vec![(kind_of(unit), literal.as_str())], vec![]),
                "{literal}"
            );
            assert_eq!(
                literal_of(&literal),
                (LiteralKind::Number(Some(unit)), digits.to_owned()),
                "{literal}"
            );
        }
    }
}

#[test]
fn the_specs_unit_literals_have_their_units() {
    use DurationUnit::{D, H, M, Ms, S};
    use SizeUnit::{B, KB};
    let examples = [
        ("500ms", Unit::Duration(Ms), "500"),
        ("30s", Unit::Duration(S), "30"),
        ("5m", Unit::Duration(M), "5"),
        ("24h", Unit::Duration(H), "24"),
        ("7d", Unit::Duration(D), "7"),
        ("512B", Unit::Size(B), "512"),
        ("2kB", Unit::Size(KB), "2"),
        ("150kB", Unit::Size(KB), "150"),
        ("40pct", Unit::Percent, "40"),
        ("12.5pct", Unit::Percent, "12.5"),
        // An exponent doesn't get in the way of a unit (Numbers, rule 5).
        ("1.5e3ms", Unit::Duration(Ms), "1.5e3"),
        // The prefixes are lowercase, so `0B` is a size: zero bytes.
        ("0B", Unit::Size(B), "0"),
    ];
    for (literal, unit, digits) in examples {
        assert_eq!(
            literal_of(literal),
            (LiteralKind::Number(Some(unit)), digits.to_owned()),
            "{literal}"
        );
    }
}

#[test]
fn the_longest_suffix_wins() {
    // `ms` ends in `s`, and `kB`, `MB` and `GB` end in `B`: each is the longer unit.
    let cases = [
        ("5ms", "5", Unit::Duration(DurationUnit::Ms)),
        ("2kB", "2", Unit::Size(SizeUnit::KB)),
        ("1MB", "1", Unit::Size(SizeUnit::MB)),
        ("3GB", "3", Unit::Size(SizeUnit::GB)),
    ];
    for (literal, digits, unit) in cases {
        assert_eq!(Unit::split(literal), Some((digits, unit)), "{literal}");
        assert_eq!(
            lex_code(literal),
            (vec![(kind_of(unit), literal)], vec![]),
            "{literal}"
        );
        assert_eq!(
            literal_of(literal),
            (LiteralKind::Number(Some(unit)), digits.to_owned()),
            "{literal}"
        );
    }
}

#[test]
fn only_the_tables_spellings_are_units() {
    let not_units = [
        "", "MS", "Ms", "mS", "S", "M", "H", "D", "b", "kb", "KB", "Kb", "mb", "Mb", "mB", "gb",
        "Gb", "gB", "PCT", "Pct", "pCt", "min", "sec", "px", "%", "K", "kBs",
    ];
    for suffix in not_units {
        assert_eq!(Unit::from_suffix(suffix), None, "{suffix:?}");
    }
    assert_eq!(Unit::split("12"), None);
    assert_eq!(Unit::split("0xFF"), None);
}

#[test]
fn a_unit_in_the_wrong_case_is_part_of_its_number_and_has_one_error() {
    let wrong_case = [
        "10MS", "10Ms", "10mS", "10S", "10M", "10H", "10D", "10b", "10kb", "10KB", "10Kb", "10mb",
        "10Mb", "10mB", "10gb", "10Gb", "10gB", "10PCT", "10Pct", "10pCt", "1.5MS", "1_000KB",
    ];
    for literal in wrong_case {
        let unit = literal.find(|c: char| c.is_ascii_alphabetic()).unwrap();
        assert_eq!(
            lex_code(literal),
            (
                vec![(SyntaxKind::NUMBER, literal)],
                vec![(Code::S048, unit..literal.len())]
            ),
            "{literal}"
        );
    }
}

#[test]
fn a_unit_follows_its_number_with_no_space() {
    // Unit literals, rule 1: `30 s` is a number and a name.
    assert_eq!(
        lex_code("30 s"),
        (
            vec![(SyntaxKind::NUMBER, "30"), (SyntaxKind::NAME, "s")],
            vec![]
        )
    );
}

#[test]
fn a_hex_numbers_b_is_a_digit_and_not_a_unit() {
    // Hex, binary and octal numbers take no unit; `B` is a hex digit.
    assert_eq!(
        literal_of("0x1B"),
        (LiteralKind::Number(None), String::from("0x1B"))
    );
    assert_eq!(
        lex_code("0x1B"),
        (vec![(SyntaxKind::NUMBER, "0x1B")], vec![])
    );
}
