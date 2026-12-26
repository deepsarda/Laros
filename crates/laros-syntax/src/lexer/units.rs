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

/// The words for a unit where a number is said, as in `5 seconds`, each without the `s` that it has for
/// several.
const WORDS: [(&str, Unit); 13] = [
    ("millisecond", Unit::Duration(DurationUnit::Ms)),
    ("second", Unit::Duration(DurationUnit::S)),
    ("sec", Unit::Duration(DurationUnit::S)),
    ("minute", Unit::Duration(DurationUnit::M)),
    ("min", Unit::Duration(DurationUnit::M)),
    ("hour", Unit::Duration(DurationUnit::H)),
    ("hr", Unit::Duration(DurationUnit::H)),
    ("day", Unit::Duration(DurationUnit::D)),
    ("byte", Unit::Size(SizeUnit::B)),
    ("kilobyte", Unit::Size(SizeUnit::KB)),
    ("megabyte", Unit::Size(SizeUnit::MB)),
    ("gigabyte", Unit::Size(SizeUnit::GB)),
    ("percent", Unit::Percent),
];

/// The units of CSS, which code has none of. A design token has one, like `4px`.
const OF_CSS: [&str; 40] = [
    "%", "px", "rem", "em", "ch", "ex", "lh", "rlh", "cap", "ic", "vw", "vh", "vi", "vb", "vmin",
    "vmax", "svw", "svh", "lvw", "lvh", "dvw", "dvh", "cqw", "cqh", "cqi", "cqb", "cqmin", "cqmax",
    "cm", "mm", "in", "pt", "pc", "fr", "deg", "rad", "grad", "turn", "s", "ms",
];

/// Units of time and size that Laros doesn't have.
const OF_OTHERS: [&str; 20] = [
    "us", "ns", "w", "wk", "week", "weeks", "mo", "month", "months", "y", "yr", "year", "years",
    "TB", "PB", "EB", "KiB", "MiB", "GiB", "TiB",
];

/// Whether `suffix` is a [unit of CSS](OF_CSS).
pub(crate) fn is_css_unit(suffix: &str) -> bool {
    OF_CSS.contains(&suffix)
}

/// Whether `suffix` is a [unit that Laros doesn't have](OF_OTHERS), in any letter case.
pub(crate) fn is_unit_of_others(suffix: &str) -> bool {
    OF_OTHERS
        .iter()
        .any(|unit| unit.eq_ignore_ascii_case(suffix))
}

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

    /// The unit that `word` stands for as it's said, `5 m` or `5 minutes`, if it does for one. A suffix of one
    /// letter is spelled exactly, since an `M` may be meant for anything.
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        let said = word.to_ascii_lowercase();
        let is_word = |unit: &str| {
            said.strip_prefix(unit)
                .is_some_and(|end| matches!(end, "" | "s"))
        };
        Self::from_suffix(word)
            .or_else(|| Self::from_suffix_ignoring_case(word).filter(|_| word.len() > 1))
            .or_else(|| {
                WORDS
                    .iter()
                    .find(|&&(unit, _)| is_word(unit))
                    .map(|&(_, unit)| unit)
            })
    }

    /// [`Self::from_word`], for a unit of time alone.
    pub(crate) fn of_duration(word: &str) -> Option<Self> {
        Self::from_word(word).filter(|unit| matches!(unit, Self::Duration(_)))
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
