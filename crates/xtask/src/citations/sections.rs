//! Following the heading paths comments cite the document by, like
//! `Language specification → Modules → Imports, rule 14`.
//!
//! **What a path is.** An arrow, `→` or `->`, with a heading's title right before it. Each title
//! after that one must be a section somewhere under the one before it: a heading, or a paragraph,
//! an item or a row that starts with its title in bold, as the document names its smaller parts.
//! Whatever follows a title (`, rule 14`, `: its example`) isn't read. An arrow with no title
//! before it (`a → b`, `-> bool`) cites nothing.
//!
//! **How a title may be written**: whole; without its number; by its number alone
//! (`API reference → 19.1`); or only what stands before its first colon.

use std::collections::BTreeMap;
use std::ops::Range;

use laros_docs::{BlockEvent, scan_blocks};

use crate::citations::passage::plain;

/// The mark on a heading of a feature that ships later, which no citation repeats.
const LATER_MARK: &str = "*(later)*";

/// The level of a part named in bold: under every heading.
const BOLD_LEVEL: u8 = 7;

/// The sections of the document, and the parts of them named in bold, in the order they're
/// written.
#[derive(Debug)]
pub(super) struct Sections {
    list: Vec<Section>,
    /// The headings a path may start with, by each way their titles are written.
    starts: BTreeMap<String, Vec<usize>>,
}

#[derive(Debug)]
struct Section {
    /// Each way its title is written.
    names: Vec<String>,
    level: u8,
    /// The index after the last section under it: everything under it follows it.
    end: usize,
}

/// What following the paths of one passage gives.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Followed {
    /// How many titles led to a section.
    pub(super) followed: usize,
    pub(super) stale: Vec<StaleTitle>,
}

/// A title in a path that names no section under the one before it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct StaleTitle {
    /// Where the title starts in the passage.
    pub(super) offset: usize,
    pub(super) title: String,
    pub(super) under: String,
}

impl Sections {
    /// The sections of `doc`, the document's text.
    ///
    /// # Errors
    ///
    /// The document's fences can't be read, so neither can its headings.
    pub(super) fn read(doc: &str) -> Result<Self, String> {
        let lines: Vec<&str> = doc.lines().collect();
        let mut list: Vec<Section> = Vec::new();
        for event in scan_blocks(doc)? {
            let (level, title) = match event {
                BlockEvent::Heading { level, title, .. } => (level, title),
                BlockEvent::ProseLine { line } => match bold_title(lines[line - 1]) {
                    Some(title) => (BOLD_LEVEL, title.to_owned()),
                    None => continue,
                },
                BlockEvent::CodeFence { .. } => continue,
            };
            list.push(Section {
                names: names(&title),
                level,
                end: 0,
            });
        }
        // A section ends where the next one of its level or a higher one starts.
        for index in 0..list.len() {
            let level = list[index].level;
            list[index].end = list[index + 1..]
                .iter()
                .position(|next| next.level <= level)
                .map_or(list.len(), |after| index + 1 + after);
        }
        let mut starts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, section) in list.iter().enumerate() {
            for name in &section.names {
                // Neither a number nor a lowercase word is enough to say a path starts there.
                if section.level < BOLD_LEVEL && name.contains(char::is_uppercase) {
                    starts.entry(name.clone()).or_default().push(index);
                }
            }
        }
        Ok(Self { list, starts })
    }

    /// Follows every path in `text`, a passage of prose.
    pub(super) fn follow_paths(&self, text: &str) -> Followed {
        let mut out = Followed::default();
        // The sections the last title led to, and where it ends in the text.
        let mut last: Option<(Vec<usize>, Range<usize>)> = None;
        for arrow in arrows(text) {
            let before = text[..arrow.start].trim_end();
            let holder = match last.take() {
                Some((sections, title)) if title.end == before.len() => Some((sections, title)),
                _ => self.title_that_ends(before),
            };
            let Some((holders, holder_title)) = holder else {
                continue;
            };
            let offset = text.len() - text[arrow.end..].trim_start().len();
            let (sections, len) = self.title_that_starts(&text[offset..], &holders);
            if sections.is_empty() {
                out.stale.push(StaleTitle {
                    offset,
                    title: written_title(&text[offset..]).to_owned(),
                    under: text[holder_title].to_owned(),
                });
            } else {
                out.followed += 1;
                last = Some((sections, offset..offset + len));
            }
        }
        out
    }

    /// The headings whose title, the longest that fits, ends `text`, and where it stands there.
    fn title_that_ends(&self, text: &str) -> Option<(Vec<usize>, Range<usize>)> {
        text.char_indices()
            .filter(|&(at, _)| !text[..at].ends_with(is_word))
            .find_map(|(at, _)| Some((self.starts.get(&text[at..])?.clone(), at..text.len())))
    }

    /// The sections under any of `holders` whose title, the longest that fits, starts `text`,
    /// and its length there.
    fn title_that_starts(&self, text: &str, holders: &[usize]) -> (Vec<usize>, usize) {
        let mut found: (Vec<usize>, usize) = (Vec::new(), 0);
        for &holder in holders {
            let under = &self.list[holder + 1..self.list[holder].end];
            for (index, section) in (holder + 1..).zip(under) {
                for name in &section.names {
                    if name.len() < found.1 || !starts_with_title(text, name) {
                        continue;
                    }
                    if name.len() > found.1 {
                        found = (Vec::new(), name.len());
                    }
                    found.0.push(index);
                }
            }
        }
        // One section may fit by two of its names, or stand under two holders.
        found.0.sort_unstable();
        found.0.dedup();
        found
    }
}

