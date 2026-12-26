//! Texts that are kept with whether they're correct. The advice for code of other languages was once
//! tested with them, in every combination of its parts. A change that takes all errors away from a wrong
//! one shows here, and so does one that refuses a correct one.
//!
//! ```text
//! === What these texts are
//! --- body
//! ! | until (§) { g() }\n
//! - | x = !a\n
//! --- for each §
//! not a == b
//! ```
//!
//! Each section is named for the part of the grammar that its texts go through. A text stands behind a
//! `!` if it's wrong, and behind a `-` if it's correct. It's on one line, with `\n`, `\r`, `\t` and
//! `\\`. One with a `§` stands for a text with each of the lines in the block's last section.

use super::blocks::{At, Block, Section, read_blocks};
use super::{folder, unescaped};

/// The name of the section with what stands for the `§`.
const FILLINGS: &str = "for each §";

/// A line of the files, with the texts that it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Recorded {
    pub(super) at: At,
    /// The part of the grammar that the texts go through: `body`, `content` or `file`.
    pub(super) entry: String,
    pub(super) texts: Vec<String>,
    pub(super) is_correct: bool,
}

/// Asserts that each recorded text that's wrong has an error, and that a correct one has none.
/// `has_error` says it, from the part of the grammar and the text.
#[track_caller]
pub fn assert_as_recorded(has_error: impl Fn(&str, &str) -> bool) {
    let recorded = recorded_in(&read_blocks(&folder().join("recorded")));
    let others = not_as_recorded(&recorded, has_error);
    assert!(
        others.is_empty(),
        "{} of them:\n{}",
        others.len(),
        others.join("\n")
    );
}

/// The texts that lost all their errors, and the correct ones that have one.
pub(super) fn not_as_recorded(
    recorded: &[Recorded],
    has_error: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut others = Vec::new();
    for line in recorded {
        let At { file, line: at } = &line.at;
        let what = if line.is_correct {
            "a correct text has an error"
        } else {
            "a wrong text has no error"
        };
        let of_line = line.texts.iter();
        let of_line = of_line.filter(|text| has_error(&line.entry, text) == line.is_correct);
        others.extend(of_line.map(|text| format!("{file}:{at}: {what}: {text:?}")));
    }
    others
}

pub(super) fn recorded_in(blocks: &[Block]) -> Vec<Recorded> {
    let of_block = |block: &Block| {
        let is_filling = |section: &&Section| section.name == FILLINGS;
        let fillings = block.sections.iter().find(is_filling);
        let fillings: Vec<String> = fillings.map_or_else(Vec::new, |section| {
            section.lines.iter().map(|line| unescaped(line)).collect()
        });
        let texts = block
            .sections
            .iter()
            .filter(|section| section.name != FILLINGS);
        let lines = texts.flat_map(|section| read_section(section, &fillings));
        lines.collect::<Vec<Recorded>>()
    };
    blocks.iter().flat_map(of_block).collect()
}

fn read_section(section: &Section, fillings: &[String]) -> Vec<Recorded> {
    let read = |(index, line): (usize, &String)| {
        let at = At {
            file: section.at.file.clone(),
            line: section.at.line + 1 + index,
        };
        let (is_correct, text) = match (line.strip_prefix("- | "), line.strip_prefix("! | ")) {
            (Some(text), _) => (true, text),
            (_, Some(text)) => (false, text),
            _ => at.fail("a recorded text stands behind a `- | `, or a `! | ` if it's wrong"),
        };
        let text = unescaped(text);
        let texts = match text.contains('§') {
            true if fillings.is_empty() => at.fail("its block has nothing for the `§`"),
            true => fillings
                .iter()
                .map(|part| text.replace('§', part))
                .collect(),
            false => vec![text],
        };
        Recorded {
            at,
            entry: section.name.clone(),
            texts,
            is_correct,
        }
    };
    section.lines.iter().enumerate().map(read).collect()
}
