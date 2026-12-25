//! A program: one file or more, some of them in a frame.

use std::ops::Range;
use std::sync::OnceLock;

use super::blocks::{Section, read_file};
use super::{folder, with_characters};

/// Where the first program of a block stands if it names no place.
const USUAL_FILE: &str = "lib/a.lr";

/// The files of a program, each with its path. The first is the one that a block is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub files: Vec<(String, String)>,
}

impl Project {
    /// The path of the file that a block is about.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.files[0].0
    }

    /// The text of that file.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.files[0].1
    }

    /// The same project with another text in that file.
    #[must_use]
    pub fn with_text(&self, text: impl Into<String>) -> Self {
        let mut files = self.files.clone();
        files[0].1 = text.into();
        Self { files }
    }

    /// The same project without the `«` and the `»` of that file, and what stands between each two of
    /// them. `None`: they don't stand in pairs.
    pub(super) fn without_marks(&self) -> Option<(Self, Vec<Range<usize>>)> {
        let mut parts = self.text().split('«');
        let mut text = parts.next()?.to_owned();
        let mut marks = Vec::new();
        for part in parts {
            let (marked, after) = part.split_once('»')?;
            let start = text.len();
            text.push_str(marked);
            marks.push(start..text.len());
            text.push_str(after);
        }
        (!text.contains('»')).then(|| (self.with_text(text), marks))
    }

    pub(super) fn map(&self, change: impl Fn(&str) -> String) -> Self {
        let files = self.files.iter();
        Self {
            files: files
                .map(|(path, text)| (path.clone(), change(text)))
                .collect(),
        }
    }
}

/// Code that stands around a program, whose place is its line with the `§` alone.
struct Frame {
    name: String,
    path: String,
    before: String,
    /// What the line with the `§` starts with.
    indentation: String,
    after: String,
}

fn frames() -> &'static [Frame] {
    static FRAMES: OnceLock<Vec<Frame>> = OnceLock::new();
    FRAMES.get_or_init(|| {
        let blocks = read_file(&folder().join("frames.txt"));
        let frame = |block: super::blocks::Block| {
            let [section] = &block.sections[..] else {
                block.at.fail("a frame has one file");
            };
            let place = section.lines.iter().position(|line| line.trim() == "§");
            let Some(place) = place else {
                section.at.fail("a frame has a line with a `§` alone");
            };
            let whole = |lines: &[String]| lines.iter().map(|line| format!("{line}\n")).collect();
            Frame {
                name: block.title,
                path: section.name.clone(),
                before: whole(&section.lines[..place]),
                indentation: section.lines[place].replace('§', ""),
                after: whole(&section.lines[place + 1..]),
            }
        };
        blocks.into_iter().map(frame).collect()
    })
}

/// A program as a block has it, and where it stands.
#[derive(Debug, Clone)]
pub(super) struct Placed {
    pub(super) place: String,
    /// How many lines its frame has above it.
    pub(super) lines_above: usize,
    pub(super) project: Project,
}

/// Reads the sections of a block: what each is, like `wrong`, with its program.
pub(super) fn programs_of(sections: &[Section]) -> Vec<(&Section, &str, Placed)> {
    let mut found: Vec<(&Section, &str, Placed)> = Vec::new();
    let mut has_own_files = false;
    for section in sections {
        if let Some(path) = section.name.strip_prefix("with ") {
            let Some((_, _, placed)) = found.last_mut() else {
                section.at.fail("this file stands with no program");
            };
            if !has_own_files {
                placed.project.files.truncate(1);
                has_own_files = true;
            }
            let file = (path.to_owned(), text_of(&section.lines, ""));
            placed.project.files.push(file);
            continue;
        }
        has_own_files = false;
        let (what, place) = match section.name.split_once(", ") {
            Some((what, place)) => (what, Some(place)),
            None => (&section.name[..], None),
        };
        let first = found.first().map(|(.., placed)| placed);
        let place = place.unwrap_or_else(|| first.map_or(USUAL_FILE, |first| &first.place));
        let (lines_above, file) = in_place(section, place);
        let mut files = vec![file];
        if let Some(first) = first.filter(|first| first.place == place) {
            files.extend_from_slice(&first.project.files[1..]);
        }
        let place = place.to_owned();
        let project = Project { files };
        let placed = Placed {
            place,
            lines_above,
            project,
        };
        found.push((section, what, placed));
    }
    found
}

/// The file at `place`, a path or a frame's name, with the lines of `section`, and how many lines
/// stand above them.
fn in_place(section: &Section, place: &str) -> (usize, (String, String)) {
    if let Some(frame) = frames().iter().find(|frame| frame.name == place) {
        let code = text_of(&section.lines, &frame.indentation);
        let text = format!("{}{code}{}", frame.before, frame.after);
        return (frame.before.lines().count(), (frame.path.clone(), text));
    }
    if !place.contains('.') {
        section
            .at
            .fail(&format!("{place:?} is no file and no frame"));
    }
    (0, (place.to_owned(), text_of(&section.lines, "")))
}

fn text_of(lines: &[String], indentation: &str) -> String {
    let line = |line: &String| match &line[..] {
        "" => String::from("\n"),
        line => format!("{indentation}{}\n", with_characters(line)),
    };
    lines.iter().map(line).collect()
}
