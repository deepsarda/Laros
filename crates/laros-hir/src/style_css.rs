//! `style_css`: a `style { ... }` block's CSS with its `<!-- -->` comments taken out, and
//! a byte-exact map from that CSS back to the `.lr` file
//! (Language specification → Styles → Syntax; Compiler → 10. The front end → Queries, and what an
//! edit rebuilds; Compiler → 16. Styles and content → What it takes, and what it gives; Compiler →
//! 16. Styles and content → Reading a style block).

use laros_base::{TextRange, TextSize};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

/// One run of extracted text: copied from the `.lr` file, byte for byte, or inserted
/// with no bytes there (an empty `file` range, at the place it stands for).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Segment {
    /// The run, in the extracted text.
    pub output: TextRange,
    /// Where it comes from in the `.lr` file: as long as `output` when copied, empty when
    /// inserted.
    pub file: TextRange,
}

impl Segment {
    /// Returns `true` if this run was inserted, with no bytes in the `.lr` file.
    #[must_use]
    pub fn is_inserted(&self) -> bool {
        self.file.is_empty()
    }

    fn file_offset(&self, output_offset: TextSize) -> TextSize {
        if self.is_inserted() {
            self.file.start()
        } else {
            self.file.start() + (output_offset - self.output.start())
        }
    }
}

/// The map from extracted text back to the `.lr` file: its runs, in order, end to end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SegmentMap {
    segments: Vec<Segment>,
}

impl SegmentMap {
    /// The runs, in output order.
    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Maps an offset in the extracted text to the `.lr` file. Where a comment was taken
    /// out between two runs, an offset at the seam maps to the start of the later run.
    #[must_use]
    pub fn map_offset(&self, offset: TextSize) -> Option<TextSize> {
        let idx = self
            .segments
            .partition_point(|seg| seg.output.end() <= offset);
        if let Some(seg) = self.segments.get(idx)
            && offset >= seg.output.start()
        {
            return Some(seg.file_offset(offset));
        }
        // The end of the text maps to the end of the last run.
        self.segments
            .last()
            .filter(|last| offset == last.output.end())
            .map(|last| last.file.end())
    }

    /// Maps a range in the extracted text to the `.lr` file. A range's end at a seam maps
    /// to the end of the earlier run, so it never takes in a comment that was taken out.
    #[must_use]
    pub fn map_range(&self, range: TextRange) -> Option<TextRange> {
        let start = self.map_offset(range.start())?;
        if range.is_empty() {
            return Some(TextRange::empty(start));
        }
        let end = self.map_end(range.end())?;
        Some(TextRange::new(start, end.max(start)))
    }

    fn map_end(&self, offset: TextSize) -> Option<TextSize> {
        let idx = self
            .segments
            .partition_point(|seg| seg.output.end() < offset);
        self.segments
            .get(idx)
            .filter(|seg| offset >= seg.output.start())
            .map(|seg| seg.file_offset(offset))
    }

    /// Adds a run copied from `file`, at `output_start`; joins the run before it when
    /// both continue each other in the output and in the file.
    fn push_copied(&mut self, output_start: TextSize, file: TextRange) {
        if file.is_empty() {
            return;
        }
        if let Some(last) = self.segments.last_mut()
            && !last.is_inserted()
            && last.output.end() == output_start
            && last.file.end() == file.start()
        {
            last.output = TextRange::new(last.output.start(), output_start + file.len());
            last.file = last.file.cover(file);
            return;
        }
        self.segments.push(Segment {
            output: TextRange::at(output_start, file.len()),
            file,
        });
    }

    fn push_inserted(&mut self, output: TextRange, file_at: TextSize) {
        self.segments.push(Segment {
            output,
            file: TextRange::empty(file_at),
        });
    }
}

