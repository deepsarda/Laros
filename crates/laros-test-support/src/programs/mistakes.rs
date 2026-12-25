//! The common mistakes, each with every error that's wanted.

use std::collections::BTreeSet;

use super::blocks::{Block, Section, read_blocks};
use super::folder;
use super::message::Message;
use super::project::{Project, programs_of};

/// A mistake that people make often.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    pub title: String,
    pub project: Project,
    /// Every error that's wanted, in the order of the lines.
    pub wanted: Vec<Wanted>,
    /// The project after the quick fixes of its errors, all at once. `None`: no error has one.
    pub fixed: Option<Project>,
    /// The project put right, as the errors say. What the quick fixes leave is among them, unless an
    /// error has none.
    pub corrected: Vec<Project>,
}

/// An error that's wanted in the first file of a [`Mistake`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// Its line, from 1. `None`: it's about the whole file.
    pub line: Option<usize>,
    pub message: Message,
}

/// Every mistake of the files in `programs/mistakes/`.
#[must_use]
pub fn mistakes() -> Vec<Mistake> {
    mistakes_of(&read_blocks(&folder().join("mistakes")))
}

pub(super) fn mistakes_of(blocks: &[Block]) -> Vec<Mistake> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for block in blocks {
        if !seen.insert(&block.title) {
            block.at.fail("another mistake has this title already");
        }
        found.push(read_block(block));
    }
    found
}

fn read_block(block: &Block) -> Mistake {
    let mut sections = block.sections.clone();
    let Some(first) = sections.first_mut() else {
        block.at.fail("a mistake has a program");
    };
    let wanted = take_wanted(first);
    let (mut wrong, mut fixed) = (None, None);
    let mut corrected = Vec::new();
    for (section, what, placed) in programs_of(&sections) {
        match what {
            "wrong" if wrong.is_none() => wrong = Some(placed.project),
            "corrected" => corrected.push(placed.project),
            "after the quick fix" | "left by the quick fix" if fixed.is_none() => {
                fixed = Some(placed.project.clone());
                if what == "after the quick fix" {
                    corrected.push(placed.project);
                }
            }
            _ => section
                .at
                .fail(&format!("a mistake has no program {what:?}")),
        }
    }
    let Some(project) = wrong.filter(|_| !corrected.is_empty()) else {
        block
            .at
            .fail("a mistake has a program that's wrong, and the same one corrected");
    };
    Mistake {
        title: block.title.clone(),
        project,
        wanted,
        fixed,
        corrected,
    }
}

/// Takes the lines that start with `!!` out of `section`: one for each error of the line above, and
/// one more for each filled-in word that stands by itself.
fn take_wanted(section: &mut Section) -> Vec<Wanted> {
    let mut code = Vec::new();
    // The line that each error is on, and its lines.
    let mut said: Vec<(usize, Vec<String>)> = Vec::new();
    for line in section.lines.drain(..) {
        let Some(text) = line.strip_prefix("!! ") else {
            code.push(line);
            continue;
        };
        match (text.strip_prefix("  "), said.last_mut()) {
            (None, _) => said.push((code.len(), vec![text.to_owned()])),
            (Some(word), Some((line, lines))) if *line == code.len() => {
                lines.push(word.to_owned());
            }
            (Some(_), _) => section
                .at
                .fail(&format!("{text:?} stands below no error of its line")),
        }
    }
    section.lines = code;
    if said.is_empty() {
        section.at.fail("a mistake has an error at least");
    }
    let wanted = said.iter().map(|(line, lines)| {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let message = Message::read(lines[0], &lines[1..]);
        Wanted {
            line: (*line > 0).then_some(*line),
            message: message.unwrap_or_else(|problem| section.at.fail(&problem)),
        }
    });
    wanted.collect()
}
