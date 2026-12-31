//! Where the diagnostics point. Every anchor names a place inside its file: the range it
//! holds, or the one the source maps give it. Only a whole file and the project have none, so
//! an anchor the source maps can't place is a failure, and so is a placed diagnostic whose file,
//! line or column isn't the one its anchor names, worked out here from the text alone.
//!
//! It's asked of what `diagnostics_in_project` and `project_and_route_diagnostics` give, all that people can see.
//! What the types and the graph say of a declaration with a syntax error isn't in there: that may be about a part that
//! was lost, which has no place.

use laros_base::{FilePath, TextRange};
use laros_db::{DbLocate, LarosDb};
use laros_diagnostics::{
    Anchor, Code, Diagnostic, JsonRange, LineMap, Locate, PlacedDiagnostic, merge,
};
use laros_test_support::fuzz::Failure;

use crate::pipeline::ProjectFile;

/// Every anchor of every diagnostic of `list` (its own, its quotes', its chain's, its edit's)
/// has a range inside its file's text, on character boundaries, unless it names the whole file
/// or the project. Checked before placing, which would otherwise stop at the first.
pub(crate) fn check_anchors(
    db: &LarosDb,
    files: &[ProjectFile],
    list: &[Diagnostic],
) -> Result<(), Failure> {
    let locate = DbLocate::new(db);
    for diagnostic in list {
        let code = diagnostic.code();
        let mut diagnostic = diagnostic.clone();
        for anchor in diagnostic.anchors_mut() {
            check_anchor(&locate, files, code, anchor)?;
        }
    }
    Ok(())
}

fn check_anchor(
    locate: &DbLocate<'_>,
    files: &[ProjectFile],
    code: Code,
    anchor: &Anchor,
) -> Result<(), Failure> {
    let Some(path) = anchor.file() else {
        return Ok(());
    };
    let Some(ProjectFile { text, .. }) = files.iter().find(|f| f.path == *path) else {
        return Err(Failure::new(
            "ranges in bounds",
            format!("{code:?} names a file that isn't in the project"),
            format!("{anchor:?}"),
        ));
    };
    let Some(range) = locate.range(anchor) else {
        if matches!(anchor, Anchor::File(_)) {
            return Ok(());
        }
        return Err(Failure::new(
            "every anchor has a place",
            format!("{code:?} has an anchor no source map places"),
            format!("{anchor:?}"),
        ));
    };
    let (start, end) = (usize::from(range.start()), usize::from(range.end()));
    let fault = if end > text.len() {
        "ends past the file"
    } else if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        "splits a character"
    } else {
        // Where an editor puts it: checked for a panic only.
        let _ = LineMap::new(text.as_str()).to_lsp_range(range);
        return Ok(());
    };
    let which = match anchor.direct_range() {
        Some(_) => "range",
        None => "placed range",
    };
    Err(Failure::new(
        "ranges in bounds",
        format!("{code:?} has a {which} that {fault}"),
        format!(
            "{code:?} at {range:?} of {path} ({} bytes): {anchor:?}",
            text.len()
        ),
    ))
}

/// The place of one diagnostic, or of one link of its chain.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    /// `None` for the project.
    file: Option<FilePath>,
    /// `None` for a whole file.
    range: Option<JsonRange>,
}

/// One diagnostic's code, place and copies, and where each link of its chain starts.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Placed {
    place: Place,
    code: String,
    more: u32,
    chain: Vec<(FilePath, u32, u32)>,
}

/// `placed` is the project's diagnostics `unplaced`, each once, at the file, the lines and the
/// columns its anchor names, in the order they're printed: the project's, then each file's in
/// path order, the whole file's first, then by line and column.
pub(crate) fn check_placed(
    db: &LarosDb,
    files: &[ProjectFile],
    unplaced: &[Diagnostic],
    placed: &[PlacedDiagnostic],
) -> Result<(), Failure> {
    let locate = DbLocate::new(db);
    let text_of = |path: &FilePath| {
        let file = files.iter().find(|f| f.path == *path);
        file.expect("checked with the anchors").text.as_str()
    };
    let place = |anchor: &Anchor| Place {
        file: anchor.file().cloned(),
        range: anchor
            .file()
            .and_then(|file| Some(lines_and_columns(text_of(file), locate.range(anchor)?))),
    };
    let mut expected: Vec<Placed> = merge(unplaced)
        .iter()
        .map(|diagnostic| Placed {
            place: place(&diagnostic.anchor),
            code: format!("{:?}", diagnostic.code()),
            more: diagnostic.more,
            chain: diagnostic
                .chain
                .iter()
                .filter_map(|link| {
                    let at = place(&link.at);
                    let start = at.range?;
                    Some((at.file?, start.line, start.column))
                })
                .collect(),
        })
        .collect();
    let mut got: Vec<Placed> = placed
        .iter()
        .map(|diagnostic| Placed {
            place: Place {
                file: diagnostic.file.clone(),
                range: diagnostic.range,
            },
            code: format!("{:?}", diagnostic.code),
            more: diagnostic.more,
            chain: diagnostic
                .chain
                .iter()
                .map(|link| (link.file.clone(), link.line, link.column))
                .collect(),
        })
        .collect();

    let start = |placed: &Placed| {
        let range = placed.place.range;
        let at = range.map(|range| (range.line, range.column));
        (placed.place.file.clone(), at)
    };
    if let Some(pair) = got
        .windows(2)
        .find(|pair| start(&pair[0]) > start(&pair[1]))
    {
        return Err(Failure::new(
            "diagnostics are printed in the order of their places",
            "a diagnostic stands before one whose place comes first",
            format!("{pair:#?}"),
        ));
    }
    expected.sort();
    got.sort();
    if expected == got {
        return Ok(());
    }
    let missing = expected.iter().find(|placed| !got.contains(placed));
    let extra = got.iter().find(|placed| !expected.contains(placed));
    let code = missing.or(extra).map_or("a copy", |placed| &placed.code);
    Err(Failure::new(
        "each diagnostic is placed where its anchor is",
        format!("{code} is placed somewhere else, or not at all"),
        format!("not placed: {missing:#?}\nplaced instead: {extra:#?}"),
    ))
}

/// The lines and columns of `range` in `text`, from 1: a line ends with its `\n`, and a column
/// is a character, a byte order mark at the start of the file aside (Compiler → 12. Diagnostics
/// → Two counts of a column).
fn lines_and_columns(text: &str, range: TextRange) -> JsonRange {
    let place = |offset: usize| {
        let before = &text[..offset];
        let line_start = before.rfind('\n').map_or(0, |at| at + 1);
        let on_line = &before[line_start..];
        let on_line = match on_line.strip_prefix('\u{feff}') {
            Some(after_mark) if line_start == 0 => after_mark,
            _ => on_line,
        };
        let line = before.matches('\n').count() + 1;
        let column = on_line.chars().count() + 1;
        let number = |n: usize| u32::try_from(n).expect("a short text");
        (number(line), number(column))
    };
    let (line, column) = place(range.start().into());
    let (end_line, end_column) = place(range.end().into());
    JsonRange {
        line,
        column,
        end_line,
        end_column,
    }
}
