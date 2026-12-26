//! Real Laros text to mutate: every Laros example of `docs/design.md`, as `laros-docs` reads
//! them, the source of every compiler snapshot in the workspace, and the code of the crate's
//! [programs](crate::programs): correct ones and ordinary mistakes.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use laros_docs::{DocLine, design_doc_examples};

use crate::programs::code_of_programs;

/// Where a text is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// An example of the design document, by the line its text starts on.
    Spec(DocLine),
    /// A snapshot, by its `/`-separated path under `crates/`.
    Snapshot(String),
    /// A program, or a mistake in one.
    Program,
}

/// One real text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub origin: Origin,
    /// The text.
    pub text: String,
    /// The file the example names in its first line's comment, like
    /// `<!-- routes/shop/page.lr -->`, when it names one.
    pub path: Option<String>,
}

/// The spec's examples in the document's order, then the snapshots' sources in path order, then the
/// code of the programs in the order of their files, read once. The order depends on nothing else, so
/// a seed draws the same texts on every run until the document, a snapshot or a program changes.
pub fn corpus() -> &'static [Example] {
    static CORPUS: OnceLock<Vec<Example>> = OnceLock::new();
    CORPUS.get_or_init(|| {
        let mut all = spec_examples();
        all.extend(snapshot_sources());
        all.extend(program_texts());
        all
    })
}

pub(super) fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every Laros example of `docs/design.md`, each ending with a line break, in the order they're
/// written.
pub fn spec_examples() -> Vec<Example> {
    design_doc_examples(&workspace_root())
        .expect("docs/design.md's examples are read")
        .examples
        .into_iter()
        .map(|example| {
            let origin = Origin::Spec(example.doc_line(1));
            let mut text = example.code;
            text.push('\n');
            Example {
                origin,
                path: named_path(&text),
                text,
            }
        })
        .collect()
}

/// The path an example's first-line comment names, like `routes/shop/page.lr` in
/// `<!-- routes/shop/page.lr -->` or `seal.client.lr` in `<!-- seal.client.lr, an excerpt -->`.
fn named_path(text: &str) -> Option<String> {
    let rest = text.strip_prefix("<!-- ")?;
    let word: String = rest
        .chars()
        .take_while(|&c| !c.is_whitespace() && c != ',')
        .collect();
    let plain = word
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-[]()".contains(c));
    (plain && word.ends_with(".lr")).then_some(word)
}

/// The source of every snapshot made by `format_compiler_snapshot`, under each crate's
/// `tests/`, in path order.
pub fn snapshot_sources() -> Vec<Example> {
    let mut files = Vec::new();
    let crates = workspace_root().join("crates");
    for entry in sorted_dir(&crates) {
        collect_snapshots(&entry.join("tests"), &mut files);
    }
    files
        .into_iter()
        .filter_map(|path| {
            let snap = fs::read_to_string(&path).ok()?;
            let text = snapshot_source(&snap)?;
            let origin = path
                .strip_prefix(&crates)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            Some(Example {
                origin: Origin::Snapshot(origin),
                text,
                path: None,
            })
        })
        .collect()
}

/// The code of the programs, each text once: a right program often stands beside several wrong ones.
fn program_texts() -> Vec<Example> {
    let mut seen = HashSet::new();
    code_of_programs()
        .into_iter()
        .filter(|text| !text.trim().is_empty() && seen.insert(text.clone()))
        .map(|text| Example {
            origin: Origin::Program,
            text,
            path: None,
        })
        .collect()
}

pub(super) fn sorted_dir(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}

