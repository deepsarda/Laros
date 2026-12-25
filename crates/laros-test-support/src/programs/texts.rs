//! The code of the programs, for the random tests: they put it in other places and change it.

use std::fs;
use std::path::Path;

use super::blocks::read_blocks;
use super::{folder, unescaped};

/// The code of each program in `programs/words/` and `programs/mistakes/`, as its section has it,
/// without the frame around it.
pub(crate) fn code_of_programs() -> Vec<String> {
    let mut texts = code_in(&folder().join("words"), |title| {
        let (_, words) = title.split_once(": ").expect("a place and its words");
        words.split(", ").map(str::to_owned).collect()
    });
    texts.extend(code_in(&folder().join("mistakes"), |_| vec![String::new()]));
    texts
}

/// The code of each section in the files of `folder`, once for each word that `words_of` finds in the
/// block's title.
fn code_in(folder: &Path, words_of: impl Fn(&str) -> Vec<String>) -> Vec<String> {
    let mut texts = Vec::new();
    for block in read_blocks(folder) {
        for word in words_of(&block.title) {
            for section in &block.sections {
                let is_code = |line: &&String| !line.starts_with("!! ");
                let lines = section.lines.iter().filter(is_code);
                let code: String = lines.map(|line| format!("{line}\n")).collect();
                texts.push(code.replace('§', &word).replace(['«', '»'], ""));
            }
        }
    }
    texts
}

/// The strings of tests that are gone: `programs/strings.txt`. Some have a `§`, where such a test put
/// something of its own.
pub(crate) fn kept_strings() -> Vec<String> {
    let text = fs::read_to_string(folder().join("strings.txt")).expect("the kept strings");
    let lines = text.lines().skip_while(|line| !line.is_empty()).skip(1);
    lines.map(unescaped).collect()
}
