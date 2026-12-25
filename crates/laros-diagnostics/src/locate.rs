//! Placing diagnostics: each anchor becomes a file, line and column only when a list is printed
//! (Compiler → 12. Diagnostics → Anchors: where a diagnostic points, "Turning an anchor into a
//! place"; From one diagnostic to the terminal, the editor and --json).
//!
//! The source maps live with the stages that make them, so this crate names what it needs as
//! one trait, [`Locate`], which the query database implements once over the current trees.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

use laros_base::{FilePath, ImportKey, ItemKey, TextRange};

use crate::{
    Anchor, Arg, BodyNode, BodyRef, Code, CommandKind, Diagnostic, ImportPart, ItemPart, LineMap,
    MessageLine, PlacedDiagnostic, PlacedLink, ShownCode, Source, sort_placed,
};

/// Where each kind of anchor is in the current text: the source maps' side of placing.
pub trait Locate: Source {
    /// The range of a part of a declaration, through its file's item source map.
    fn item_range(&self, item: &ItemKey, part: ItemPart) -> Option<TextRange>;

    /// The range of a part of an import, through its file's item source map.
    fn import_range(&self, import: &ImportKey, part: ImportPart) -> Option<TextRange>;

    /// The range of a node of a declaration's body, through that body's source map.
    fn body_range(&self, body: &BodyRef, node: BodyNode) -> Option<TextRange>;

    /// The line map of `file`'s current text, for lines and columns.
    fn line_map(&self, file: &FilePath) -> Option<LineMap>;

    /// The range `anchor` names in its file: its own for a syntax or text anchor, the source
    /// maps' for an id; `None` for a whole file, the project, or a node that's gone.
    fn range(&self, anchor: &Anchor) -> Option<TextRange> {
        match anchor {
            Anchor::Syntax { range, .. } | Anchor::Text { range, .. } => Some(*range),
            Anchor::Item { item, part } => self.item_range(item, *part),
            Anchor::Import { import, part } => self.import_range(import, *part),
            Anchor::Body { body, node } => self.body_range(body, *node),
            Anchor::File(_) | Anchor::Project => None,
        }
    }
}

/// The place `anchor` names, printed `path:line` with the path from the project root, or a whole
/// file's path alone; `None` for the project, or a node that's gone. It's what
/// [`Source::place`] prints for an [`crate::Arg::At`], so a [`Locate`] implements `place` with
/// it.
#[must_use]
pub fn place_text(locate: &dyn Locate, anchor: &Anchor) -> Option<String> {
    let file = anchor.file()?;
    if let Anchor::File(_) = anchor {
        return Some(file.as_str().to_owned());
    }
    let line = line_number(locate, anchor)?;
    Some(format!("{}:{line}", file.as_str()))
}

/// The line `anchor` starts on, counted from 1; `None` for a whole file, the project, or a node
/// that's gone. A [`Locate`] implements [`Source::line`] with it, for an [`crate::Arg::Line`].
#[must_use]
pub fn line_number(locate: &dyn Locate, anchor: &Anchor) -> Option<u32> {
    let range = locate.range(anchor)?;
    let lines = locate.line_map(anchor.file()?)?;
    let (line, _) = lines.to_code_point_1based(range.start());
    Some(line)
}

/// Places a collected list for `command`: merges equal diagnostics ([`merge`]), then settles
/// each one's severity, fills its text, turns its anchors into places, and sorts the list by
/// `(file, line, column)` ([`sort_placed`]).
#[must_use]
pub fn place_all(
    diagnostics: &[Diagnostic],
    locate: &dyn Locate,
    command: CommandKind,
) -> Vec<PlacedDiagnostic> {
    let mut lines = LineMaps {
        locate,
        maps: BTreeMap::new(),
    };
    let placed = merge(diagnostics)
        .iter()
        .map(|diagnostic| place(diagnostic, &mut lines, command))
        .collect();
    sort_placed(placed)
}

