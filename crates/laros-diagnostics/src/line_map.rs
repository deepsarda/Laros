//! BOM-aware byte-offset to line/column conversion built on `line-index` 0.1.2.
//!
//! Per `docs/design.md` (Compiler -> 12. Diagnostics -> Two counts of a column):
//! - `--json` & terminal count lines and columns from 1, with columns in Unicode code points (`Utf32`).
//! - LSP counts lines and columns from 0, with columns in UTF-16 code units (`Utf16`).
//! - A leading UTF-8 BOM (`\u{FEFF}`) on line 1 is NOT counted in columns on line 1.

use laros_base::{TextRange, TextSize};
use line_index::{LineIndex, WideEncoding};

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
/// rule on line 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMap {
    index: LineIndex,
    has_bom: bool,
    len: TextSize,
}

impl LineMap {
    /// Builds a [`LineMap`] for a source file's text.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let has_bom = text.starts_with('\u{feff}');
        let len = TextSize::try_from(text.len()).expect("source file exceeds 4 GiB");
        Self {
            index: LineIndex::new(text),
            has_bom,
            len,
        }
    }

    /// Returns whether the source file started with a UTF-8 BOM.
    #[must_use]
    pub const fn has_bom(&self) -> bool {
        self.has_bom
    }

    /// Converts a byte offset into a 1-based `(line, column)` pair in Unicode code points.
    #[must_use]
    pub fn to_code_point_1based(&self, offset: TextSize) -> (u32, u32) {
        let clamped = offset.min(self.len);
        let lc = self.index.line_col(clamped);
        let wide = self
            .index
            .to_wide(WideEncoding::Utf32, lc)
            .expect("clamped line_col is always in bounds");
        let col_0 = self.adjust_for_bom(wide.line, wide.col, clamped);
        (wide.line + 1, col_0 + 1)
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

    /// Converts a byte offset into a 0-based UTF-16 [`LspPosition`].
    #[must_use]
    pub fn to_lsp_position(&self, offset: TextSize) -> LspPosition {
        let clamped = offset.min(self.len);
        let lc = self.index.line_col(clamped);
        let wide = self
            .index
            .to_wide(WideEncoding::Utf16, lc)
            .expect("clamped line_col is always in bounds");
        let character = self.adjust_for_bom(wide.line, wide.col, clamped);
        LspPosition {
            line: wide.line,
            character,
        }
    }

    /// Converts a byte range into a 0-based UTF-16 [`LspRange`].
    #[must_use]
    pub fn to_lsp_range(&self, range: TextRange) -> LspRange {
        LspRange {
            start: self.to_lsp_position(range.start()),
            end: self.to_lsp_position(range.end()),
        }
    }

    fn adjust_for_bom(&self, line_0: u32, col_0: u32, offset: TextSize) -> u32 {
        // U+FEFF is 1 UTF-16 unit and 1 UTF-32 code point (3 UTF-8 bytes).
        // Any position at or after byte 3 on line 0 subtracts 1 column.
        if self.has_bom && line_0 == 0 && u32::from(offset) >= 3 {
            col_0.saturating_sub(1)
        } else {
            col_0
        }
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
