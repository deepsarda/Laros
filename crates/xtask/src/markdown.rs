//! Shared CommonMark-aware Markdown block scanner for `xtask` (`toc` and `doc_examples`).
//!
//! Handles:
//! - Leading UTF-8 BOM (`\u{FEFF}`) stripping
//! - Backtick (`` ` ``) and tilde (`~`) fenced code blocks (3+ markers, up to 3 spaces indent)
//! - Opening-fence indentation stripping from content lines (CommonMark §4.5)
//! - Closing fences matching char, `>= opening_len`, up to 3 spaces indent, trailing `[ \t]*` only
//! - Backtick info-string restriction (no backticks in backtick info string)
//! - ATX headings (`#`..`######`) strictly outside fenced code blocks
//! - Non-blank prose notifications outside fences (for adjacency checks)

/// A parsed block event emitted in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BlockEvent {
    /// An ATX heading (`level` in 1..=6) at 1-based `line`.
    Heading {
        line: usize,
        level: u8,
        title: String,
    },
    /// A closed fenced code block from 1-based `start_line` to `end_line`.
    CodeFence {
        start_line: usize,
        end_line: usize,
        info: String,
        content: String,
    },
    /// A non-blank, non-heading line outside any fenced code block.
    ProseLine { line: usize },
}

#[derive(Debug, Clone, Copy)]
struct OpenFence {
    marker_byte: u8,
    marker_len: usize,
    indent: usize,
    start_line: usize,
}

/// Scans `markdown` into ordered [`BlockEvent`]s, returning an error if a code
/// fence is left unclosed at EOF.
pub(crate) fn scan_blocks(markdown: &str) -> Result<Vec<BlockEvent>, String> {
    let text = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let mut events = Vec::new();
    let mut open_fence: Option<(OpenFence, String, Vec<String>)> = None;

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        // `str::lines()` strips `\r\n` and `\n`, but not a lone `\r`.
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);

        if let Some((fence, info, mut lines)) = open_fence.take() {
            if is_closing_fence(line, fence.marker_byte, fence.marker_len) {
                events.push(BlockEvent::CodeFence {
                    start_line: fence.start_line,
                    end_line: line_no,
                    info,
                    content: lines.join("\n"),
                });
            } else {
                lines.push(strip_up_to_spaces(line, fence.indent).to_owned());
                open_fence = Some((fence, info, lines));
            }
            continue;
        }

        if let Some((indent, marker_byte, marker_len, info)) = parse_opening_fence(line) {
            open_fence = Some((
                OpenFence {
                    marker_byte,
                    marker_len,
                    indent,
                    start_line: line_no,
                },
                info.to_owned(),
                Vec::new(),
            ));
            continue;
        }

        if let Some((level, title)) = parse_atx_heading(line) {
            events.push(BlockEvent::Heading {
                line: line_no,
                level,
                title: title.to_owned(),
            });
            continue;
        }

        if !line.trim().is_empty() {
            events.push(BlockEvent::ProseLine { line: line_no });
        }
    }

    if let Some((unclosed, _, _)) = open_fence {
        return Err(format!(
            "unclosed code fence starting at line {}",
            unclosed.start_line
        ));
    }

    Ok(events)
}

fn count_leading_spaces(line: &str) -> usize {
    line.as_bytes().iter().take_while(|&&b| b == b' ').count()
}

fn strip_up_to_spaces(line: &str, max_spaces: usize) -> &str {
    let strip = count_leading_spaces(line).min(max_spaces);
    &line[strip..]
}

fn parse_opening_fence(line: &str) -> Option<(usize, u8, usize, &str)> {
    let indent = count_leading_spaces(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let first = *rest.as_bytes().first()?;
    if first != b'`' && first != b'~' {
        return None;
    }
    let marker_len = rest.as_bytes().iter().take_while(|&&b| b == first).count();
    if marker_len < 3 {
        return None;
    }
    let info = rest[marker_len..].trim();
    if first == b'`' && info.as_bytes().contains(&b'`') {
        return None;
    }
    Some((indent, first, marker_len, info))
}

fn is_closing_fence(line: &str, marker_byte: u8, min_len: usize) -> bool {
    let indent = count_leading_spaces(line);
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let count = rest
        .as_bytes()
        .iter()
        .take_while(|&&b| b == marker_byte)
        .count();
    count >= min_len
        && rest.as_bytes()[count..]
            .iter()
            .all(|&b| b == b' ' || b == b'\t')
}

fn parse_atx_heading(line: &str) -> Option<(u8, &str)> {
    let indent = count_leading_spaces(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let hashes = rest.as_bytes().iter().take_while(|&&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let after = &rest[hashes..];
    // CommonMark §4.2: ATX heading requires space/tab or end of line after `#`s.
    if !after.is_empty() && !after.starts_with(' ') && !after.starts_with('\t') {
        return None;
    }
    let title = after.trim().trim_end_matches('#').trim();
    #[allow(clippy::cast_possible_truncation)]
    Some((hashes as u8, title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_bom_crlf_headings_and_prose() {
        let md = "\u{feff}# Top\r\n  ## Sub  \r\n### Deep\r\n#NotHeading\r\n    # Indented4\r\n";
        let events = scan_blocks(md).expect("valid markdown");
        assert_eq!(
            events,
            vec![
                BlockEvent::Heading {
                    line: 1,
                    level: 1,
                    title: String::from("Top"),
                },
                BlockEvent::Heading {
                    line: 2,
                    level: 2,
                    title: String::from("Sub"),
                },
                BlockEvent::Heading {
                    line: 3,
                    level: 3,
                    title: String::from("Deep"),
                },
                BlockEvent::ProseLine { line: 4 },
                BlockEvent::ProseLine { line: 5 },
            ]
        );
    }

    #[test]
    fn enforces_commonmark_fence_rules_and_skips_headings_inside_fences() {
        let md = concat!(
            "```rust `not-a-fence`\n",
            "   ````\n",
            "   # Heading inside fence must be ignored\n",
            "   ```\n",
            "   ~~~\n",
            "   ````   \t\n",
            "~~~\n",
            "tilde body\n",
            "~~~ not closing\n",
            "~~~~\n",
            "    ```\n",
            "    indented 4 spaces is prose\n",
        );

        let events = scan_blocks(md).expect("valid markdown");
        assert_eq!(
            events,
            vec![
                BlockEvent::ProseLine { line: 1 },
                BlockEvent::CodeFence {
                    start_line: 2,
                    end_line: 6,
                    info: String::new(),
                    content: String::from("# Heading inside fence must be ignored\n```\n~~~"),
                },
                BlockEvent::CodeFence {
                    start_line: 7,
                    end_line: 10,
                    info: String::new(),
                    content: String::from("tilde body\n~~~ not closing"),
                },
                BlockEvent::ProseLine { line: 11 },
                BlockEvent::ProseLine { line: 12 },
            ]
        );
    }

    #[test]
    fn rejects_unclosed_fence_with_exact_start_line() {
        let err = scan_blocks("# A\n\n~~~\nbody\n").expect_err("unclosed tilde fence");
        assert_eq!(err, "unclosed code fence starting at line 3");
    }
}