fn collect_snapshots(dir: &Path, out: &mut Vec<PathBuf>) {
    for path in sorted_dir(dir) {
        if path.is_dir() {
            collect_snapshots(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "snap") {
            out.push(path);
        }
    }
}

/// The source a snapshot shows, read back: its byte count is in the header, and a shown
/// source that holds `<CR>` or `<BOM>` is marked, with each `<` that could start a marker
/// doubled (see `format_compiler_snapshot`).
fn snapshot_source(snap: &str) -> Option<String> {
    const HEAD: &str = "=== SOURCE (";
    let start = snap.find(HEAD)? + HEAD.len();
    let bytes: usize = snap[start..].split(' ').next()?.parse().ok()?;
    let body_start = start + snap[start..].find('\n')? + 1;
    let body_len = snap[body_start..].find("=== OUTPUT ===\n")?;
    let shown = &snap[body_start..body_start + body_len];
    let mut text = read_back(shown);
    if text.len() == bytes + 1 && text.ends_with('\n') {
        text.pop();
    }
    (text.len() == bytes).then_some(text)
}

fn read_back(shown: &str) -> String {
    if !shown.contains("<CR>") && !shown.contains("<BOM>") {
        return shown.to_owned();
    }
    let mut out = String::with_capacity(shown.len());
    let mut rest = shown;
    while let Some(ch) = rest.chars().next() {
        let (read, len) = if rest.starts_with("<<") {
            ('<', 2)
        } else if rest.starts_with("<CR>") {
            ('\r', 4)
        } else if rest.starts_with("<BOM>") {
            ('\u{feff}', 5)
        } else {
            (ch, ch.len_utf8())
        };
        out.push(read);
        rest = &rest[len..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format_compiler_snapshot;

    #[test]
    fn a_snapshot_source_reads_back_byte_for_byte() {
        for source in ["", "\n", "a", "a\r\n<b", "\u{feff}x <CR>", "<<", "é\r"] {
            let snap = format!(
                "---\nsource: x\n---\n{}",
                format_compiler_snapshot(source, "T", &["d"])
            );
            assert_eq!(
                snapshot_source(&snap).as_deref(),
                Some(source),
                "{source:?}"
            );
        }
    }

    #[test]
    fn an_example_names_its_file_in_its_first_comment() {
        assert_eq!(
            named_path("<!-- routes/shop/page.lr -->\npage P() {}\n").as_deref(),
            Some("routes/shop/page.lr")
        );
        assert_eq!(
            named_path("<!-- seal.client.lr, an excerpt -->\n").as_deref(),
            Some("seal.client.lr")
        );
        assert_eq!(named_path("<!-- a note -->\n"), None);
        assert_eq!(named_path("page P() {}\n"), None);
    }

    #[test]
    fn each_spec_example_starts_on_the_line_its_origin_names() {
        let doc = laros_docs::read_design_doc(&workspace_root()).expect("read docs/design.md");
        let lines: Vec<&str> = doc.lines().collect();
        for example in spec_examples() {
            let Origin::Spec(line) = example.origin else {
                panic!("not from the document: {example:?}");
            };
            // A fence in a list item is dedented, so the document's line may start with spaces.
            let first = example.text.lines().next().unwrap_or_default();
            assert!(lines[line.0 - 1].ends_with(first), "{line}: {first:?}");
            assert!(lines[line.0 - 2].trim_start().starts_with("```"), "{line}");
            assert!(example.text.ends_with('\n'), "{line}");
        }
    }

    #[test]
    fn the_corpus_is_read_in_the_same_order_every_time() {
        let read = || (spec_examples(), snapshot_sources(), program_texts());
        assert_eq!(read(), read());
    }

    #[test]
    fn the_corpus_holds_the_spec_examples_the_snapshot_sources_and_the_programs() {
        let count = |is_from: fn(&Origin) -> bool| {
            let origins = corpus().iter().map(|example| &example.origin);
            origins.filter(|origin| is_from(origin)).count()
        };
        let spec = count(|origin| matches!(origin, Origin::Spec(_)));
        assert!(spec > 500, "only {spec} spec examples");
        let snapshots = count(|origin| matches!(origin, Origin::Snapshot(_)));
        assert!(snapshots > 200, "only {snapshots} snapshot sources");
        let programs = count(|origin| matches!(origin, Origin::Program));
        assert!(programs > 1000, "only {programs} programs");
        assert!(corpus().iter().filter(|e| e.path.is_some()).count() > 100);
    }
}