/// Merges a collected list's equal diagnostics into one each, which counts the others in
/// `more` (What stops a flood of follow-on errors, rule 7). Diagnostics are equal by code,
/// anchor and args, before any is placed; a graph error's copies, which carry a chain, by
/// code and the anchors of its two ends, the refused end and the chain's start, since the
/// args that name a route differ from route to route. The first copy in the list's order is
/// the one kept, with its chain.
#[must_use]
pub fn merge(diagnostics: &[Diagnostic]) -> Vec<Diagnostic> {
    let mut merged: Vec<Diagnostic> = Vec::new();
    // Read only to find a copy's first: the list keeps its own order.
    let mut first_of: HashMap<MergeKey<'_>, usize> = HashMap::new();
    for diagnostic in diagnostics {
        match first_of.entry(MergeKey::of(diagnostic)) {
            Entry::Occupied(first) => {
                let kept = &mut merged[*first.get()];
                kept.more = kept.more.saturating_add(1).saturating_add(diagnostic.more);
            }
            Entry::Vacant(slot) => {
                slot.insert(merged.len());
                merged.push(diagnostic.clone());
            }
        }
    }
    merged
}

/// What makes two diagnostics copies of one mistake, for [`merge`].
#[derive(PartialEq, Eq, Hash)]
enum MergeKey<'a> {
    Equal {
        code: Code,
        anchor: &'a Anchor,
        args: &'a [Arg],
    },
    /// A graph error: its refused end, where it's anchored, and its chain's start.
    Ends {
        code: Code,
        refused: &'a Anchor,
        start: &'a Anchor,
    },
}

impl<'a> MergeKey<'a> {
    fn of(diagnostic: &'a Diagnostic) -> Self {
        match diagnostic.chain.first() {
            Some(start) => Self::Ends {
                code: diagnostic.code,
                refused: &diagnostic.anchor,
                start: &start.at,
            },
            None => Self::Equal {
                code: diagnostic.code,
                anchor: &diagnostic.anchor,
                args: &diagnostic.args,
            },
        }
    }
}

/// Each file's line map, read once per list.
struct LineMaps<'a> {
    locate: &'a dyn Locate,
    maps: BTreeMap<FilePath, Option<LineMap>>,
}

impl LineMaps<'_> {
    fn map(&mut self, file: &FilePath) -> Option<&LineMap> {
        let locate = self.locate;
        self.maps
            .entry(file.clone())
            .or_insert_with(|| locate.line_map(file))
            .as_ref()
    }
}

fn place(
    diagnostic: &Diagnostic,
    lines: &mut LineMaps<'_>,
    command: CommandKind,
) -> PlacedDiagnostic {
    let locate = lines.locate;
    let code = diagnostic.code;
    let row = code.row();
    let file = diagnostic.anchor.file().cloned();
    let place = file.as_ref().and_then(|file| {
        let range = locate.range(&diagnostic.anchor)?;
        let map = lines.map(file)?;
        Some((map.to_json_range(range), map.source_line(range)))
    });
    let (range, source_line) = place.unzip();
    let chain = diagnostic
        .chain
        .iter()
        .filter_map(|link| {
            let file = link.at.file()?.clone();
            let range = locate.range(&link.at)?;
            let (line, column) = lines.map(&file)?.to_code_point_1based(range.start());
            Some(PlacedLink {
                text: locate
                    .quote(&link.at, MessageLine::First)
                    .map(ShownCode::into_text)
                    .unwrap_or_default(),
                note: link.note.print(locate, MessageLine::First),
                file,
                line,
                column,
            })
        })
        .collect();
    PlacedDiagnostic {
        code,
        severity: row.severity.settle(command),
        lint: row.lint,
        message: code.message_in(&diagnostic.args, locate),
        fix: code.fix_in(&diagnostic.args, locate),
        file,
        range,
        source_line,
        chain,
        more: diagnostic.more,
        count_in_text: row.count_in_text,
    }
}
