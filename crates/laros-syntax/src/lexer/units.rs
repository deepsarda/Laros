//! The units a number can end in: one table, read by the lexer that sorts number tokens
//! and by the typed views that decode them (Language specification → Lexical structure →
//! Literals → Unit literals).

use crate::SyntaxKind;

/// A unit of a `Duration` literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DurationUnit {
    Ms,
    S,
    M,
    H,
    D,
}

/// A unit of a `Size` literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SizeUnit {
    B,
    KB,
    MB,
    GB,
}

/// The unit a number literal ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Unit {
    Duration(DurationUnit),
    Size(SizeUnit),
    /// `pct`.
    Percent,
}

/// Every unit, with its suffix exactly as written (units are case-sensitive).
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

impl Unit {
    /// The unit `suffix` names, spelled exactly.
    #[must_use]
    pub fn from_suffix(suffix: &str) -> Option<Self> {
        UNITS
            .iter()
            .find(|&&(written, _)| written == suffix)
            .map(|&(_, unit)| unit)
    }

    /// The unit `suffix` names if its case were right: `KB` is `kB`, `MS` is `ms`.
    pub(crate) fn from_suffix_ignoring_case(suffix: &str) -> Option<Self> {
        UNITS
            .iter()
            .find(|&&(written, _)| written.eq_ignore_ascii_case(suffix))
            .map(|&(_, unit)| unit)
    }

    /// How the unit is written.
    #[must_use]
    pub fn suffix(self) -> &'static str {
        UNITS
            .iter()
            .find(|&&(_, unit)| unit == self)
            .map_or("", |&(written, _)| written)
    }

    /// The token kind of a number ending in this unit.
    #[must_use]
    pub const fn token_kind(self) -> SyntaxKind {
        match self {
            Self::Duration(_) => SyntaxKind::DURATION_LIT,
            Self::Size(_) => SyntaxKind::SIZE_LIT,
            Self::Percent => SyntaxKind::PERCENT_LIT,
        }
    }

    /// Splits a unit literal's text into its number and its unit: `("1_500", ms)` for
    /// `1_500ms`. The unit is the longest suffix that names one, since a number's last
    /// character is a digit: `ms`, not `s`.
    #[must_use]
    pub fn split(text: &str) -> Option<(&str, Self)> {
        UNITS
            .iter()
            .filter_map(|&(written, unit)| Some((text.strip_suffix(written)?, unit)))
            .min_by_key(|(number, _)| number.len())
    }
}
