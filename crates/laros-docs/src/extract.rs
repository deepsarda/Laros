//! Which fences are Laros examples, and what each one stands under.
//!
//! - A tagged fence (```rust, ```text, ```ts) is in the language it names, never Laros, so its
//!   tag must be one of [`FENCE_TAGS`]: under any other, a misspelled one or `lr`, an example
//!   would leave the check with nothing to say so.
//! - A fence whose first non-empty line is a compiler message (`error:`, `warning:`,
//!   `error at`, `error[CODE]:`, `warning[CODE]:`) is a fence of messages, untagged or tagged
//!   `text`. It belongs to the Laros example before it only when no prose, heading, or other
//!   code block stands between them.
//! - Empty untagged fences and the untagged fences of the non-Laros list are skipped. Nothing
//!   else is guessed: a fence in another language is tagged with it.
//! - Every remaining untagged fence is a Laros example, with the headings it stands under.
//!
//! An example's marks aren't read here. They're comments, and which text is a comment is for the
//! parser to say, so the test that parses the example takes its marks from the tree.

use crate::example::{DocExample, ExtractionResult};
use crate::markdown::{BlockEvent, scan_blocks};
use crate::non_laros::NonLarosEntry;
use crate::place::DocLine;

/// The tags the document's fences carry, each a language that isn't Laros. A tag that no fence
/// carries any more fails this crate's tests, so the list holds only the ones in use.
pub const FENCE_TAGS: &[&str] = &[
    "css", "ebnf", "html", "http", "js", "json", "markdown", "rust", "sh", "sql", "text", "ts",
];

/// Every Laros example of `markdown`, with its headings and the messages that follow it, and the
/// count of the fences that aren't one. `non_laros` lists the untagged fences that aren't Laros.
///
/// # Errors
///
/// Each fence [`scan_blocks`] can't read, or else each fence whose tag isn't one of
/// [`FENCE_TAGS`], by its line, one per line.
pub fn extract_from_markdown(
    markdown: &str,
    non_laros: &[NonLarosEntry],
) -> Result<ExtractionResult, String> {
    let events = scan_blocks(markdown)?;

    let mut unknown_tags: Vec<String> = Vec::new();
    let mut examples: Vec<DocExample> = Vec::new();
    let mut tagged_fences = 0usize;
    let mut paired_message_fences = 0usize;
    let mut standalone_message_fences = 0usize;
    let mut skipped_non_laros = 0usize;
    let mut skipped_empty = 0usize;
    let mut non_laros_used = vec![false; non_laros.len()];

    let mut headings = OpenHeadings::default();
    // True ONLY when the immediately preceding block was a Laros example with no
    // intervening heading (any level), prose line, or other code block.
    let mut can_attach_message = false;

    for event in events {
        match event {
            BlockEvent::Heading { level, title, .. } => {
                headings.enter(level, title);
                can_attach_message = false;
            }
            BlockEvent::ProseLine { .. } => {
                can_attach_message = false;
            }
            BlockEvent::CodeFence {
                start_line,
                end_line,
                info,
                content,
            } => {
                if (info.is_empty() || info == "text") && is_message_fence(&content) {
                    if can_attach_message
                        && let Some(prev) = examples.last_mut()
                        && prev.expected_messages.is_none()
                    {
                        prev.expected_messages = Some(content);
                        paired_message_fences += 1;
                    } else {
                        standalone_message_fences += 1;
                    }
                    can_attach_message = false;
                } else if !info.is_empty() {
                    if !FENCE_TAGS.contains(&info.as_str()) {
                        unknown_tags.push(unknown_tag(start_line, &info));
                    }
                    tagged_fences += 1;
                    can_attach_message = false;
                } else if content.trim().is_empty() {
                    skipped_empty += 1;
                    can_attach_message = false;
                } else if let Some(index) = listed_non_laros(&content, non_laros) {
                    non_laros_used[index] = true;
                    skipped_non_laros += 1;
                    can_attach_message = false;
                } else {
                    examples.push(build_example(
                        DocLine(start_line),
                        DocLine(end_line),
                        headings.titles(),
                        content,
                    ));
                    can_attach_message = true;
                }
            }
        }
    }

    if !unknown_tags.is_empty() {
        return Err(unknown_tags.join("\n"));
    }
    Ok(ExtractionResult {
        examples,
        tagged_fences,
        paired_message_fences,
        standalone_message_fences,
        skipped_non_laros,
        skipped_empty,
        unused_non_laros: non_laros
            .iter()
            .zip(non_laros_used)
            .filter(|&(_, used)| !used)
            .map(|(entry, _)| entry.first_line)
            .collect(),
    })
}

/// What's wrong with the fence that opens at `line` under a tag that isn't one of
/// [`FENCE_TAGS`].
fn unknown_tag(line: usize, tag: &str) -> String {
    format!(
        "line {line} opens a fence tagged `{tag}`, which isn't a tag the document uses ({}): \
         leave a Laros example untagged, or add a new language to `FENCE_TAGS`",
        FENCE_TAGS.join(", ")
    )
}

/// The headings a point of the document stands under, outermost first, each at a deeper level
/// than the one before it.
#[derive(Debug, Default)]
struct OpenHeadings(Vec<(u8, String)>);

impl OpenHeadings {
    /// Reads a heading: it ends every open section of its own level or a deeper one.
    fn enter(&mut self, level: u8, title: String) {
        self.0.retain(|&(open, _)| open < level);
        self.0.push((level, title));
    }

    fn titles(&self) -> Vec<String> {
        self.0.iter().map(|(_, title)| title.clone()).collect()
    }
}

pub(crate) fn first_non_empty_line(content: &str) -> Option<&str> {
    content
        .lines()
        .map(str::trim_start)
        .find(|line| !line.is_empty())
}

pub(crate) fn is_message_fence(content: &str) -> bool {
    let Some(line) = first_non_empty_line(content) else {
        return false;
    };
    if line.starts_with("error:") || line.starts_with("warning:") {
        return true;
    }
    if let Some(rest) = line.strip_prefix("error at")
        && rest
            .as_bytes()
            .first()
            .is_some_and(|&b| b == b' ' || b == b'\t' || b == b':')
    {
        return true;
    }
    // Coded diagnostics such as `error[H002]: ...` or `warning[V003]: ...`.
    for prefix in ["error[", "warning["] {
        if let Some(rest) = line.strip_prefix(prefix)
            && let Some((code, after)) = rest.split_once("]:")
            && !code.is_empty()
            && code.bytes().all(|b| b.is_ascii_alphanumeric())
            && (after.is_empty() || after.starts_with(' '))
        {
            return true;
        }
    }
    false
}

/// The index of the listed untagged fence that isn't Laros which `content` is, if it is one: the
/// entry that is its whole first line.
/// Nothing else is guessed: a fence in another language carries its language's tag (Compiler
/// → 19. The tools built on the compiler → The compiler's own tests → The document, as tests).
fn listed_non_laros(content: &str, non_laros: &[NonLarosEntry]) -> Option<usize> {
    let first = first_non_empty_line(content)?.trim_end();
    non_laros.iter().position(|entry| entry.first_line == first)
}

fn build_example(
    start_line: DocLine,
    end_line: DocLine,
    headings: Vec<String>,
    code: String,
) -> DocExample {
    let is_excerpt = first_non_empty_line(&code)
        .is_some_and(|first| first.contains("<!--") && first.contains("an excerpt"));

    DocExample {
        start_line,
        end_line,
        headings,
        code,
        expected_messages: None,
        is_excerpt,
    }
}
