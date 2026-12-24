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
/// several, and how many of that unit it is.
const WORDS: [(&str, Unit, u32); 14] = [
    ("millisecond", Unit::Duration(DurationUnit::Ms), 1),
    ("second", Unit::Duration(DurationUnit::S), 1),
    ("sec", Unit::Duration(DurationUnit::S), 1),
    ("minute", Unit::Duration(DurationUnit::M), 1),
    ("min", Unit::Duration(DurationUnit::M), 1),
    ("hour", Unit::Duration(DurationUnit::H), 1),
    ("hr", Unit::Duration(DurationUnit::H), 1),
    ("day", Unit::Duration(DurationUnit::D), 1),
    ("week", Unit::Duration(DurationUnit::D), 7),
    ("byte", Unit::Size(SizeUnit::B), 1),
    ("kilobyte", Unit::Size(SizeUnit::KB), 1),
    ("megabyte", Unit::Size(SizeUnit::MB), 1),
    ("gigabyte", Unit::Size(SizeUnit::GB), 1),
    ("percent", Unit::Percent, 1),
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

/// A unit as it's written behind a number and a blank: its suffix, `5 m`, or a word, `5 minutes`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SaidUnit {
    pub(crate) unit: Unit,
    /// How many of `unit` it is: a week is seven days.
    times: u32,
}

impl SaidUnit {
    /// The unit that `word` stands for, if it does for one. A suffix of one letter is spelled exactly,
    /// since an `M` may be meant for anything.
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        let suffix = Unit::from_suffix(word).or_else(|| {
            Some(word)
                .filter(|word| word.len() > 1)
                .and_then(Unit::from_suffix_ignoring_case)
        });
        if let Some(unit) = suffix {
            return Some(Self { unit, times: 1 });
        }
        let is_word = |said: &str| {
            word.get(..said.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(said))
                && matches!(&word[said.len()..], "" | "s" | "S")
        };
        WORDS
            .iter()
            .find(|&&(said, ..)| is_word(said))
            .map(|&(_, unit, times)| Self { unit, times })
    }

    /// The literal for `number`, written in decimal, of this unit: `14d` for `2` weeks.
    pub(crate) fn literal(self, number: &str) -> String {
        let suffix = self.unit.suffix();
        if self.times == 1 {
            format!("{number}{suffix}")
        } else {
            format!("{}{suffix}", multiplied(number, self.times))
        }
    }
}

/// `number`, written in decimal, `times` over: `10.5` for `1.5` seven times. Its digits may be more
/// than any number type holds.
fn multiplied(number: &str, times: u32) -> String {
    let mut last_first = String::with_capacity(number.len() + 1);
    let mut carry = 0;
    for c in number.chars().rev() {
        if let Some(digit) = c.to_digit(10) {
            let product = digit * times + carry;
            last_first.extend(char::from_digit(product % 10, 10));
            carry = product / 10;
        } else if c == '.' {
            last_first.push(c);
        }
    }
    while carry > 0 {
        last_first.extend(char::from_digit(carry % 10, 10));
        carry /= 10;
    }
    last_first.chars().rev().collect()
}
