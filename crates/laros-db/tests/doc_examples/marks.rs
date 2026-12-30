//! Each line that the document marks with `error` or `warning` has its error, and no line around it has
//! one, in fragments too. The list `marked_lines.txt` has a small program around each of these examples,
//! and says which error a marked line has. What isn't right yet stands there too, with its reason.
//!
//! `laros-syntax` checks the lines marked with `syntax error`.

use std::collections::BTreeMap;
use std::fmt;

use laros_db::{
    DbLocate, ItemId, LarosDb, LarosFile, diagnostics_in_project, file_items, infer, match_report,
    project_and_route_diagnostics, suppress_allowed,
};
use laros_diagnostics::{Diagnostic, LineMap, Locate, Severity, one_per_line};
use laros_docs::ExtractionResult;
use laros_test_support::programs::{Block, Message};

use crate::project::{file_path, project_of};
use crate::whole_files::{WholeFile, line_of, whole_files};

/// What a marked line has in the list when it has no error.
const NONE: &str = "none";

/// How many marked lines have their error, and how many entries wait, by the first word of their reason.
#[derive(Debug, Default)]
pub(crate) struct Marked {
    right: usize,
    pub(crate) not_yet: BTreeMap<String, usize>,
}

impl fmt::Display for Marked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} marked lines have their error", self.right)?;
        let mut not_yet = self.not_yet.iter();
        not_yet.try_for_each(|(why, count)| write!(f, ", {count} entries wait ({why})"))
    }
}

/// Holds each marked example of `extracted` against its block in `list`: a count of what's right and what
/// isn't yet, or a report of every example whose errors aren't just those of its block.
pub(crate) fn check_marks(extracted: &ExtractionResult, list: &[Block]) -> Result<Marked, String> {
    let (files, _) = whole_files(extracted);
    let mut blocks: Vec<&Block> = list.iter().collect();
    let mut under: BTreeMap<&str, usize> = BTreeMap::new();
    let mut marked = Marked::default();
    let mut wrong = Vec::new();
    for example in &extracted.examples {
        let code: Vec<&str> = example.code.lines().collect();
        let is_marked = |line: &usize| has_mark(code[line - 1]);
        let marks: Vec<usize> = (1..=code.len()).filter(is_marked).collect();
        let Some(&first) = marks.first() else {
            continue;
        };
        let mut title = example.headings.last().cloned().unwrap_or_default();
        let nth = under.entry(example.headings.last().map_or("", String::as_str));
        let nth = nth.and_modify(|nth| *nth += 1).or_insert(1);
        if *nth > 1 {
            title = format!("{title} {nth}");
        }
        let line = example.doc_line(first);
        let Some(at) = blocks.iter().position(|block| block.title == title) else {
            wrong.push(format!("{line}: no block `=== {title}`"));
            continue;
        };
        let block = blocks.remove(at);
        let listed = errors_listed(block, &mut marked);
        let whole = files.iter().find(|f| std::ptr::eq(f.example, example));
        let program = match whole {
            Some(whole) if block.sections.is_empty() => Program::printed(whole, &files),
            _ => Program::around(&code, &marks, block),
        };
        let today = program.errors_at(&marks);
        if today != listed {
            wrong.push(format!(
                "{line} (`=== {title}`)\n  today: {today:#?}\n  in the list: {listed:#?}"
            ));
        }
    }
    let unused = blocks.iter().map(|block| &block.title);
    wrong.extend(unused.map(|title| format!("no marked example for the block `=== {title}`")));
    if wrong.is_empty() {
        return Ok(marked);
    }
    Err(wrong.join("\n\n"))
}

/// Whether a comment in `line` starts with `error` or `warning`, and not with a longer word.
fn has_mark(line: &str) -> bool {
    let mut comments = line.split("<!-- ").skip(1);
    comments.any(|comment| {
        let word = comment.split(|c: char| !c.is_alphanumeric()).next();
        matches!(word, Some("error" | "warning"))
    })
}

/// The errors that `block` lists, as [`Program::errors_at`] has them, counted in `marked`.
fn errors_listed(block: &Block, marked: &mut Marked) -> Vec<String> {
    let mut listed = Vec::new();
    let mut lines = block.lines.iter().peekable();
    while let Some(line) = lines.next() {
        let why = lines.next_if(|line| line.starts_with("   "));
        let why = why.and_then(|why| why.trim().split_once(": "));
        match (line.split_at_checked(3), why) {
            (Some(("!! ", error)), None) if error != NONE => {
                marked.right += 1;
                listed.push(error.to_owned());
            }
            (Some((kind @ ("?? " | "?+ "), error)), Some((why, _))) => {
                *marked.not_yet.entry(why.to_owned()).or_default() += 1;
                let elsewhere = if kind == "?+ " { "elsewhere: " } else { "" };
                listed.push(format!("{elsewhere}{error}"));
            }
            _ => block.at.fail(&format!(
                "{line:?} is no `!!` with an error, and no `??` or `?+` with its reason below"
            )),
        }
    }
    listed
}

