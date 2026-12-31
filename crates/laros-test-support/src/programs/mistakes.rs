//! The common mistakes, each with every error that's wanted.

use std::collections::BTreeSet;
use std::ops::Range;

use super::blocks::{Block, Section, read_blocks};
use super::folder;
use super::message::Message;
use super::project::{Project, programs_of};

/// A mistake that people make often.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    pub title: String,
    /// The errors of `docs/graph-plan.md` that it's a program for, as its notes name them: `E1`.
    pub rows: Vec<String>,
    pub project: Project,
    /// Every error that's wanted, in the order of the lines.
    pub wanted: Vec<Wanted>,
    /// The project after the quick fixes of its errors, all at once. `None`: no error has one.
    pub fixed: Option<Project>,
    /// The project put right, as the errors say. What the quick fixes leave is among them, unless an
    /// error has none.
    pub corrected: Vec<Project>,
    /// Correct programs that look like the wrong one.
    pub lookalikes: Vec<Project>,
}

/// An error that's wanted in the first file of a [`Mistake`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// Its line, from 1. `None`: it's about the whole file.
    pub line: Option<usize>,
    /// What it marks. `None`: the block doesn't say.
    pub mark: Option<Range<usize>>,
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
    let mut wanted = take_wanted(first);
    let (mut wrong, mut fixed) = (None, None);
    let (mut corrected, mut lookalikes) = (Vec::new(), Vec::new());
    for (section, what, placed) in programs_of(&sections) {
        match what {
            "wrong" if wrong.is_none() => {
                for line in wanted.iter_mut().filter_map(|wanted| wanted.line.as_mut()) {
                    *line += placed.lines_above;
                }
                wrong = Some(take_marks(section, &placed.project, &mut wanted));
            }
            "corrected" => corrected.push(placed.project),
            "lookalike" => lookalikes.push(placed.project),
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
        rows: rows_of(block),
        project,
        wanted,
        fixed,
        corrected,
        lookalikes,
    }
}

/// What stands in each `Row: E1.` of the block's notes.
fn rows_of(block: &Block) -> Vec<String> {
    let rows = block
        .lines
        .iter()
        .filter_map(|line| line.strip_prefix("Row: "));
    let row = |row: &str| match row.strip_suffix('.') {
        Some(name) if name.chars().all(|c| c.is_ascii_alphanumeric()) => name.to_owned(),
        _ => block
            .at
            .fail("a row stands on a line of its own, like `Row: E1.`"),
    };
    rows.map(row).collect()
}

/// `project` without its `«…»`, which are the marks of `wanted`: none, or one for each error on a
/// line.
fn take_marks(section: &Section, project: &Project, wanted: &mut [Wanted]) -> Project {
    let Some((project, marks)) = project.without_marks() else {
        section.at.fail("each `«` has its `»`");
    };
    if marks.is_empty() {
        return project;
    }
    let line_of = |mark: &Range<usize>| project.text()[..mark.start].matches('\n').count() + 1;
    let on_lines: Vec<&mut Wanted> = wanted
        .iter_mut()
        .filter(|wanted| wanted.line.is_some())
        .collect();
    let lines = on_lines.iter().filter_map(|wanted| wanted.line);
    if !marks.iter().map(line_of).eq(lines) {
        section
            .at
            .fail("a mistake has no `«…»`, or one for each error, on its line");
    }
    for (wanted, mark) in on_lines.into_iter().zip(marks) {
        wanted.mark = Some(mark);
    }
    project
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
            mark: None,
            message: message.unwrap_or_else(|problem| section.at.fail(&problem)),
        }
    });
    wanted.collect()
}
