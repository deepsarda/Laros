//! What `laros fix` writes for an error, as the tests here compare it: the text and its place.

use std::ops::Range;

use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{Anchor, Change, Locate, Place};

use crate::fp;

/// Text that `laros fix` writes at a place of its own, not over the error's.
#[derive(Debug, Clone)]
pub(crate) enum Insertion {
    /// An import on a line of its own: above the first one, or at the top with an empty line below it.
    Import(String),
    /// Text in front of the first place where the file has `before`.
    Before { before: String, text: String },
    /// Text in place of the first `over` in the file.
    Over { over: String, text: String },
}

impl Insertion {
    /// What it writes into the file `text`, and the place, which has no length where it replaces nothing.
    #[track_caller]
    pub(crate) fn into_file(self, text: &str) -> (String, Range<u32>) {
        let mut replaced = 0;
        let find = |it: &str| text.find(it).unwrap_or_else(|| panic!("no {it:?}"));
        let (at, written) = match self {
            Self::Import(import) if text.starts_with("import ") => (0, format!("{import}\n")),
            Self::Import(import) => match text.find("\nimport ") {
                Some(line_end) => (line_end + 1, format!("{import}\n")),
                None => (0, format!("{import}\n\n")),
            },
            Self::Before {
                before,
                text: written,
            } => (find(&before), written),
            Self::Over {
                over,
                text: written,
            } => {
                replaced = over.len();
                (find(&over), written)
            }
        };
        let place = |at: usize| u32::try_from(at).expect("a short text");
        (written, place(at)..place(at + replaced))
    }
}

/// Where `anchor` is in its file.
#[track_caller]
pub(crate) fn bytes_of(locate: &DbLocate<'_>, anchor: &Anchor) -> Range<u32> {
    let range = locate.range(anchor);
    let range = range.unwrap_or_else(|| panic!("{anchor:?} places nowhere"));
    u32::from(range.start())..u32::from(range.end())
}

/// Text that `laros fix` writes, and what it writes it over.
pub(crate) type Replacement = (String, Range<u32>);

/// What `changes` of `source` write, and over what. Those on one line are one, with what stands between them,
/// like the `ready` that a `(` and a `)` go around. One that inserts replaces nothing, so its place has no
/// length.
#[track_caller]
pub(crate) fn as_replacements(
    source: &str,
    changes: &[Change],
    bytes: impl Fn(&Anchor) -> Range<u32>,
) -> Vec<Replacement> {
    let mut found: Vec<Replacement> = Vec::new();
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
        let between = found
            .last()
            .map(|(_, over)| &source[over.end as usize..at.start as usize]);
        match (found.last_mut(), between) {
            (Some((written, over)), Some(between)) if !between.contains('\n') => {
                *written += between;
                *written += text;
                over.end = at.end;
            }
            _ => found.push((text.clone(), at)),
        }
    }
    found
}

/// The `text` of the file `path` with those of `changes` written that are in it.
#[track_caller]
pub(crate) fn with_changes(db: &LarosDb, changes: &[Change], path: &str, text: &str) -> String {
    let (locate, path) = (DbLocate::new(db), fp(path));
    let is_in_it =
        |change: &&Change| matches!(change, Change::Text { at, .. } if at.file() == Some(&path));
    let changes: Vec<Change> = changes.iter().filter(is_in_it).cloned().collect();
    let written = as_replacements(text, &changes, |at| bytes_of(&locate, at));
    let mut text = text.to_owned();
    for (written, over) in written.iter().rev() {
        text.replace_range(over.start as usize..over.end as usize, written);
    }
    text
}

/// `words`, and what `laros fix` writes for an error at `error`: each text, and where, when that isn't the
/// error's own place.
pub(crate) fn with_rewrites(
    words: String,
    rewrites: &[Replacement],
    error: Option<&Range<u32>>,
) -> String {
    rewrites.iter().fold(words, |words, (text, over)| {
        let place = if Some(over) == error {
            String::new()
        } else {
            format!(" over {}..{}", over.start, over.end)
        };
        format!("{words} [writes {text}{place}]")
    })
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