/// An example with the code around it.
struct Program<'a> {
    db: LarosDb,
    /// The files whose errors count. The first one has the example.
    paths: Vec<&'a str>,
    /// The line of the example that each line of its file is. `None`: it stands around the example.
    lines: Vec<Option<usize>>,
}

impl<'a> Program<'a> {
    /// A file that the document prints, among its other `files`.
    fn printed(file: &WholeFile<'a>, files: &[WholeFile<'a>]) -> Self {
        Self {
            db: project_of(file, files),
            paths: vec![file.path],
            lines: (1..=file.example.code.lines().count()).map(Some).collect(),
        }
    }

    /// The files of `block`, with the example's `code` where it says so. One of them has all of the lines `marks`, since
    /// nothing is checked about a line that's in no file.
    fn around(code: &[&str], marks: &[usize], block: &'a Block) -> Self {
        let mut db = LarosDb::default();
        let (mut paths, mut of_example) = (Vec::new(), Vec::new());
        for file in &block.sections {
            let (mut text, mut lines) = (String::new(), Vec::new());
            for line in &file.lines {
                let part = line.strip_prefix("«example");
                if let Some(part) = part.and_then(|part| part.strip_suffix('»')) {
                    let mut ends = part.split('-').filter_map(|n| n.trim().parse().ok());
                    let from = ends.next().unwrap_or(1);
                    let to = ends
                        .next()
                        .unwrap_or(if part.is_empty() { code.len() } else { from });
                    lines.extend((from..=to).map(Some));
                    text += &code[from - 1..to].join("\n");
                } else {
                    lines.push(None);
                    text += line;
                }
                text.push('\n');
            }
            db.set_file(file_path(&file.name), text);
            if lines.iter().any(Option::is_some) {
                paths.insert(0, file.name.as_str());
                of_example = lines;
            } else {
                paths.push(&file.name);
            }
        }
        if let Some(mark) = marks
            .iter()
            .find(|&&mark| !of_example.contains(&Some(mark)))
        {
            block.at.fail(&format!(
                "line {mark} of the example is marked, and no file of this block has it: {:?}",
                code[mark - 1]
            ));
        }
        Self {
            db,
            paths,
            lines: of_example,
        }
    }

    /// The error that people see at each of the lines `marks` of the example, or [`NONE`], and then every
    /// other one. A `...` stands for code that the document leaves out, so it has none.
    fn errors_at(&self, marks: &[usize]) -> Vec<String> {
        let locate = DbLocate::new(&self.db);
        let mut at_marks = vec![NONE.to_owned(); marks.len()];
        let mut elsewhere = Vec::new();
        for path in &self.paths {
            let Some(file) = self.db.laros_file(&file_path(path)) else {
                continue; // the types of a package
            };
            let text = file.source().text(&self.db);
            let range = |error: &Diagnostic| locate.range(&error.anchor);
            let is_left_out = |error: &Diagnostic| {
                range(error).is_some_and(|at| matches!(&text[at], "..." | "…"))
            };
            let errors = all_errors(&self.db, file, is_left_out);
            for error in one_per_line(errors, range, &LineMap::new(&*text)) {
                let words = error.message.words(&locate).collect();
                let name = error.message.name();
                let mut says = Message {
                    name,
                    filled: words,
                }
                .to_string();
                if error.code().row().severity == Severity::Warning {
                    says.insert_str(0, "warning ");
                }
                let line = range(&error).map(|at| line_of(&text, at.start().into()));
                let line = line.filter(|_| path == &self.paths[0]);
                let line = line.and_then(|line| self.lines[line - 1]);
                match marks.iter().position(|&mark| line == Some(mark)) {
                    Some(nth) if at_marks[nth] == NONE => at_marks[nth] = says,
                    _ => elsewhere.push(format!("elsewhere: {says}")),
                }
            }
        }
        at_marks.extend(elsewhere);
        at_marks
    }
}

/// Every error of `file`, those of the whole project too, without those that say `is_left_out`: that a `...` isn't code.
/// Where the document leaves code out, the types don't wait for it.
fn all_errors(
    db: &LarosDb,
    file: LarosFile,
    is_left_out: impl Fn(&Diagnostic) -> bool,
) -> Vec<Diagnostic> {
    let path = file.source().path(db);
    let mut errors = project_and_route_diagnostics(db).to_vec();
    errors.retain(|error| error.anchor.file() == Some(path));
    errors.extend(diagnostics_in_project(db, file));
    let found = errors.len();
    errors.retain(|error| !is_left_out(error));
    if errors.len() < found && !errors.iter().any(|error| error.code().is_syntax()) {
        for item in file_items(db, file).all_items() {
            let item = ItemId::new(db, item.key.clone());
            errors.extend(infer(db, item).diagnostics.iter().cloned());
            errors.extend(match_report(db, item).diagnostics.iter().cloned());
        }
    }
    suppress_allowed(db, &mut errors);
    errors
}
