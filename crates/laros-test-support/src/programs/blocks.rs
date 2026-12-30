//! Reads the blocks of a text file, and the sections of each.

use std::fs;
use std::path::Path;

/// What stands from a line `=== title` to the next one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub at: At,
    pub title: String,
    /// The lines above the first section.
    pub lines: Vec<String>,
    pub sections: Vec<Section>,
}

/// What stands from a line `--- name` to the next one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub at: At,
    pub name: String,
    /// Without the empty lines at the end.
    pub lines: Vec<String>,
}

/// A line of a file, from 1, to name in a message.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct At {
    pub file: String,
    pub line: usize,
}

impl At {
    /// Ends the test: `what` is wrong in the text file here.
    #[track_caller]
    pub fn fail(&self, what: &str) -> ! {
        panic!("{}:{}: {what}", self.file, self.line)
    }
}

/// The blocks of each text file in `folder`, in the order of their names.
pub(super) fn read_blocks(folder: &Path) -> Vec<Block> {
    let entries = fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    let mut files: Vec<_> = entries
        .map(|entry| entry.expect("a file of the folder").path())
        .collect();
    files.sort();
    files.iter().flat_map(|path| read_file(path)).collect()
}

/// The blocks of the text file `path`.
pub(super) fn read_file(path: &Path) -> Vec<Block> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let name = path.file_name().expect("a file's name").to_string_lossy();
    blocks_of(&name, &text)
}

/// The blocks of `text`, which stands in the file `name`.
pub fn blocks_of(name: &str, text: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let at = At {
            file: name.to_owned(),
            line: index + 1,
        };
        if let Some(title) = line.strip_prefix("=== ") {
            blocks.push(Block {
                at,
                title: title.to_owned(),
                lines: Vec::new(),
                sections: Vec::new(),
            });
            continue;
        }
        let Some(block) = blocks.last_mut() else {
            continue; // the file's introduction
        };
        if let Some(name) = line.strip_prefix("--- ") {
            block.sections.push(Section {
                at,
                name: name.to_owned(),
                lines: Vec::new(),
            });
            continue;
        }
        let lines = match block.sections.last_mut() {
            Some(section) => &mut section.lines,
            None => &mut block.lines,
        };
        lines.push(line.to_owned());
    }
    for block in &mut blocks {
        drop_empty_end(&mut block.lines);
        for section in &mut block.sections {
            drop_empty_end(&mut section.lines);
        }
    }
    blocks
}

fn drop_empty_end(lines: &mut Vec<String>) {
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
}
