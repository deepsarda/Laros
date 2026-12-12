//! Design-document example extractor implementing the rules in
//! `docs/design.md` (Compiler -> 19. The compiler's own tests -> The document, as tests).
//!
//! Rules:
//! - Tagged fences (e.g. ```rust, ```text, ```ts) are skipped.
//! - Untagged fences whose first non-empty line is a Laros diagnostic message
//!   (`error:`, `warning:`, `error at`, `error[CODE]:`, `warning[CODE]:`) are
//!   message fences; they attach to the immediately preceding Laros example only
//!   when no prose, heading, or other code block intervenes.
//! - Empty untagged fences and explicit non-Laros untagged fences (diagrams,
//!   shell sessions, EBNF grammars, TypeScript binding excerpts, wire/JSON frames,
//!   directory trees) are skipped.
//! - Every remaining untagged fence is a Laros example with line markers
//!   (`<!-- error`, `<!-- syntax error`, `<!-- warning`) scanned with string-literal
//!   and nested-comment awareness.

use std::fs;
use std::path::Path;

use crate::markdown::{BlockEvent, scan_blocks};

/// A diagnostic expectation comment attached to a specific line inside an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkerKind {
    Error,
    SyntaxError,
    Warning,
}

/// A 1-based line inside a Laros example carrying a diagnostic expectation comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineMarker {
    pub(crate) line: usize,
    pub(crate) kind: MarkerKind,
}

/// One extracted Laros code example from `docs/design.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DocExample {
    /// 1-based line number of the opening fence in the design document.
    pub(crate) doc_start_line: usize,
    /// 1-based line number of the closing fence in the design document.
    pub(crate) doc_end_line: usize,
    /// Nearest enclosing `#` or `##` heading.
    pub(crate) section: String,
    /// Raw normalized LF snippet text (without fences).
    pub(crate) code: String,
    /// Line-level diagnostic markers found in the snippet.
    pub(crate) line_markers: Vec<LineMarker>,
    /// Expected terminal message fence immediately following the example, if any.
    pub(crate) expected_messages: Option<String>,
    /// Whether the snippet contains `...` or `…` placeholders outside string literals.
    pub(crate) has_placeholders: bool,
    /// Whether the snippet header marks it as an excerpt of a larger file.
    pub(crate) is_excerpt: bool,
}

/// Extraction summary returned alongside the parsed examples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExtractionResult {
    pub(crate) examples: Vec<DocExample>,
    pub(crate) tagged_fences: usize,
    pub(crate) paired_message_fences: usize,
    pub(crate) standalone_message_fences: usize,
    pub(crate) skipped_non_laros: usize,
    pub(crate) skipped_empty: usize,
}

/// An untagged fence explicitly excluded because it is a diagram/session/non-Laros block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NonLarosEntry {
    pub(crate) first_line_prefix: &'static str,
}

