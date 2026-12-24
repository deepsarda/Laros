//! The source line that the terminal shows under an error, and the marks below it
//! (`docs/errors.md`, What an error looks like; API reference → 20.3 Diagnostics).
//!
//! Each text is written with `«` and `»` around its mistake, like `} «elif» (total > 100) {`.

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Code, LineMap, PlacedDiagnostic, SettledSeverity, render_terminal};

mod dangerous_characters;
mod growth;
mod long_lines;
mod marks;
mod names_and_messages;
mod random_texts;
mod several_errors;
mod shape;
mod what_tools_get;

/// A file's text, and the range of the mistake in it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mistake {
    text: String,
    range: TextRange,
}

impl Mistake {
    /// `marked` without its `«` and `»`, and the range between them. `None` if one is missing.
    fn read(marked: &str) -> Option<Self> {
        let (before, rest) = marked.split_once('«')?;
        let (wrong, after) = rest.split_once('»')?;
        Some(Self {
            text: [before, wrong, after].concat(),
            range: TextRange::at(TextSize::of(before), TextSize::of(wrong)),
        })
    }

    /// The error of the document's example, placed at this mistake.
    fn placed(&self) -> PlacedDiagnostic {
        let map = LineMap::new(self.text.as_str());
        PlacedDiagnostic {
            code: Code::S159,
            severity: SettledSeverity::Error,
            lint: None,
            message: String::from("Laros has no `elif`"),
            fix: String::from("Write `else if`."),
            file: Some(FilePath::new("routes/cart/page.lr").expect("a valid path")),
            range: Some(map.to_json_range(self.range)),
            source_line: Some(map.source_line(self.range)),
            chain: vec![],
            more: 0,
            count_in_text: false,
        }
    }

    /// The source line and the marks as they're printed, without what stands before them: the
    /// line's number and the two `|`. What's printed around them, and these, have to be exactly as
    /// the document shows them. Otherwise it gives all that's printed.
    fn rows(&self) -> Result<[String; 2], String> {
        let start = usize::from(self.range.start());
        let line = self.text[..start].matches('\n').count() + 1;
        let printed = render_terminal(&[self.placed()]);
        let first = format!("error[S159]: Laros has no `elif` (routes/cart/page.lr:{line}).\n");
        let last = "\n             Write `else if`.\n1 error\nRead more: laros explain S159\n";
        let rows = || {
            let rows = printed.strip_prefix(&first)?.strip_suffix(last)?;
            let (source, marks) = rows.split_once('\n')?;
            let source = source.strip_prefix(&format!("{line:>12} |"))?;
            // Where the line is empty, nothing follows the `|`, not even a space.
            let source = match source {
                "" => source,
                _ => source.strip_prefix(' ')?,
            };
            let marks = marks.strip_prefix("             | ")?;
            let is_one_line = !source.contains('\n') && !marks.contains('\n');
            is_one_line.then(|| [source.to_owned(), marks.to_owned()])
        };
        rows().ok_or_else(|| printed.clone())
    }
}

/// All that's printed for the one mistake of `marked`.
fn printed(marked: &str) -> String {
    let mistake = Mistake::read(marked).expect("a text with its mistake marked");
    render_terminal(&[mistake.placed()])
}

/// Asserts, for each row, that the mistake marked in the first text prints the second as its source
/// line and the third below it.
///
/// # Panics
/// Panics if any row prints something else, showing the first ten.
#[track_caller]
fn assert_rows<T: AsRef<str>>(rows: &[(T, T, T)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(marked, source, marks)| {
            let (marked, expected) = (marked.as_ref(), [source.as_ref(), marks.as_ref()]);
            let mistake = Mistake::read(marked).expect("a text with its mistake marked");
            let printed = match mistake.rows() {
                Ok(printed) if printed == expected => return None,
                Ok([source, marks]) => format!("{source:?}\n{marks:?}"),
                Err(printed) => printed.escape_debug().to_string(),
            };
            let [source, marks] = expected;
            Some(format!(
                "\n{marked:?}\nprints\n{printed}\nand should print\n{source:?}\n{marks:?}\n"
            ))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} texts print something else, the first ten:\n{}",
        wrong.len(),
        rows.len(),
        wrong[..wrong.len().min(10)].concat()
    );
}
