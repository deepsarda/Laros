//! Checks how the workspace cites `docs/design.md`: every file under `crates/`, `AGENTS.md` and
//! `README.md`.
//!
//! - **By line number is refused** ([`lines`]). A line number goes stale with the next edit above
//!   it, so code and tests cite the spec by its heading path
//!   (`Compiler → 10. The front end → Name resolution`).
//! - **A heading path must lead somewhere** ([`sections`]): each title in it is a section of the
//!   document as it is now, so a renamed one is noticed.
//!
//! A report that must name a line it found in the document prints a [`laros_docs::DocLine`], the
//! one place that writes the path and the line together. It holds a line read from the document
//! by the same run, so it can't go stale.

mod lines;
mod passage;
mod sections;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use laros_docs::{DESIGN_DOC_PATH, read_design_doc};

use crate::citations::lines::line_citations;
use crate::citations::passage::passages;
use crate::citations::sections::Sections;

/// The folder scanned whole.
const SCANNED_DIR: &str = "crates";
/// The files scanned besides it.
const SCANNED_FILES: [&str; 2] = ["AGENTS.md", "README.md"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CitationsAction {
    Check,
    Help,
}

fn parse_args(args: &[String]) -> Result<CitationsAction, String> {
    match args {
        [] => Ok(CitationsAction::Check),
        [flag] if flag == "--check" => Ok(CitationsAction::Check),
        [flag] if flag == "--help" || flag == "-h" => Ok(CitationsAction::Help),
        _ => Err(format!(
            "invalid arguments `{}` for `citations` (expected `--check`)",
            args.join(" ")
        )),
    }
}

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    if parse_args(args)? == CitationsAction::Help {
        println!("USAGE: cargo xtask citations [--check]");
        return Ok(());
    }
    let doc = read_design_doc(workspace_root)?;
    println!("{}", check(workspace_root, &doc)?);
    Ok(())
}

/// The report of a workspace that cites no line of `doc` and no section it doesn't hold; else an
/// error that lists every citation that does.
fn check(workspace_root: &Path, doc: &str) -> Result<String, String> {
    let sections = Sections::read(doc)?;
    let mut files = Vec::new();
    collect_files(&workspace_root.join(SCANNED_DIR), SCANNED_DIR, &mut files)?;
    files.extend(SCANNED_FILES.map(|name| (name.to_owned(), workspace_root.join(name))));

    let mut found = Findings::default();
    for (rel_path, abs_path) in &files {
        let bytes = fs::read(abs_path)
            .map_err(|e| format!("failed to read `{}`: {e}", abs_path.display()))?;
        // A file that isn't UTF-8 is read too: what isn't text cites nothing.
        found.add(scan_file(
            rel_path,
            &String::from_utf8_lossy(&bytes),
            &sections,
        ));
    }

    if found.lines.is_empty() && found.stale.is_empty() {
        return Ok(format!(
            "citations --check passed: no citation of `{DESIGN_DOC_PATH}` by line number, and each \
             of {} titles in a heading path leads to a section ({} files: `{SCANNED_DIR}/`, {}).",
            found.titles,
            files.len(),
            SCANNED_FILES.map(|name| format!("`{name}`")).join(", ")
        ));
    }
    // Each kind of finding has its own count and its own advice, the line numbers first, with a
    // blank line between the two.
    let mut parts = Vec::new();
    if !found.lines.is_empty() {
        parts.push(format!(
            "{} citation(s) of `{DESIGN_DOC_PATH}` by line number; cite the section by its heading path instead:\n{}",
            found.lines.len(),
            found.lines.join("\n")
        ));
    }
    if !found.stale.is_empty() {
        parts.push(format!(
            "{} citation(s) of a section `{DESIGN_DOC_PATH}` doesn't hold; write the title it has now:\n{}",
            found.stale.len(),
            found.stale.join("\n")
        ));
    }
    Err(parts.join("\n\n"))
}

/// What is wrong with the citations read so far, each as `path:line: …`, in file order.
#[derive(Debug, Default, PartialEq, Eq)]
struct Findings {
    /// The lines that cite one of the document's by its number.
    lines: Vec<String>,
    /// The heading paths that lead to no section.
    stale: Vec<String>,
    /// How many titles in a heading path lead to a section.
    titles: usize,
}

impl Findings {
    fn add(&mut self, other: Self) {
        self.lines.extend(other.lines);
        self.stale.extend(other.stale);
        self.titles += other.titles;
    }
}

/// What is wrong with the citations of one file, whose text is `text`.
fn scan_file(rel_path: &str, text: &str, sections: &Sections) -> Findings {
    let mut found = Findings::default();
    let mut citing_lines = BTreeSet::new();
    for passage in passages(rel_path, text) {
        citing_lines.extend(
            line_citations(&passage.text)
                .into_iter()
                .map(|offset| passage.line_at(offset)),
        );
        if passage.is_prose {
            let paths = sections.follow_paths(&passage.text);
            found.titles += paths.followed;
            found.stale.extend(paths.stale.into_iter().map(|stale| {
                format!(
                    "{rel_path}:{}: no section \"{}\" under \"{}\"",
                    passage.line_at(stale.offset),
                    stale.title,
                    stale.under
                )
            }));
        }
    }
    let source: Vec<&str> = text.lines().collect();
    found.lines = citing_lines
        .into_iter()
        .map(|line| format!("{rel_path}:{line}: {}", source[line - 1].trim()))
        .collect();
    found
}

/// Every file under `dir`, as its `/`-separated path from the workspace root and its full path,
/// in sorted order so the report is the same on every machine.
fn collect_files(
    dir: &Path,
    rel_dir: &str,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let mut entries = fs::read_dir(dir)
        .map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?
        .map(|entry| entry.map_err(|e| format!("failed to read `{}`: {e}", dir.display())))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel_path = format!("{rel_dir}/{name}");
        let file_type = entry
            .file_type()
            .map_err(|e| format!("failed to stat `{rel_path}`: {e}"))?;
        if file_type.is_dir() {
            collect_files(&entry.path(), &rel_path, out)?;
        } else if file_type.is_file() {
            out.push((rel_path, entry.path()));
        }
    }
    Ok(())
}