/// Known untagged non-Laros fences in `docs/design.md` (diagrams, shell commands,
/// TypeScript binding excerpts, directory trees, HTTP/JSON wire frames, YAML frontmatter).
const NON_LAROS_FENCES: &[NonLarosEntry] = &[
    NonLarosEntry {
        first_line_prefix: "ANALYSIS: never fails",
    },
    NonLarosEntry {
        first_line_prefix: "npx ",
    },
    NonLarosEntry {
        first_line_prefix: "$ ",
    },
    NonLarosEntry {
        first_line_prefix: "// ",
    },
    NonLarosEntry {
        first_line_prefix: "todos/",
    },
    NonLarosEntry {
        first_line_prefix: "routes/",
    },
    NonLarosEntry {
        first_line_prefix: "POST /",
    },
    NonLarosEntry {
        first_line_prefix: "GET /",
    },
    NonLarosEntry {
        first_line_prefix: "HTTP/",
    },
    NonLarosEntry {
        first_line_prefix: "{ hole, patch, meta }",
    },
    NonLarosEntry {
        first_line_prefix: "{\"hole\":",
    },
    NonLarosEntry {
        first_line_prefix: "---",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Stats,
    Check,
    Help,
}

fn parse_args(args: &[String]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Stats),
        [flag] if flag == "--stats" => Ok(Mode::Stats),
        [flag] if flag == "--check" => Ok(Mode::Check),
        [flag] if flag == "--help" || flag == "-h" => Ok(Mode::Help),
        _ => Err(format!(
            "invalid arguments `{}` for `doc-examples` (expected `--stats` or `--check`)",
            args.join(" ")
        )),
    }
}

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    let mode = parse_args(args)?;
    if mode == Mode::Help {
        println!("USAGE: cargo xtask doc-examples [--stats | --check]");
        return Ok(());
    }

    let doc_path = workspace_root.join("docs/design.md");
    let text = fs::read_to_string(&doc_path)
        .map_err(|e| format!("failed to read `{}`: {e}", doc_path.display()))?;

    let result = extract_from_markdown(&text, NON_LAROS_FENCES)?;

    match mode {
        Mode::Stats => {
            let with_markers = result
                .examples
                .iter()
                .filter(|ex| !ex.line_markers.is_empty())
                .count();
            let with_messages = result
                .examples
                .iter()
                .filter(|ex| ex.expected_messages.is_some())
                .count();
            let excerpts = result.examples.iter().filter(|ex| ex.is_excerpt).count();
            let placeholders = result
                .examples
                .iter()
                .filter(|ex| ex.has_placeholders)
                .count();

            println!("Design document: {}", doc_path.display());
            println!("  Laros examples extracted:  {}", result.examples.len());
            println!("    with line markers:       {with_markers}");
            println!("    with message fences:     {with_messages}");
            println!("    excerpts:                {excerpts}");
            println!("    with placeholders:       {placeholders}");
            println!("  Tagged fences skipped:     {}", result.tagged_fences);
            println!(
                "  Message fences (paired):   {}",
                result.paired_message_fences
            );
            println!(
                "  Message fences (isolated): {}",
                result.standalone_message_fences
            );
            println!("  Non-Laros untagged skips:  {}", result.skipped_non_laros);
            println!("  Empty untagged skips:      {}", result.skipped_empty);
            Ok(())
        }
        Mode::Check => {
            if result.examples.is_empty() {
                return Err(String::from(
                    "expected Laros examples in docs/design.md, found 0",
                ));
            }
            for ex in &result.examples {
                if is_message_fence(&ex.code) {
                    return Err(format!(
                        "misclassified message fence as Laros example at docs/design.md:{}",
                        ex.doc_start_line
                    ));
                }
                if ex.code.trim().is_empty() {
                    return Err(format!(
                        "empty fence leaked as Laros example at docs/design.md:{}",
                        ex.doc_start_line
                    ));
                }
            }
            println!(
                "doc-examples check passed: {} Laros examples cleanly parsed from docs/design.md",
                result.examples.len()
            );
            Ok(())
        }
        Mode::Help => unreachable!(),
    }
}

/// Parses Markdown text and extracts all Laros examples according to `docs/design.md`.
pub(crate) fn extract_from_markdown(
    markdown: &str,
    non_laros: &[NonLarosEntry],
) -> Result<ExtractionResult, String> {
    let events = scan_blocks(markdown)?;

    let mut examples: Vec<DocExample> = Vec::new();
    let mut tagged_fences = 0usize;
    let mut paired_message_fences = 0usize;
    let mut standalone_message_fences = 0usize;
    let mut skipped_non_laros = 0usize;
    let mut skipped_empty = 0usize;

    let mut current_section = String::from("(root)");
    // True ONLY when the immediately preceding block was a Laros example with no
    // intervening heading (any level), prose line, or other code block.
    let mut can_attach_message = false;

    for event in events {
        match event {
            BlockEvent::Heading { level, title, .. } => {
                if level <= 2 {
                    current_section = title;
                }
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
                if !info.is_empty() {
                    tagged_fences += 1;
                    can_attach_message = false;
                } else if content.trim().is_empty() {
                    skipped_empty += 1;
                    can_attach_message = false;
                } else if is_message_fence(&content) {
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
                } else if is_excluded_non_laros(&content, non_laros) {
                    skipped_non_laros += 1;
                    can_attach_message = false;
                } else {
                    examples.push(build_example(
                        start_line,
                        end_line,
                        &current_section,
                        content,
                    ));
                    can_attach_message = true;
                }
            }
        }
    }

    Ok(ExtractionResult {
        examples,
        tagged_fences,
        paired_message_fences,
        standalone_message_fences,
        skipped_non_laros,
        skipped_empty,
    })
}

fn first_non_empty_line(content: &str) -> Option<&str> {
    content
        .lines()
        .map(str::trim_start)
        .find(|line| !line.is_empty())
}

