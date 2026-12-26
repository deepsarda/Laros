//! The words and signs of other languages, each with the programs that show it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::blocks::{Block, Section, read_blocks};
use super::folder;
use super::message::Message;
use super::project::{Project, programs_of};

/// A word of another language at one place, and the programs that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordPrograms {
    /// Where the word stands, like `statement`.
    pub place: String,
    pub word: String,
    /// Programs with the word, each with this one error.
    pub mistakes: Vec<Wrong>,
    /// Programs written as the error says. What the quick fix leaves is among them, unless that has another
    /// error.
    pub corrected: Vec<Project>,
    /// Correct programs that look like the wrong ones.
    pub lookalikes: Vec<Project>,
}

/// A program with a word of another language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrong {
    pub project: Project,
    /// What the error marks, in the project's first file.
    pub mark: Range<usize>,
    /// The project as the quick fix leaves it, if there's one.
    pub fixed: Option<Project>,
}

impl WordPrograms {
    /// Its row of the words table, which is also what the list of those that wait has for it:
    /// `statement: elif`.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}: {}", self.place, self.word)
    }

    /// What its error says: its row, which has nothing to fill in but the word.
    #[must_use]
    pub fn message(&self) -> Message {
        Message {
            name: self.key(),
            filled: BTreeMap::new(),
        }
    }
}

/// Every word of the files in `programs/words/`, each once for each place.
#[must_use]
pub fn words() -> Vec<WordPrograms> {
    words_of(&read_blocks(&folder().join("words")))
}

pub(super) fn words_of(blocks: &[Block]) -> Vec<WordPrograms> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for block in blocks {
        for word in read_block(block) {
            if !seen.insert(word.key()) {
                block
                    .at
                    .fail(&format!("`{}` has a block already", word.key()));
            }
            found.push(word);
        }
    }
    found
}

/// Each word of `block`.
fn read_block(block: &Block) -> Vec<WordPrograms> {
    let Some((place, words)) = block.title.split_once(": ") else {
        block
            .at
            .fail("a block starts with a place and its words: `=== statement: elif`");
    };
    let mut mistakes: Vec<Wrong> = Vec::new();
    let (mut corrected, mut lookalikes) = (Vec::new(), Vec::new());
    for (section, what, placed) in programs_of(&block.sections) {
        let project = placed.project;
        match what {
            "wrong" => mistakes.push(marked(section, &project)),
            "after the quick fix" | "left by the quick fix" => {
                let Some(mistake) = mistakes.last_mut().filter(|wrong| wrong.fixed.is_none())
                else {
                    section.at.fail("this stands below no wrong program");
                };
                mistake.fixed = Some(project.clone());
                if what == "after the quick fix" {
                    corrected.push(project);
                }
            }
            "corrected" => corrected.push(project),
            "lookalike" => lookalikes.push(project),
            _ => section.at.fail(&format!("a word has no program {what:?}")),
        }
    }
    if mistakes.is_empty() || lookalikes.is_empty() {
        block
            .at
            .fail("a word has a wrong program and a lookalike at least");
    }
    let of_word = |word: &str| {
        let fill = |text: &str| text.replace('§', word);
        let each =
            |projects: &[Project]| projects.iter().map(|project| project.map(fill)).collect();
        let mistake = |wrong: &Wrong| {
            let text = wrong.project.text();
            let start = fill(&text[..wrong.mark.start]).len();
            Wrong {
                project: wrong.project.map(fill),
                mark: start..start + fill(&text[wrong.mark.clone()]).len(),
                fixed: wrong.fixed.as_ref().map(|fixed| fixed.map(fill)),
            }
        };
        WordPrograms {
            place: place.to_owned(),
            word: word.to_owned(),
            mistakes: mistakes.iter().map(mistake).collect(),
            corrected: each(&corrected),
            lookalikes: each(&lookalikes),
        }
    };
    words.split(", ").map(of_word).collect()
}

/// `project` without the `«` and the `»` of its first file, which stand around what's marked.
fn marked(section: &Section, project: &Project) -> Wrong {
    let marked = project.without_marks();
    let Some((project, [mark])) =
        marked.and_then(|(project, marks)| Some((project, <[_; 1]>::try_from(marks).ok()?)))
    else {
        section.at.fail("a wrong program has one `«…»`");
    };
    Wrong {
        project,
        mark,
        fixed: None,
    }
}
