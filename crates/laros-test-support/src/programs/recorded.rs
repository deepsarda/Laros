//! Texts that are kept with the first line that has an error. The advice for code of other languages
//! was once tested with them, in every combination of its parts. A change that takes an error away
//! shows here.
//!
//! ```text
//! === What these texts are
//! --- body
//! 1 | until (§) { g() }\n
//! - | x = !a\n
//! --- for each §
//! not a == b
//! ```
//!
//! Each section is named for the part of the grammar that its texts go through. A text stands behind
//! the number of its line with an error, or behind a `-` if it's correct. It's on one line, with
//! `\n`, `\r`, `\t` and `\\`. One with a `§` stands for a text with each of the lines in the block's
//! last section.
//!
//! The numbers are written by the test, with `LAROS_UPDATE_RECORDS=1`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use super::blocks::{At, Block, Section, read_blocks};
use super::{folder, unescaped, updates_records};

/// The name of the section with what stands for the `§`.
const FILLINGS: &str = "for each §";

/// The first line of a text that has an error, from 1. `None`: it's correct.
type FirstError = Option<usize>;

/// A line of the files, with the texts that it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Recorded {
    pub(super) at: At,
    /// The part of the grammar that the texts go through: `body`, `content` or `file`.
    pub(super) entry: String,
    pub(super) texts: Vec<String>,
    pub(super) first_error: FirstError,
}

/// Asserts that each recorded text has its first error where it's recorded, and that a correct one has
/// none. `first_error` finds it, from the part of the grammar and the text.
///
/// With [`updates_records`] it writes down the lines of errors that moved. An error that's gone, or
/// that's new in a correct text, fails even then.
#[track_caller]
pub fn assert_as_recorded(first_error: impl Fn(&str, &str) -> FirstError) {
    let folder = folder().join("recorded");
    let compared = compare(&recorded_in(&read_blocks(&folder)), first_error);
    let mut wrong = compared.wrong;
    if updates_records() {
        for (name, lines) in &compared.moved {
            let path = folder.join(name);
            let text = fs::read_to_string(&path).expect("a file of recorded texts");
            fs::write(&path, with_lines(&text, lines)).expect("the file is written");
        }
    } else {
        for (name, lines) in &compared.moved {
            let of_file = lines
                .iter()
                .map(|(at, line)| format!("{name}:{at}: the first error is on line {line} now"));
            wrong.extend(of_file);
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// How the recorded texts differ from what's found in them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Compared {
    /// The lines whose first error stands on another line than recorded, by their file: the line in
    /// it, and the number to write there.
    pub(super) moved: BTreeMap<String, Vec<(usize, usize)>>,
    /// Errors that are gone, and those that are new in a correct text.
    pub(super) wrong: Vec<String>,
}

pub(super) fn compare(
    recorded: &[Recorded],
    first_error: impl Fn(&str, &str) -> FirstError,
) -> Compared {
    let mut compared = Compared::default();
    for line in recorded {
        let At { file, line: at } = &line.at;
        let mut lines = BTreeSet::new();
        for text in &line.texts {
            let what = match (line.first_error, first_error(&line.entry, text)) {
                (Some(_), Some(line)) => {
                    lines.insert(line);
                    continue;
                }
                (None, None) => continue,
                (Some(_), None) => "the error is gone",
                (None, Some(_)) => "a correct text has an error",
            };
            compared
                .wrong
                .push(format!("{file}:{at}: {what}: {text:?}"));
        }
        let lines: Vec<usize> = lines.into_iter().collect();
        match lines[..] {
            [now] if line.first_error != Some(now) => {
                let of_file = compared.moved.entry(file.clone()).or_default();
                of_file.push((*at, now));
            }
            [] | [_] => {}
            _ => compared.wrong.push(format!(
                "{file}:{at}: its texts have their first errors on several lines: {lines:?}"
            )),
        }
    }
    compared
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
        let Some((first_error, text)) = line.split_once(" | ") else {
            at.fail("a recorded text stands behind its line's number, or a `-`, and a ` | `");
        };
        let first_error = match first_error {
            "-" => None,
            number => match number.parse() {
                Ok(line) if line > 0 => Some(line),
                _ => at.fail(&format!("{number:?} is no number of a line")),
            },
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
            first_error,
        }
    };
    section.lines.iter().enumerate().map(read).collect()
}

/// `text` with other numbers of lines: each of `changes` is a line of the text, and the number to
/// write there.
pub(super) fn with_lines(text: &str, changes: &[(usize, usize)]) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    for &(at, number) in changes {
        let line = &mut lines[at - 1];
        let (_, text) = line.split_once(" | ").expect("a recorded text");
        *line = format!("{number} | {text}");
    }
    lines.join("\n") + "\n"
}
