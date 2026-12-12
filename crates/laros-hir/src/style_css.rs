//! `style_css`: extracts a `style { ... }` block's CSS with `<!-- -->` comments stripped
//! and maintains a byte-exact offset map back to the original `.lr` file
//! (`docs/design.md:28973, 33319, 33325-33328`).

use laros_base::{TextRange, TextSize};
use laros_syntax::{SyntaxKind, SyntaxNode};

/// One contiguous slice of extracted CSS that maps 1:1 to a slice in the source `.lr` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OffsetSegment {
    /// Start byte offset inside [`StyleCss::css`].
    pub css_offset: u32,
    /// Start byte offset inside the original `.lr` source file.
    pub file_offset: u32,
    /// Byte length of this contiguous slice.
    pub len: u32,
}

/// Extracted CSS from a single `style { ... }` block, ready for formatting or Lightning CSS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StyleCss {
    /// CSS text with all `<!-- -->` comments removed (left as written otherwise, for formatting).
    pub css: String,
    /// Contiguous offset segments mapping byte ranges in [`Self::css`] back to original `.lr` file ranges.
    pub segments: Vec<OffsetSegment>,
    /// Ranges in [`Self::css`] where the lexer already reported a CSS error (e.g., unclosed `url(`).
    pub lexer_error_ranges: Vec<TextRange>,
    /// Byte offsets inside [`Self::css`] where an unclosed `url(` ended at line end.
    pub unclosed_url_ends: Vec<u32>,
}

impl StyleCss {
    /// Extracts a [`StyleCss`] from a `STYLE_BLOCK` CST node.
    #[must_use]
    pub fn from_style_block(style_block: &SyntaxNode) -> Self {
        let mut css = String::new();
        let mut segments: Vec<OffsetSegment> = Vec::new();
        let mut lexer_error_ranges: Vec<TextRange> = Vec::new();
        let mut unclosed_url_ends: Vec<u32> = Vec::new();

        let tokens: Vec<_> = style_block
            .descendants_with_tokens()
            .filter_map(|el| el.into_token())
            .collect();

        // Locate the outermost opening `{` and closing `}` of the `STYLE_BLOCK`.
        let open_idx = tokens.iter().position(|t| t.kind() == SyntaxKind::L_BRACE);
        let close_idx = tokens.iter().rposition(|t| t.kind() == SyntaxKind::R_BRACE);

        let slice = match (open_idx, close_idx) {
            (Some(o), Some(c)) if c > o => &tokens[o + 1..c],
            (Some(o), _) => &tokens[o + 1..],
            _ => &[],
        };

        for tok in slice {
            // Comments are stripped before any CSS tool reads the block.
            if tok.kind() == SyntaxKind::COMMENT {
                continue;
            }

            let text = tok.text();
            let len = u32::try_from(text.len()).expect("CSS token fits in u32");
            let css_start = u32::try_from(css.len()).expect("CSS buffer fits in u32");
            let file_start = u32::from(tok.text_range().start());

            css.push_str(text);

            // Coalesce adjacent contiguous segments for compact maps.
            if let Some(last) = segments.last_mut()
                && last.css_offset + last.len == css_start
                && last.file_offset + last.len == file_start
            {
                last.len += len;
            } else if len > 0 {
                segments.push(OffsetSegment {
                    css_offset: css_start,
                    file_offset: file_start,
                    len,
                });
            }

            if tok.kind() == SyntaxKind::CSS_URL {
                let range =
                    TextRange::new(TextSize::from(css_start), TextSize::from(css_start + len));
                if !text.ends_with(')') {
                    // Unclosed `url(` ended at line end (`S016`).
                    lexer_error_ranges.push(range);
                    unclosed_url_ends.push(css_start + len);
                } else if has_invalid_unquoted_url_chars(text) {
                    // Closed unquoted `url(...)` with spaces/quotes/parens (`S016`).
                    lexer_error_ranges.push(range);
                }
            }
        }

        Self {
            css,
            segments,
            lexer_error_ranges,
            unclosed_url_ends,
        }
    }

    /// Maps a byte offset in [`Self::css`] back to the byte offset in the original `.lr` file.
    ///
    /// At a boundary where a `<!-- -->` comment was stripped (so `seg0.end == seg1.start`),
    /// prefers the **start** of the following segment (`[start, end)`), matching range start semantics.
    #[must_use]
    pub fn map_to_file_offset(&self, css_offset: u32) -> Option<TextSize> {
        self.map_start_offset(css_offset)
    }