/// The CSS of one `style { ... }` block, for formatting and for a CSS parser.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StyleCss {
    /// The CSS, with every `<!-- -->` comment taken out and nothing else changed.
    pub css: String,
    /// The map from [`Self::css`] back to the `.lr` file.
    pub map: SegmentMap,
    /// Ranges in [`Self::css`] the lexer already reported an error for (a broken `url(`).
    pub lexer_error_ranges: Vec<TextRange>,
    /// Offsets in [`Self::css`] where an unclosed `url(` ended, at its line's end.
    pub unclosed_url_ends: Vec<TextSize>,
}

impl StyleCss {
    /// Extracts the CSS if `node` is a `STYLE_BLOCK`.
    #[must_use]
    pub fn try_from_node(node: &SyntaxNode) -> Option<Self> {
        ast::StyleBlock::cast(node.clone()).map(|block| Self::from_style_block(&block))
    }

    /// Extracts the CSS between a `style` block's own braces.
    #[must_use]
    pub fn from_style_block(block: &ast::StyleBlock) -> Self {
        let mut out = Self {
            css: String::new(),
            map: SegmentMap::default(),
            lexer_error_ranges: Vec::new(),
            unclosed_url_ends: Vec::new(),
        };
        let tokens = block
            .syntax()
            .children_with_tokens()
            .filter_map(laros_syntax::SyntaxElement::into_token)
            .skip_while(|tok| tok.kind() != SyntaxKind::L_BRACE)
            .skip(1)
            .take_while(|tok| tok.kind() != SyntaxKind::R_BRACE);

        for tok in tokens {
            // Comments are taken out before any CSS tool reads the block.
            if tok.kind() == SyntaxKind::COMMENT {
                continue;
            }
            let output = TextRange::at(text_size(out.css.len()), tok.text_range().len());
            out.css.push_str(tok.text());
            out.map.push_copied(output.start(), tok.text_range());
            if matches!(
                tok.kind(),
                SyntaxKind::CSS_BAD_URL | SyntaxKind::CSS_UNCLOSED_URL
            ) {
                out.lexer_error_ranges.push(output);
            }
            if tok.kind() == SyntaxKind::CSS_UNCLOSED_URL {
                out.unclosed_url_ends.push(output.end());
            }
        }
        out
    }

    /// The CSS for a CSS parser: [`Self::css`] with a `)` inserted where each unclosed
    /// `url(` ended, mapped to that place (Compiler → 16. Styles and content → Reading a style
    /// block). [`Self::css`] itself stays as written, for formatting.
    #[must_use]
    pub fn for_css_parser(&self) -> PatchedStyleCss {
        let mut out = PatchedStyleCss {
            css: String::with_capacity(self.css.len() + self.unclosed_url_ends.len()),
            map: SegmentMap::default(),
        };
        let mut copied_to = TextSize::from(0);
        for &cut in &self.unclosed_url_ends {
            out.copy(self, TextRange::new(copied_to, cut));
            if let Some(file_at) = self.map.map_end(cut) {
                let at = text_size(out.css.len());
                out.css.push(')');
                out.map
                    .push_inserted(TextRange::at(at, TextSize::from(1)), file_at);
            }
            copied_to = cut;
        }
        out.copy(self, TextRange::new(copied_to, text_size(self.css.len())));
        out
    }
}

/// [`StyleCss::for_css_parser`]'s CSS, with its own map back to the `.lr` file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PatchedStyleCss {
    /// The CSS, every unclosed `url(` closed.
    pub css: String,
    /// The map from [`Self::css`] back to the `.lr` file.
    pub map: SegmentMap,
}

impl PatchedStyleCss {
    /// Copies `range` of `source`'s CSS to the end of this one, run by run.
    fn copy(&mut self, source: &StyleCss, range: TextRange) {
        for seg in source.map.segments() {
            let Some(part) = seg.output.intersect(range).filter(|r| !r.is_empty()) else {
                continue;
            };
            let at = text_size(self.css.len());
            self.css.push_str(&source.css[part]);
            let file_start = seg.file_offset(part.start());
            self.map
                .push_copied(at, TextRange::at(file_start, part.len()));
        }
    }
}

fn text_size(len: usize) -> TextSize {
    TextSize::try_from(len).expect("a style block is smaller than 4 GiB")
}
