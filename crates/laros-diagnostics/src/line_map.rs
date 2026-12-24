//! BOM-aware byte-offset to line/column conversion built on `line-index` 0.1.2.
//!
//! Per `docs/design.md` (Compiler -> 12. Diagnostics -> Two counts of a column):
//! - `--json` & terminal count lines and columns from 1, with columns in Unicode code points (`Utf32`).
//! - LSP counts lines and columns from 0, with columns in UTF-16 code units (`Utf16`).
//! - A leading UTF-8 BOM (`\u{FEFF}`) on line 1 is NOT counted in columns on line 1.

use std::sync::Arc;

use laros_base::{TextRange, TextSize};
use line_index::LineIndex;

use crate::SourceLine;

/// 1-based line/column range in Unicode code points (`--json` and terminal).
///
/// `end_column` is the 1-based column immediately *after* the range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JsonRange {
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
}

/// 0-based line and UTF-16 character offset for LSP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LspPosition {
    pub line: u32,
    pub character: u32,
}

/// 0-based UTF-16 range for LSP (`textDocument/publishDiagnostics`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}

/// Single-crate wrapper over `line_index::LineIndex` that enforces Laros's BOM
/// rule on line 1, with the text itself, for the line an error is on. Cloning it is cheap: a file's
/// text is read once, for one map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMap(Arc<Lines>);

/// What a column counts.
#[derive(Debug, Clone, Copy)]
enum Unit {
    Utf16,
    CodePoint,
}

/// What a [`LineMap`] keeps of the text.
///
/// The index alone would do, but its `try_line_col` and `to_wide` read the wide characters of a
/// whole line for each offset, so placing every error of a line of `é`s would take time
/// quadratic in its length. The line starts are its own, and the wide characters are kept here
/// in one list, searched by offset.
#[derive(Debug, PartialEq, Eq)]
struct Lines {
    text: Arc<str>,
    index: LineIndex,
    /// How many lines the text has: one more than its line breaks.
    count: u32,
    /// Every character of more than one byte, in written order.
    wide: Box<[WideChar]>,
    has_bom: bool,
    len: TextSize,
}

/// A character of more than one byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WideChar {
    start: TextSize,
    end: TextSize,
    /// How many more bytes than UTF-16 units the text holds up to its end.
    past_utf16: u32,
    /// How many more bytes than code points the text holds up to its end.
    past_code_points: u32,
}

impl WideChar {
    /// Every one of `text`.
    fn all(text: &str) -> Box<[Self]> {
        let size = |at: usize| TextSize::try_from(at).expect("source file exceeds 4 GiB");
        let (mut past_utf16, mut past_code_points) = (0, 0);
        text.char_indices()
            .filter(|(_, ch)| !ch.is_ascii())
            .map(|(start, ch)| {
                let bytes = TextSize::of(ch);
                let utf16 = if bytes == TextSize::from(4) { 2 } else { 1 };
                past_utf16 += u32::from(bytes) - utf16;
                past_code_points += u32::from(bytes) - 1;
                Self {
                    start: size(start),
                    end: size(start) + bytes,
                    past_utf16,
                    past_code_points,
                }
            })
            .collect()
    }

    const fn past(&self, unit: Unit) -> u32 {
        match unit {
            Unit::Utf16 => self.past_utf16,
            Unit::CodePoint => self.past_code_points,
        }
    }
}

impl Lines {
    /// The line `at` is on, from 0, and where that line starts.
    fn line_at(&self, at: TextSize) -> (u32, TextSize) {
        let start_of = |line| self.index.line(line).map_or(self.len, |it| it.start());
        let (mut line, mut past) = (0, self.count);
        while line + 1 < past {
            let middle = line.midpoint(past);
            if start_of(middle) <= at {
                line = middle;
            } else {
                past = middle;
            }
        }
        (line, start_of(line))
    }