    /// Maps the start of a range (half-open `[seg.start, seg.end)`, with exact EOF fallback).
    #[must_use]
    pub fn map_start_offset(&self, css_offset: u32) -> Option<TextSize> {
        let idx = self
            .segments
            .partition_point(|seg| seg.css_offset + seg.len <= css_offset);
        if let Some(seg) = self.segments.get(idx)
            && css_offset >= seg.css_offset
            && css_offset < seg.css_offset + seg.len
        {
            return Some(TextSize::from(
                seg.file_offset + (css_offset - seg.css_offset),
            ));
        }
        // End-of-stream offset (`css_offset == css.len()`): map to the end of the last segment.
        if let Some(last) = self.segments.last()
            && css_offset == last.css_offset + last.len
        {
            return Some(TextSize::from(last.file_offset + last.len));
        }
        None
    }

    /// Maps the exclusive end of a non-empty range (`(seg.start, seg.end]`), preferring the
    /// preceding segment at a comment-strip boundary so the mapped span never includes the comment.
    #[must_use]
    pub fn map_end_offset(&self, css_offset: u32) -> Option<TextSize> {
        let idx = self
            .segments
            .partition_point(|seg| seg.css_offset + seg.len < css_offset);
        if let Some(seg) = self.segments.get(idx)
            && css_offset >= seg.css_offset
            && css_offset <= seg.css_offset + seg.len
        {
            return Some(TextSize::from(
                seg.file_offset + (css_offset - seg.css_offset),
            ));
        }
        None
    }

    /// Maps a byte range in [`Self::css`] back to the exact covering range in the original `.lr` file.
    #[must_use]
    pub fn map_range_to_file(&self, css_range: TextRange) -> Option<TextRange> {
        let start_u32 = u32::from(css_range.start());
        let end_u32 = u32::from(css_range.end());
        if start_u32 == end_u32 {
            let pos = self.map_start_offset(start_u32)?;
            return Some(TextRange::new(pos, pos));
        }
        let start = self.map_start_offset(start_u32)?;
        let end = self.map_end_offset(end_u32)?;
        Some(if end >= start {
            TextRange::new(start, end)
        } else {
            TextRange::new(start, start)
        })
    }

    /// Produces the patched CSS string for Lightning CSS, closing any unclosed `url(`
    /// at its line end with a synthetic `)` mapped to that line's end
    /// (`docs/design.md:33327`), leaving [`Self::css`] untouched for formatting.
    #[must_use]
    pub fn for_lightning_css(&self) -> (String, Vec<OffsetSegment>) {
        if self.unclosed_url_ends.is_empty() {
            return (self.css.clone(), self.segments.clone());
        }

        let mut patched = String::with_capacity(self.css.len() + self.unclosed_url_ends.len());
        let mut patched_segments: Vec<OffsetSegment> = Vec::new();
        let mut prev = 0u32;

        for &cut in &self.unclosed_url_ends {
            let cut_usize = cut as usize;
            let prev_usize = prev as usize;
            if cut_usize > prev_usize {
                append_mapped_slice(
                    &self.css,
                    &self.segments,
                    prev,
                    cut,
                    &mut patched,
                    &mut patched_segments,
                );
            }
            // Insert synthetic `)` mapped to the file offset of the preceding token end.
            let synthetic_css_off = u32::try_from(patched.len()).expect("patched CSS fits in u32");
            patched.push(')');
            if let Some(file_off) = self.map_end_offset(cut) {
                patched_segments.push(OffsetSegment {
                    css_offset: synthetic_css_off,
                    file_offset: u32::from(file_off),
                    len: 0,
                });
            }
            prev = cut;
        }

        let total = u32::try_from(self.css.len()).expect("CSS fits in u32");
        if prev < total {
            append_mapped_slice(
                &self.css,
                &self.segments,
                prev,
                total,
                &mut patched,
                &mut patched_segments,
            );
        }

        (patched, patched_segments)
    }
}

fn has_invalid_unquoted_url_chars(raw: &str) -> bool {
    let Some(inner) = raw.get(4..raw.len().saturating_sub(1)).map(str::trim) else {
        return false;
    };
    if inner.starts_with('"') || inner.starts_with('\'') {
        return false;
    }
    inner
        .bytes()
        .any(|b| matches!(b, b' ' | b'\t' | b'"' | b'\'' | b'('))
}

fn append_mapped_slice(
    css: &str,
    segments: &[OffsetSegment],
    start: u32,
    end: u32,
    out: &mut String,
    out_segs: &mut Vec<OffsetSegment>,
) {
    for seg in segments {
        let seg_start = seg.css_offset;
        let seg_end = seg.css_offset + seg.len;
        let overlap_start = seg_start.max(start);
        let overlap_end = seg_end.min(end);
        if overlap_end > overlap_start {
            let delta = overlap_start - seg_start;
            let len = overlap_end - overlap_start;
            let new_css_offset = u32::try_from(out.len()).expect("patched CSS fits in u32");
            out.push_str(&css[overlap_start as usize..overlap_end as usize]);
            out_segs.push(OffsetSegment {
                css_offset: new_css_offset,
                file_offset: seg.file_offset + delta,
                len,
            });
        }
    }
}
