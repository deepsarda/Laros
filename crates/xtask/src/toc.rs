//! Generates and verifies `.agents/skills/laros-spec-lookup/references/toc.md`
//! from `docs/design.md` so the agent TOC never drifts out of sync.

use std::fs;
use std::path::Path;

use crate::markdown::{BlockEvent, scan_blocks};

const DOC_REL_PATH: &str = "docs/design.md";
const TOC_REL_PATH: &str = ".agents/skills/laros-spec-lookup/references/toc.md";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TocAction {
    Check,
    Write,
    Help,
}

fn parse_args(args: &[String]) -> Result<TocAction, String> {
    match args {
        [] => Ok(TocAction::Check),
        [flag] if flag == "--check" => Ok(TocAction::Check),
        [flag] if flag == "--write" => Ok(TocAction::Write),
        [flag] if flag == "--help" || flag == "-h" => Ok(TocAction::Help),
        _ => Err(format!(
            "invalid arguments `{}` for `toc` (expected `--check` or `--write`)",
            args.join(" ")
        )),
    }
}

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    let action = parse_args(args)?;
    if action == TocAction::Help {
        println!("USAGE: cargo xtask toc [--check | --write]");
        return Ok(());
    }

    let doc_path = workspace_root.join(DOC_REL_PATH);
    let toc_path = workspace_root.join(TOC_REL_PATH);

    let doc_text = fs::read_to_string(&doc_path)
        .map_err(|e| format!("failed to read `{}`: {e}", doc_path.display()))?;
    let expected = render_toc(&doc_text)?;

    if action == TocAction::Write {
        if let Some(parent) = toc_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create `{}`: {e}", parent.display()))?;
        }
        fs::write(&toc_path, &expected)
            .map_err(|e| format!("failed to write `{}`: {e}", toc_path.display()))?;
        println!("toc: updated `{TOC_REL_PATH}`.");
        return Ok(());
    }

    // Strict LF byte comparison (do NOT strip `\r\n`, which would mask CRLF corruption).
    let actual = fs::read_to_string(&toc_path)
        .map_err(|e| format!("failed to read `{}`: {e}", toc_path.display()))?;

    if actual != expected {
        return Err(format!(
            "`{TOC_REL_PATH}` is out of sync with `{DOC_REL_PATH}` (or has CRLF line endings); run `cargo xtask toc --write`"
        ));
    }

    println!("toc --check passed: `{TOC_REL_PATH}` is in sync with `{DOC_REL_PATH}`.");
    Ok(())
}

/// Renders the canonical LF Markdown TOC from `docs/design.md` text, ignoring
/// any `# ` / `## ` lines that appear inside fenced code blocks.
pub(crate) fn render_toc(doc_text: &str) -> Result<String, String> {
    let line_count = doc_text.lines().count();
    let events = scan_blocks(doc_text)?;

    let mut out = String::new();
    out.push_str("# Laros Design Document — Indexed Table of Contents\n\n");
    out.push_str(&format!(
        "Generated from `{DOC_REL_PATH}` ({line_count} lines). Use exact line numbers with `read_file`.\n"
    ));

    for event in events {
        if let BlockEvent::Heading { line, level, title } = event {
            if level == 1 {
                out.push_str(&format!("\n## L{line}: {title}\n"));
            } else if level == 2 {
                out.push_str(&format!("- **L{line}**: {title}\n"));
            }
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_exact_toc_ignoring_fenced_code_and_handling_crlf_and_bom() {
        let doc = concat!(
            "\u{feff}# Top  \r\n",
            "intro\r\n",
            "```bash\r\n",
            "# shell comment must be ignored\r\n",
            "## also ignored\r\n",
            "```\r\n",
            "~~~\r\n",
            "# tilde fence comment ignored\r\n",
            "~~~\r\n",
            "## Sub One  \r\n",
            "### Ignored H3\r\n",
            "#### Ignored H4\r\n",
            "#NoSpace\r\n",
            "##NoSpace\r\n",
            "    # Indented4\r\n",
            "## Sub Two\r\n",
        );
        let rendered = render_toc(doc).expect("valid markdown");
        assert_eq!(
            rendered,
            "# Laros Design Document — Indexed Table of Contents\n\n\
             Generated from `docs/design.md` (16 lines). Use exact line numbers with `read_file`.\n\n\
             ## L1: Top\n\
             - **L10**: Sub One\n\
             - **L16**: Sub Two\n"
        );
    }

    #[test]
    fn renders_empty_document_cleanly() {
        let rendered = render_toc("").expect("empty doc");
        assert_eq!(
            rendered,
            "# Laros Design Document — Indexed Table of Contents\n\n\
             Generated from `docs/design.md` (0 lines). Use exact line numbers with `read_file`.\n"
        );
    }

    #[test]
    fn rejects_extra_or_unknown_cli_arguments() {
        assert_eq!(parse_args(&[]), Ok(TocAction::Check));
        assert_eq!(parse_args(&[String::from("--check")]), Ok(TocAction::Check));
        assert_eq!(parse_args(&[String::from("--write")]), Ok(TocAction::Write));
        assert_eq!(parse_args(&[String::from("--help")]), Ok(TocAction::Help));
        assert_eq!(parse_args(&[String::from("-h")]), Ok(TocAction::Help));

        let extra = parse_args(&[String::from("--check"), String::from("--write")])
            .expect_err("must reject extra flags");
        assert!(
            extra.contains("invalid arguments `--check --write`"),
            "{extra}"
        );

        let unknown = parse_args(&[String::from("--bogus")]).expect_err("must reject unknown flag");
        assert!(unknown.contains("invalid arguments `--bogus`"), "{unknown}");
    }

    #[test]
    fn workspace_toc_is_in_sync_with_design_doc() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root");
        run(root, &[String::from("--check")]).expect("toc.md must match docs/design.md");
    }
}
