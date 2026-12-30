//! The text that's the pattern of a `regex("…")` (Language specification → Modules → The pattern passed to regex).

use laros_diagnostics::{Message, messages::T040};
use laros_oxc::{PatternMistake, mistake_in_pattern};

/// What's wrong with `pattern`. A string writes each backslash twice, so the message does too.
pub(in crate::infer) fn mistake_in_regex(pattern: &str) -> Option<Message> {
    let written = |text: &str| text.replace('\\', "\\\\");
    Some(match mistake_in_pattern(pattern)? {
        PatternMistake::NeverClosed { opens: '[' } => T040::PatternSetOpen {}.into(),
        PatternMistake::NeverClosed { .. } => T040::PatternGroupOpen {}.into(),
        PatternMistake::ClosesNothing { closes } => T040::PatternClosesNothing {
            sign: closes.to_string(),
        }
        .into(),
        PatternMistake::NothingToRepeat { sign } => T040::PatternNothingToRepeat {
            sign: sign.to_string(),
        }
        .into(),
        PatternMistake::BraceWithoutNumber => T040::PatternBrace {}.into(),
        PatternMistake::MeansNothing { behind } => T040::PatternBackslash {
            behind: behind.to_string(),
        }
        .into(),
        PatternMistake::RangeWithSet { set } => {
            T040::PatternRangeWithSet { set: written(&set) }.into()
        }
        PatternMistake::Backwards { first, last } => {
            let is_from_small_to_capital = matches!(
                (first.as_bytes(), last.as_bytes()),
                ([b'a'..=b'z'], [b'A'..=b'Z'])
            );
            let (first, last) = (written(&first), written(&last));
            let range = format!("{first}-{last}");
            if is_from_small_to_capital {
                T040::PatternLetters { range }.into()
            } else {
                let turned = format!("{last}-{first}");
                T040::PatternRangeBackwards { range, turned }.into()
            }
        }
        PatternMistake::Other { rest } => T040::PatternUnreadable {
            rest: written(&rest),
        }
        .into(),
    })
}
