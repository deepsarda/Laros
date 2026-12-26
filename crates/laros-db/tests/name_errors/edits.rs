//! What `laros fix` writes for an error, as the tests here compare it: the text and its place.

use std::ops::Range;

use laros_db::DbLocate;
use laros_diagnostics::{Anchor, Change, Locate, Place};

/// Text that `laros fix` writes into a file, which replaces nothing.
#[derive(Debug, Clone)]
pub(crate) enum Insertion {
    /// An import on a line of its own: above the first one, or at the top with an empty line below it.
    Import(String),
    /// Text in front of the first place where the file has `before`.
    Before { before: String, text: String },
}

impl Insertion {
    /// What it writes into the file `text`, and the place, which has no length.
    #[track_caller]
    pub(crate) fn into_file(self, text: &str) -> (String, Range<u32>) {
        let (at, written) = match self {
            Self::Import(import) if text.starts_with("import ") => (0, format!("{import}\n")),
            Self::Import(import) => match text.find("\nimport ") {
                Some(line_end) => (line_end + 1, format!("{import}\n")),
                None => (0, format!("{import}\n\n")),
            },
            Self::Before {
                before,
                text: written,
            } => {
                let at = text.find(&before);
                (at.unwrap_or_else(|| panic!("no {before:?}")), written)
            }
        };
        let at = u32::try_from(at).expect("a short text");
        (written, at..at)
    }
}

/// Where `anchor` is in its file.
#[track_caller]
pub(crate) fn bytes_of(locate: &DbLocate<'_>, anchor: &Anchor) -> Range<u32> {
    let range = locate.range(anchor);
    let range = range.unwrap_or_else(|| panic!("{anchor:?} places nowhere"));
    u32::from(range.start())..u32::from(range.end())
}

/// What `changes` of `source` write, and over what: from the first to the last, with what stands between them,
/// like the `ready` that a `(` and a `)` go around. One that inserts replaces nothing, so its place has no
/// length.
#[track_caller]
pub(crate) fn as_one_replacement(
    source: &str,
    changes: &[Change],
    bytes: impl Fn(&Anchor) -> Range<u32>,
) -> (String, Range<u32>) {
    let mut written = String::new();
    let mut over: Option<Range<u32>> = None;
    for change in changes {
        let Change::Text { at, place, text } = change else {
            panic!("the edit doesn't write text: {changes:?}");
        };
        let at = bytes(at);
        let at = match place {
            Place::Before => at.start..at.start,
            Place::After => at.end..at.end,
            Place::Replace => at,
        };
        let start = over.map_or(at.start, |before| {
            written += &source[before.end as usize..at.start as usize];
            before.start
        });
        over = Some(start..at.end);
        written += text;
    }
    (written, over.expect("a change"))
}

/// `words`, and what `laros fix` writes: its text, and where, when that isn't the error's own place.
pub(crate) fn with_rewrite(words: String, rewrite: Option<(&str, Option<Range<u32>>)>) -> String {
    let rewrite = rewrite.map_or_else(String::new, |(text, over)| {
        let over = over.map_or_else(String::new, |over| {
            format!(" over {}..{}", over.start, over.end)
        });
        format!(" [writes {text}{over}]")
    });
    words + &rewrite
}

/// `words`, and whether what `laros fix` writes changes what the program does.
pub(crate) fn with_safety(words: String, changes_the_program: bool) -> String {
    if changes_the_program {
        format!("{words} [changes what the code does]")
    } else {
        words
    }
}

/// `words`, and the path that `laros fix` gives the file, if any.
pub(crate) fn with_rename(words: String, rename: Option<&str>) -> String {
    match rename {
        Some(path) => format!("{words} [renames it to {path}]"),
        None => words,
    }
}