/// Each way `title` is written, none empty.
fn names(title: &str) -> Vec<String> {
    let title = plain(&title.replace(LATER_MARK, ""));
    let title = title.trim();
    let mut names = vec![title.to_owned()];
    if let Some((number, rest)) = title.split_once(' ')
        && number.starts_with(|c: char| c.is_ascii_digit())
        && number.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    {
        names.push(number.trim_end_matches('.').to_owned());
        names.push(rest.to_owned());
    }
    let short: Vec<String> = names
        .iter()
        .filter_map(|name| Some(name.split_once(": ")?.0.to_owned()))
        .collect();
    names.extend(short);
    names.retain(|name| !name.is_empty());
    names
}

/// The bold title `line` starts with, after a list's or a table row's marker; `None` for a line
/// that starts with none.
fn bold_title(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let line = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let line = ["- ", "* ", ". ", "| "]
        .iter()
        .find_map(|marker| line.strip_prefix(marker))
        .unwrap_or(line);
    let (title, _) = line.trim_start().strip_prefix("**")?.split_once("**")?;
    Some(title.trim_end_matches(['.', ':']))
}

/// The arrows of `text`, `→` and `->`, but not the end of a `-->`.
fn arrows(text: &str) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = ["→", "->"]
        .iter()
        .flat_map(|arrow| text.match_indices(arrow))
        .filter(|&(at, _)| !text[..at].ends_with('-'))
        .map(|(at, arrow)| at..at + arrow.len())
        .collect();
    found.sort_by_key(|arrow| arrow.start);
    found
}

/// Whether `text` starts with the title `name`, whole: `19.1` doesn't start `19.10`, and `1`
/// doesn't start `1.2`.
fn starts_with_title(text: &str, name: &str) -> bool {
    text.strip_prefix(name).is_some_and(|rest| {
        let deeper_number = rest
            .strip_prefix('.')
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
        !rest.starts_with(is_word) && !deeper_number
    })
}

/// What a report shows of a title that names no section: the words up to the first sign that
/// ends one.
fn written_title(text: &str) -> &str {
    let end = text
        .find(|c: char| ",;:()→".contains(c))
        .unwrap_or(text.len());
    text[..end].trim_end().trim_end_matches('.')
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