fn is_message_fence(content: &str) -> bool {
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

fn is_excluded_non_laros(content: &str, non_laros: &[NonLarosEntry]) -> bool {
    let Some(first) = first_non_empty_line(content) else {
        return false;
    };
    if non_laros
        .iter()
        .any(|entry| first.starts_with(entry.first_line_prefix))
    {
        return true;
    }
    // EBNF grammar blocks in Language specification use `::=`, which is not Laros syntax.
    if first.contains("::=") {
        return true;
    }
    false
}

fn build_example(
    doc_start_line: usize,
    doc_end_line: usize,
    section: &str,
    code: String,
) -> DocExample {
    let (line_markers, has_placeholders) = scan_laros_snippet(&code);

    let is_excerpt = first_non_empty_line(&code)
        .is_some_and(|first| first.contains("<!--") && first.contains("an excerpt"));

    DocExample {
        doc_start_line,
        doc_end_line,
        section: section.to_owned(),
        code,
        line_markers,
        expected_messages: None,
        has_placeholders,
        is_excerpt,
    }
}

/// Scans a Laros snippet for diagnostic comment markers and placeholder tokens,
/// properly respecting string literals (`"..."`, `"""..."""`) and nested
/// multi-line `<!-- ... -->` comments.
fn scan_laros_snippet(code: &str) -> (Vec<LineMarker>, bool) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;

    let mut comment_depth = 0usize;
    let mut in_single_quote_str = false;
    let mut in_multiline_str = false;

    let mut markers: Vec<LineMarker> = Vec::new();
    let mut has_placeholders = false;

    while i < len {
        let b = bytes[i];

        if b == b'\n' {
            line += 1;
            in_single_quote_str = false;
            i += 1;
            continue;
        }

        if comment_depth > 0 {
            if bytes[i..].starts_with(b"<!--") {
                comment_depth += 1;
                i += 4;
            } else if bytes[i..].starts_with(b"-->") {
                comment_depth -= 1;
                i += 3;
            } else {
                i += 1;
            }
            continue;
        }

        if in_multiline_str {
            if b == b'\\' && i + 1 < len {
                if bytes[i + 1] == b'\n' {
                    line += 1;
                }
                i += 2;
            } else if bytes[i..].starts_with(b"\"\"\"") {
                in_multiline_str = false;
                i += 3;
            } else {
                i += 1;
            }
            continue;
        }

        if in_single_quote_str {
            if b == b'\\' && i + 1 < len && bytes[i + 1] != b'\n' {
                i += 2;
            } else if b == b'"' {
                in_single_quote_str = false;
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }

        // Outside strings and comments:
        if bytes[i..].starts_with(b"<!--") {
            let after_start = &code[i + 4..];
            if let Some(kind) = classify_comment_marker(after_start) {
                markers.push(LineMarker { line, kind });
            }
            comment_depth = 1;
            i += 4;
            continue;
        }

        if bytes[i..].starts_with(b"\"\"\"") {
            in_multiline_str = true;
            i += 3;
            continue;
        }

        if b == b'"' {
            in_single_quote_str = true;
            i += 1;
            continue;
        }

        if bytes[i..].starts_with(b"...") {
            has_placeholders = true;
            i += 3;
            continue;
        }

        // UTF-8 encoding of U+2026 HORIZONTAL ELLIPSIS (`…`) is `[0xE2, 0x80, 0xA6]`.
        if bytes[i..].starts_with("…".as_bytes()) {
            has_placeholders = true;
            i += 3;
            continue;
        }

        i += 1;
    }

    (markers, has_placeholders)
}

/// Checks whether the text immediately after `<!--` starts with a Laros doc
/// expectation keyword (`syntax error`, `error`, or `warning`) followed by a
/// word boundary (not an identifier character like `errors` or `warning_flag`).
fn classify_comment_marker(after_open: &str) -> Option<MarkerKind> {
    let trimmed = after_open.trim_start_matches([' ', '\t']);
    for (kw, kind) in [
        ("syntax error", MarkerKind::SyntaxError),
        ("error", MarkerKind::Error),
        ("warning", MarkerKind::Warning),
    ] {
        if let Some(rest) = trimmed.strip_prefix(kw)
            && !rest
                .as_bytes()
                .first()
                .is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Some(kind);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_complete_examples_markers_and_paired_messages() {
        let md = "\
# Overview

## Examples

```
<!-- routes/shop/page.lr, an excerpt -->
page Shop() {
  string bad = 'single' <!-- syntax error: single quotes -->
  number x = wrong      <!-- error: unknown name -->
  number unused = 1     <!-- warning: unused -->
}
```

```
error: strings use double quotes
```
";

        let extracted = extract_from_markdown(md, NON_LAROS_FENCES).expect("valid markdown");
        assert_eq!(
            extracted,
            ExtractionResult {
                examples: vec![DocExample {
                    doc_start_line: 5,
                    doc_end_line: 12,
                    section: String::from("Examples"),
                    code: String::from(concat!(
                        "<!-- routes/shop/page.lr, an excerpt -->\n",
                        "page Shop() {\n",
                        "  string bad = 'single' <!-- syntax error: single quotes -->\n",
                        "  number x = wrong      <!-- error: unknown name -->\n",
                        "  number unused = 1     <!-- warning: unused -->\n",
                        "}"
                    )),
                    line_markers: vec![
                        LineMarker {
                            line: 3,
                            kind: MarkerKind::SyntaxError,
                        },
                        LineMarker {
                            line: 4,
                            kind: MarkerKind::Error,
                        },
                        LineMarker {
                            line: 5,
                            kind: MarkerKind::Warning,
                        },
                    ],
                    expected_messages: Some(String::from("error: strings use double quotes")),
                    has_placeholders: false,
                    is_excerpt: true,
                }],
                tagged_fences: 0,
                paired_message_fences: 1,
                standalone_message_fences: 0,
                skipped_non_laros: 0,
                skipped_empty: 0,
            }
        );
    }

    #[test]
    fn barriers_prevent_false_message_attachment() {
        // Test every barrier independently:
        // 1. Start of document (no prior example)
        // 2. Intervening prose line
        // 3. Intervening ### subheading
        // 4. Intervening tagged fence
        // 5. Intervening non-Laros fence
        // 6. Second message fence after an already-paired message fence
        let md = "\
```
error: isolated at root
```

```
number a = 1
```

Prose between example and message must block attachment.

```
warning: blocked by prose
```

```
number b = 2
```

### Subheading blocks attachment

```
error[H002]: blocked by h3
```

```
number c = 3
```

```rust
fn barrier() {}
```

```
warning[V003]: blocked by tagged fence
```

```
number d = 4
```

```
ANALYSIS: never fails
```

```
error at test \"x\": blocked by non-laros fence
```

```
number e = 5
```

```
error: attached to e
```

```
warning: second message must stay standalone
```
";

        let extracted = extract_from_markdown(md, NON_LAROS_FENCES).expect("valid markdown");
        assert_eq!(extracted.tagged_fences, 1);
        assert_eq!(extracted.skipped_non_laros, 1);
        assert_eq!(extracted.paired_message_fences, 1);
        assert_eq!(extracted.standalone_message_fences, 6);
        assert_eq!(extracted.examples.len(), 5);
        assert_eq!(extracted.examples[0].section, "(root)");
        assert_eq!(extracted.examples[0].expected_messages, None);
        assert_eq!(extracted.examples[1].expected_messages, None);
        assert_eq!(extracted.examples[2].expected_messages, None);
        assert_eq!(extracted.examples[3].expected_messages, None);
        assert_eq!(
            extracted.examples[4].expected_messages.as_deref(),
            Some("error: attached to e")
        );
    }

    #[test]
    fn scans_multiple_comments_strings_word_boundaries_and_placeholders() {
        let md = concat!(
            "# Rules\n\n",
            "```\n",
            "string s = \"<!-- error: inside string -->\" <!-- errors are ignored -->\n",
            "string img = \"...\" <!-- warning_flag -->\n",
            "number x = <!-- note --> bad <!-- error: real error -->\n",
            "number y = 1 <!-- error 1: numbered -->\n",
            "number z = 2 <!--\n",
            "  <!-- nested -->\n",
            "  error: inside outer comment body\n",
            "-->\n",
            "match (v) { Done => … }\n",
            "```\n",
        );

        let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
        assert_eq!(extracted.examples.len(), 1);
        let ex = &extracted.examples[0];
        assert_eq!(
            ex.line_markers,
            vec![
                LineMarker {
                    line: 3,
                    kind: MarkerKind::Error,
                },
                LineMarker {
                    line: 4,
                    kind: MarkerKind::Error,
                },
            ]
        );
        assert!(ex.has_placeholders, "expected Unicode ellipsis placeholder");
    }

    #[test]
    fn string_literal_dots_do_not_trigger_placeholder_flag() {
        let md = "```\n<img alt=\"...\" />\n```\n";
        let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
        assert_eq!(extracted.examples.len(), 1);
        assert!(!extracted.examples[0].has_placeholders);
    }

    #[test]
    fn classifies_empty_ebnf_and_all_message_fence_forms() {
        let md = concat!(
            "```\n\n```\n\n",
            "```\nExpr ::= Term '+' Term\n```\n\n",
            "```\nwarning: lone warning\n```\n\n",
            "```\nerror[V006]: coded error\n```\n\n",
            "```\nwarning[V003]: coded warning\n```\n\n",
            "```\nerror at: colon variant\n```\n",
        );
        let extracted = extract_from_markdown(md, NON_LAROS_FENCES).expect("valid markdown");
        assert_eq!(
            extracted,
            ExtractionResult {
                examples: vec![],
                tagged_fences: 0,
                paired_message_fences: 0,
                standalone_message_fences: 4,
                skipped_non_laros: 1,
                skipped_empty: 1,
            }
        );
    }

    #[test]
    fn handles_crlf_nested_longer_fences_and_tilde_fences() {
        let md = concat!(
            "# Spec\r\n\r\n",
            "````\r\n",
            "match (x) {\r\n",
            "  Done(v) => ...\r\n",
            "}\r\n",
            "```\r\n",
            "````\r\n\r\n",
            "~~~\r\n",
            "number t = 1\r\n",
            "~~~\r\n",
        );
        let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
        assert_eq!(
            extracted,
            ExtractionResult {
                examples: vec![
                    DocExample {
                        doc_start_line: 3,
                        doc_end_line: 8,
                        section: String::from("Spec"),
                        code: String::from("match (x) {\n  Done(v) => ...\n}\n```"),
                        line_markers: vec![],
                        expected_messages: None,
                        has_placeholders: true,
                        is_excerpt: false,
                    },
                    DocExample {
                        doc_start_line: 10,
                        doc_end_line: 12,
                        section: String::from("Spec"),
                        code: String::from("number t = 1"),
                        line_markers: vec![],
                        expected_messages: None,
                        has_placeholders: false,
                        is_excerpt: false,
                    },
                ],
                tagged_fences: 0,
                paired_message_fences: 0,
                standalone_message_fences: 0,
                skipped_non_laros: 0,
                skipped_empty: 0,
            }
        );
    }

    #[test]
    fn rejects_unclosed_code_fence_with_exact_line_number() {
        let md = "# Broken\n\n```\nnumber x = 1\n";
        let err = extract_from_markdown(md, &[]).expect_err("must reject unclosed fence");
        assert_eq!(err, "unclosed code fence starting at line 3");
    }

    #[test]
    fn rejects_invalid_cli_arguments() {
        assert_eq!(parse_args(&[]), Ok(Mode::Stats));
        assert_eq!(parse_args(&[String::from("--stats")]), Ok(Mode::Stats));
        assert_eq!(parse_args(&[String::from("--check")]), Ok(Mode::Check));
        assert_eq!(parse_args(&[String::from("--help")]), Ok(Mode::Help));
        let err = parse_args(&[String::from("--check"), String::from("--extra")])
            .expect_err("must reject extra flags");
        assert!(err.contains("invalid arguments `--check --extra`"), "{err}");
    }

    #[test]
    fn parses_real_design_document_with_strict_invariants() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root");
        let text = fs::read_to_string(root.join("docs/design.md")).expect("docs/design.md exists");
        let extracted =
            extract_from_markdown(&text, NON_LAROS_FENCES).expect("docs/design.md parses cleanly");

        assert!(
            extracted.examples.len() > 500,
            "expected >500 Laros examples in docs/design.md, got {}",
            extracted.examples.len()
        );

        // Ensure zero misclassified message fences, EBNF rules, shell commands, or TS excerpts.
        for ex in &extracted.examples {
            let first = first_non_empty_line(&ex.code).expect("no empty examples");
            assert!(
                !is_message_fence(&ex.code),
                "message fence misclassified at L{}: {first}",
                ex.doc_start_line
            );
            assert!(
                !first.starts_with("npx ") && !first.starts_with("// ") && !first.contains("::="),
                "non-Laros block misclassified at L{}: {first}",
                ex.doc_start_line
            );
        }

        // Verify the very first example in Overview.
        let first = &extracted.examples[0];
        assert_eq!(first.section, "A first look");
        assert_eq!(first.doc_start_line, 19);
        assert!(
            first
                .code
                .starts_with("<!-- routes/shop/products.server.lr -->")
        );
        assert_eq!(first.expected_messages, None);
    }
}