    /// How many more bytes than `unit`s the text holds before `at`.
    fn past_before(&self, at: TextSize, unit: Unit) -> u32 {
        let before = self.wide.partition_point(|ch| ch.end <= at);
        before
            .checked_sub(1)
            .map_or(0, |last| self.wide[last].past(unit))
    }
}

impl LineMap {
    /// Builds a [`LineMap`] for a source file's text.
    #[must_use]
    pub fn new(text: impl Into<Arc<str>>) -> Self {
        let text = text.into();
        let has_bom = text.starts_with('\u{feff}');
        let len = TextSize::try_from(text.len()).expect("source file exceeds 4 GiB");
        let breaks = text.bytes().filter(|&byte| byte == b'\n').count();
        Self(Arc::new(Lines {
            index: LineIndex::new(&text),
            count: u32::try_from(breaks + 1).expect("source file exceeds 4 GiB"),
            wide: WideChar::all(&text),
            has_bom,
            len,
            text,
        }))
    }

    /// Returns whether the source file started with a UTF-8 BOM.
    #[must_use]
    pub fn has_bom(&self) -> bool {
        self.0.has_bom
    }

    /// Converts a byte offset into a 1-based `(line, column)` pair in Unicode code points.
    #[must_use]
    pub fn to_code_point_1based(&self, offset: TextSize) -> (u32, u32) {
        let (line, column) = self.line_and_column(offset, Unit::CodePoint);
        (line + 1, column + 1)
    }

    /// Converts a byte range into a 1-based Unicode code-point [`JsonRange`].
    #[must_use]
    pub fn to_json_range(&self, range: TextRange) -> JsonRange {
        let (line, column) = self.to_code_point_1based(range.start());
        let (end_line, end_column) = self.to_code_point_1based(range.end());
        JsonRange {
            line,
            column,
            end_line,
            end_column,
        }
    }

    /// The line `range` starts on, as the terminal shows it.
    #[must_use]
    pub fn source_line(&self, range: TextRange) -> SourceLine {
        SourceLine::new(&self.0.text, range)
    }

    /// Converts a byte offset into a 0-based UTF-16 [`LspPosition`].
    #[must_use]
    pub fn to_lsp_position(&self, offset: TextSize) -> LspPosition {
        let (line, character) = self.line_and_column(offset, Unit::Utf16);
        LspPosition { line, character }
    }

    /// Converts a byte range into a 0-based UTF-16 [`LspRange`].
    #[must_use]
    pub fn to_lsp_range(&self, range: TextRange) -> LspRange {
        LspRange {
            start: self.to_lsp_position(range.start()),
            end: self.to_lsp_position(range.end()),
        }
    }

    /// `offset`'s line and column, both from 0, the column counted in `unit`s, a leading BOM
    /// left out. Placing never fails, so one bad range can't stop the whole list from
    /// printing: an offset past the end counts as the end, and one inside a character (which
    /// no anchor should give, so a debug build stops on it) as that character's start.
    fn line_and_column(&self, offset: TextSize, unit: Unit) -> (u32, u32) {
        let lines = &*self.0;
        let clamped = offset.min(lines.len);
        // The first wide character that isn't over by `clamped`, when that's inside it.
        let next = lines.wide.partition_point(|ch| ch.end <= clamped);
        let around = lines.wide.get(next).filter(|ch| ch.start < clamped);
        let at = around.map_or(clamped, |ch| ch.start);
        debug_assert!(at == clamped, "offset {offset:?} is inside a character");
        let (line, start) = lines.line_at(at);
        let past = lines.past_before(at, unit) - lines.past_before(start, unit);
        let column = u32::from(at - start) - past;
        // U+FEFF is one unit of either kind and three bytes, so what stands after it on its
        // line is one column nearer the start.
        let after_bom = lines.has_bom && line == 0 && at >= TextSize::from(3);
        (line, column - u32::from(after_bom))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_design_doc_worked_example_for_utf16_and_code_point_columns() {
        // Worked example from docs/design.md (Compiler -> 12. Diagnostics -> Two counts of a column):
        // `string s = "₹😀" + x`
        // `x` starts at byte offset 23: UTF-16 column 19 (0-based), code-point column 19 (1-based).
        let src = "string s = \"₹😀\" + x";
        let x_offset = src.find('x').unwrap();
        assert_eq!(x_offset, 23);

        let map = LineMap::new(src);
        assert!(!map.has_bom());

        let range = TextRange::new(
            TextSize::try_from(x_offset).unwrap(),
            TextSize::try_from(x_offset + 1).unwrap(),
        );
        assert_eq!(
            map.to_json_range(range),
            JsonRange {
                line: 1,
                column: 19,
                end_line: 1,
                end_column: 20,
            }
        );
        assert_eq!(
            map.to_lsp_range(range),
            LspRange {
                start: LspPosition {
                    line: 0,
                    character: 19,
                },
                end: LspPosition {
                    line: 0,
                    character: 20,
                },
            }
        );
    }

    #[test]
    fn bom_is_not_counted_in_line_1_columns_and_does_not_affect_line_2() {
        let src = "\u{feff}let x = \"😀\"\ny";
        let map = LineMap::new(src);
        assert!(map.has_bom());

        // `l` is at byte 3 (right after 3-byte BOM) -> must be column 1 (JSON) / character 0 (LSP).
        assert_eq!(map.to_code_point_1based(TextSize::from(3)), (1, 1));
        assert_eq!(
            map.to_lsp_position(TextSize::from(3)),
            LspPosition {
                line: 0,
                character: 0,
            }
        );

        // Byte 0 (start of BOM itself) also clamps cleanly to column 1 / character 0.
        assert_eq!(map.to_code_point_1based(TextSize::from(0)), (1, 1));
        assert_eq!(
            map.to_lsp_position(TextSize::from(0)),
            LspPosition {
                line: 0,
                character: 0,
            }
        );

        // `y` on line 2 is unaffected by line 1's BOM.
        let y_off = TextSize::try_from(src.find('y').unwrap()).unwrap();
        assert_eq!(map.to_code_point_1based(y_off), (2, 1));
        assert_eq!(
            map.to_lsp_position(y_off),
            LspPosition {
                line: 1,
                character: 0,
            }
        );
    }

    #[test]
    fn handles_crlf_and_clamps_out_of_bounds_offsets() {
        let src = "abc\r\ndef";
        let map = LineMap::new(src);
        let d_off = TextSize::try_from(src.find('d').unwrap()).unwrap();
        assert_eq!(map.to_code_point_1based(d_off), (2, 1));
        assert_eq!(map.to_code_point_1based(TextSize::from(999)), (2, 4));
        assert_eq!(
            map.to_lsp_range(TextRange::new(d_off, TextSize::from(999))),
            LspRange {
                start: LspPosition {
                    line: 1,
                    character: 0
                },
                end: LspPosition {
                    line: 1,
                    character: 3
                },
            }
        );

        // BOM + surrogate-pair emoji on line 1 (`\u{feff}😀x`), BOM-only, and empty input.
        let bom_emoji = "\u{feff}😀x";
        let be_map = LineMap::new(bom_emoji);
        let x_off = TextSize::try_from(bom_emoji.find('x').unwrap()).unwrap();
        assert_eq!(be_map.to_code_point_1based(x_off), (1, 2));
        assert_eq!(
            be_map.to_lsp_position(x_off),
            LspPosition {
                line: 0,
                character: 2
            }
        );

        let bom_only = LineMap::new("\u{feff}");
        assert_eq!(bom_only.to_code_point_1based(TextSize::from(0)), (1, 1));
        assert_eq!(bom_only.to_code_point_1based(TextSize::from(3)), (1, 1));

        let empty = LineMap::new("");
        assert_eq!(empty.to_code_point_1based(TextSize::from(0)), (1, 1));
        assert_eq!(
            empty.to_lsp_position(TextSize::from(0)),
            LspPosition {
                line: 0,
                character: 0
            }
        );
    }
}
