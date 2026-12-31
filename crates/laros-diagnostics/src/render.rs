//! Sorting, template formatting, terminal rendering, and `--json` serialization for placed
//! Laros diagnostics.

use laros_base::FilePath;
use serde::Serialize;

use crate::text::{for_terminal, visible};
use crate::{Code, JsonRange, SettledSeverity, SourceLine, help};

/// One resolved chain link ready for terminal, JSON, or LSP output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedLink {
    pub text: String,
    pub note: String,
    pub file: FilePath,
    pub line: u32,
    pub column: u32,
}

/// One resolved diagnostic ready for sorting, merging, and printing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedDiagnostic {
    pub code: Code,
    pub severity: SettledSeverity,
    pub lint: Option<&'static str>,
    pub message: String,
    /// What to do. A `\n` stands between two lines, each for one thing that the reader could have meant.
    pub fix: String,
    pub file: Option<FilePath>,
    pub range: Option<JsonRange>,
    /// The line `range` starts on, for the terminal: the editor and `--json` get the range alone.
    pub source_line: Option<SourceLine>,
    pub chain: Vec<PlacedLink>,
    pub more: u32,
    pub count_in_text: bool,
}

impl PlacedDiagnostic {
    /// The one that says `message`, its severity settled for `command`: a printer's test input.
    /// A real list is placed from its diagnostics by [`crate::place_all`].
    #[cfg(test)]
    #[must_use]
    pub(crate) fn from_message(
        message: impl Into<crate::Message>,
        command: crate::CommandKind,
        file: Option<FilePath>,
        range: Option<JsonRange>,
        chain: Vec<PlacedLink>,
        more: u32,
    ) -> Self {
        let message = message.into();
        let row = message.code().row();
        Self {
            code: message.code(),
            severity: row.severity.settle(command),
            lint: row.lint,
            message: message.text(&crate::NoSource),
            fix: message.help(&crate::NoSource),
            file,
            range,
            source_line: None,
            chain,
            more,
            count_in_text: row.count_in_text,
        }
    }

    fn sort_key(&self) -> (Option<&str>, Option<u32>, Option<u32>, Code, &str) {
        (
            self.file.as_ref().map(FilePath::as_str),
            self.range.map(|r| r.line),
            self.range.map(|r| r.column),
            self.code,
            self.message.as_str(),
        )
    }
}

/// Sorts a placed list into the order it's printed, by `(file, line, column)`: the project's
/// first, then each file's by path, its whole-file ones first (What stops a flood of
/// follow-on errors, "Every diagnostic is printed"). Code and message break a tie, so the
/// order never depends on the order the list was collected in.
#[must_use]
pub fn sort_placed(mut diagnostics: Vec<PlacedDiagnostic>) -> Vec<PlacedDiagnostic> {
    diagnostics.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    diagnostics
}

fn format_one_terminal(diag: &PlacedDiagnostic) -> String {
    let prefix = format!("{}[{}]: ", diag.severity.as_str(), diag.code.as_str());
    let indent = " ".repeat(prefix.len());
    let file = diag.file.as_ref().map(|file| visible(file.as_str()));
    let place = match (file, diag.range) {
        (Some(file), Some(range)) => format!(" ({file}:{})", range.line),
        (Some(file), None) => format!(" ({file})"),
        (None, _) => String::new(),
    };

    let mut out = String::new();
    let message = for_terminal(&diag.message);
    out.push_str(&format!("{prefix}{message}{place}.\n"));
    // It's the line of the place above, so it stands before the chain, whose lines have their own.
    if let (Some(line), Some(range)) = (&diag.source_line, diag.range) {
        line.print(&mut out, range.line, indent.len());
    }
    push_chain(&mut out, &indent, &diag.chain);
    if diag.more > 0 && !diag.count_in_text {
        out.push_str(&format!("{indent}  and {} more\n", diag.more));
    }
    help::print(&mut out, &diag.fix, indent.len());
    out
}

/// A chain's lines, as Compiler → 12. Diagnostics prints its example: two spaces further in
/// than the fix, the first link (where the chain starts) bare and each after it behind `→ `,
/// two spaces further in again; every note in one column, three spaces past the longest link;
/// each line ending with its own `(path:line)`.
fn push_chain(out: &mut String, indent: &str, chain: &[PlacedLink]) {
    let starts: Vec<String> = chain
        .iter()
        .enumerate()
        .map(|(index, link)| match index {
            0 => format!("  {}", for_terminal(&link.text)),
            _ => format!("    → {}", for_terminal(&link.text)),
        })
        .collect();
    let notes_at = starts
        .iter()
        .map(|start| start.chars().count())
        .max()
        .unwrap_or(0)
        + 3;
    for (start, link) in starts.iter().zip(chain) {
        let gap = " ".repeat(notes_at - start.chars().count());
        let (note, file) = (for_terminal(&link.note), visible(link.file.as_str()));
        out.push_str(&format!(
            "{indent}{start}{gap}{note} ({file}:{})\n",
            link.line
        ));
    }
}

/// Renders a list of placed diagnostics to Laros's canonical terminal format.
///
/// Returns an empty string when `diagnostics` is empty (API reference → 20.3 Diagnostics, **What's printed**: a clean run prints nothing).
#[must_use]
pub fn render_terminal(diagnostics: &[PlacedDiagnostic]) -> String {
    if diagnostics.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    let mut errors = 0usize;
    let mut warnings = 0usize;

    for diag in diagnostics {
        match diag.severity {
            SettledSeverity::Error => errors += 1,
            SettledSeverity::Warning => warnings += 1,
        }
        out.push_str(&format_one_terminal(diag));
    }

    let summary = match (errors, warnings) {
        (e, 0) => format!("{e} {}", plural("error", "errors", e)),
        (0, w) => format!("{w} {}", plural("warning", "warnings", w)),
        (e, w) => format!(
            "{e} {}, {w} {}",
            plural("error", "errors", e),
            plural("warning", "warnings", w)
        ),
    };
    let code = diagnostics[0].code.as_str();
    out.push_str(&format!("{summary}\nRead more: laros explain {code}\n"));
    out
}

const fn plural(singular: &'static str, plural_word: &'static str, count: usize) -> &'static str {
    if count == 1 { singular } else { plural_word }
}

#[derive(Serialize)]
struct JsonEnvelope<'a> {
    diagnostics: Vec<JsonDiag<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JsonDiag<'a> {
    severity: &'static str,
    code: &'static str,
    lint: Option<&'static str>,
    message: &'a str,
    fix: &'a str,
    file: Option<&'a str>,
    line: Option<u32>,
    column: Option<u32>,
    end_line: Option<u32>,
    end_column: Option<u32>,
    chain: Vec<JsonLink<'a>>,
    more: u32,
}

#[derive(Serialize)]
struct JsonLink<'a> {
    text: &'a str,
    note: &'a str,
    file: &'a str,
    line: u32,
    column: u32,
}

/// Renders a list of placed diagnostics to the exact `--json` schema from
/// `docs/design.md` (API reference -> 20.3 Diagnostics).
#[must_use]
pub fn render_json(diagnostics: &[PlacedDiagnostic]) -> String {
    let items: Vec<JsonDiag<'_>> = diagnostics
        .iter()
        .map(|d| JsonDiag {
            severity: d.severity.as_str(),
            code: d.code.as_str(),
            lint: d.lint,
            message: d.message.as_str(),
            fix: d.fix.as_str(),
            file: d.file.as_ref().map(FilePath::as_str),
            line: d.range.map(|r| r.line),
            column: d.range.map(|r| r.column),
            end_line: d.range.map(|r| r.end_line),
            end_column: d.range.map(|r| r.end_column),
            chain: d
                .chain
                .iter()
                .map(|l| JsonLink {
                    text: l.text.as_str(),
                    note: l.note.as_str(),
                    file: l.file.as_str(),
                    line: l.line,
                    column: l.column,
                })
                .collect(),
            more: d.more,
        })
        .collect();

    serde_json::to_string_pretty(&JsonEnvelope { diagnostics: items })
        .expect("JsonEnvelope serialization is infallible")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CommandKind;
    use crate::messages::{F015, F019, H002, S004, S022};

    #[test]
    fn renders_missing_alt_error_terminal_and_json_matching_design_doc_exactly() {
        let diag = PlacedDiagnostic::from_message(
            H002 {},
            CommandKind::Check,
            Some(FilePath::new("product/page.lr").unwrap()),
            Some(JsonRange {
                line: 12,
                column: 5,
                end_line: 12,
                end_column: 30,
            }),
            vec![],
            0,
        );

        let terminal = render_terminal(std::slice::from_ref(&diag));
        assert_eq!(
            terminal,
            concat!(
                "error[H002]: This picture doesn't have an `alt`, the text for people who can't see it (product/page.lr:12).\n",
                "             - If the picture shows something, say what, for example: `alt=\"A red bicycle\"`.\n",
                "             - If it's only decoration, write `alt=\"\"`. Then screen readers skip it.\n",
                "1 error\n",
                "Read more: laros explain H002\n",
            )
        );

        let json: serde_json::Value =
            serde_json::from_str(&render_json(&[diag])).expect("valid json");
        assert_eq!(
            json,
            serde_json::json!({
                "diagnostics": [
                    {
                        "severity": "error",
                        "code": "H002",
                        "lint": "useAltText",
                        "message": "This picture doesn't have an `alt`, the text for people who can't see it",
                        "fix": "If the picture shows something, say what, for example: `alt=\"A red bicycle\"`.\nIf it's only decoration, write `alt=\"\"`. Then screen readers skip it.",
                        "file": "product/page.lr",
                        "line": 12,
                        "column": 5,
                        "endLine": 12,
                        "endColumn": 30,
                        "chain": [],
                        "more": 0
                    }
                ]
            })
        );
    }

    #[test]
    fn empty_diagnostic_list_prints_nothing_and_empty_json_array() {
        assert_eq!(render_terminal(&[]), "");
        let json: serde_json::Value = serde_json::from_str(&render_json(&[])).expect("valid json");
        assert_eq!(json, serde_json::json!({ "diagnostics": [] }));
    }

    /// The order of API reference → 20.3 Diagnostics, its row "What's printed": the project's
    /// diagnostics first, then each file's by path, a file's whole-file ones before the rest,
    /// then by line and column. Sorting drops nothing: copies of one mistake were merged before
    /// they were placed ([`crate::merge`]), into one that prints `and 1 more`. No row of the
    /// table is about the whole project yet, so `F015`'s text stands in for one: the renderer
    /// prints whatever place it's given.
    #[test]
    fn sorts_the_project_then_each_file_whole_then_by_line_and_column() {
        let project = PlacedDiagnostic::from_message(
            F015::Tokens { file: "tokens.lr" },
            CommandKind::Check,
            None,
            None,
            vec![],
            0,
        );
        let static_whole = PlacedDiagnostic::from_message(
            F019 {},
            CommandKind::Check,
            Some(FilePath::new("static/a.lr").unwrap()),
            None,
            vec![],
            0,
        );
        let static_line2 = PlacedDiagnostic::from_message(
            S022 {
                close: "-->",
                open: "<!--",
            },
            CommandKind::Check,
            Some(FilePath::new("static/a.lr").unwrap()),
            Some(JsonRange {
                line: 2,
                column: 1,
                end_line: 2,
                end_column: 4,
            }),
            vec![],
            1,
        );
        let b_line1 = PlacedDiagnostic::from_message(
            S004 {},
            CommandKind::Check,
            Some(FilePath::new("b.lr").unwrap()),
            Some(JsonRange {
                line: 1,
                column: 3,
                end_line: 1,
                end_column: 7,
            }),
            vec![],
            0,
        );

        let sorted = sort_placed(vec![
            static_line2.clone(),
            b_line1.clone(),
            static_whole.clone(),
            project.clone(),
        ]);
        assert_eq!(sorted, vec![project, b_line1, static_whole, static_line2]);

        let rendered = render_terminal(&sorted);
        assert_eq!(
            rendered,
            concat!(
                "error[F015]: Laros only reads `tokens.lr` in the top folder of your project.\n",
                "             - If it's the one with your colors, sizes and other tokens, move it there.\n",
                "             - If it's something else, give the file another name.\n",
                "error[S004]: This comment never ends, so the rest of the file is part of it (b.lr:1).\n",
                "             Add `-->` where the comment ends. If there's another comment inside it, each of the two\n",
                "             needs its own `-->`.\n",
                "error[F019]: Everyone could read the code in this file, because all of `static/` is public (static/a.lr).\n",
                "             - If it's part of your app, move it to another folder, for example to `lib/`.\n",
                "             - If visitors should be able to read it, give it another ending, for example `.txt`.\n",
                "error[S022]: This `-->` doesn't close anything (static/a.lr:2).\n",
                "               and 1 more\n",
                "             - If it's one too many, take it out.\n",
                "             - If the start is missing, add the `<!--` that it should close.\n",
                "4 errors\n",
                "Read more: laros explain F015\n",
            )
        );
    }

    #[test]
    fn renders_a_warning_with_its_count_and_a_summary_of_errors_and_warnings() {
        let mut warning =
            PlacedDiagnostic::from_message(H002 {}, CommandKind::Check, None, None, vec![], 6);
        warning.severity = SettledSeverity::Warning;
        assert_eq!(
            render_terminal(std::slice::from_ref(&warning)),
            concat!(
                "warning[H002]: This picture doesn't have an `alt`, the text for people who can't see it.\n",
                "                 and 6 more\n",
                "               - If the picture shows something, say what, for example: `alt=\"A red bicycle\"`.\n",
                "               - If it's only decoration, write `alt=\"\"`. Then screen readers skip it.\n",
                "1 warning\n",
                "Read more: laros explain H002\n",
            )
        );

        let mut count_in_text = warning;
        count_in_text.count_in_text = true;
        let e1 = PlacedDiagnostic::from_message(
            F015::Config {
                file: "app.config.lr",
            },
            CommandKind::Check,
            None,
            None,
            vec![],
            0,
        );
        assert_eq!(
            render_terminal(&[e1, count_in_text]),
            concat!(
                "error[F015]: Laros only reads `app.config.lr` in the top folder of your project.\n",
                "             - If it's the one with your settings, move it there.\n",
                "             - If it's something else, give the file another name.\n",
                "warning[H002]: This picture doesn't have an `alt`, the text for people who can't see it.\n",
                "               - If the picture shows something, say what, for example: `alt=\"A red bicycle\"`.\n",
                "               - If it's only decoration, write `alt=\"\"`. Then screen readers skip it.\n",
                "1 error, 1 warning\n",
                "Read more: laros explain F015\n",
            )
        );
    }

    /// The chain of Compiler → 12. Diagnostics, its first example (a `Pii<string>` passed into
    /// a package), as the terminal and `--json` print it: the message's line with its place,
    /// then one line per link, two spaces further in than the fix, the first (the body the chain
    /// starts in) bare and each after it behind `→ `, their notes lined up in one column three
    /// spaces past the longest, each line ending with its own `(path:line)` (From one diagnostic
    /// to the terminal, the editor and --json; API reference → 20.3, One message shape). The
    /// error of this example isn't found yet, so the diagnostic is built whole: the renderer
    /// prints whatever chain it's given.
    #[test]
    fn renders_chain_links_in_terminal_and_json() {
        let file = FilePath::new("orders/receipt.server.lr").unwrap();
        let link = |text: &str, note: &str, line: u32, column: u32| PlacedLink {
            text: String::from(text),
            note: String::from(note),
            file: file.clone(),
            line,
            column,
        };
        let diag = PlacedDiagnostic {
            code: Code::F010,
            severity: SettledSeverity::Error,
            lint: None,
            message: String::from(
                "resend.emails.send can't take o.email: it's a Pii, and the compiler can't follow it into a package",
            ),
            fix: String::from("Write o.email.reveal(\"…\") here, with the reason it leaves."),
            file: Some(file.clone()),
            range: Some(JsonRange {
                line: 20,
                column: 9,
                end_line: 20,
                end_column: 16,
            }),
            source_line: None,
            chain: vec![
                link("sendReceipt", "orders/receipt.server.lr", 18, 10),
                link("o.email", "Pii<string>", 20, 9),
                link(
                    "resend.emails.send",
                    "the npm package \"resend\", its field to:",
                    20,
                    5,
                ),
            ],
            more: 0,
            count_in_text: false,
        };

        let terminal = render_terminal(std::slice::from_ref(&diag));
        assert_eq!(
            terminal,
            concat!(
                "error[F010]: resend.emails.send can't take o.email: it's a Pii, and the compiler can't follow it into a package (orders/receipt.server.lr:20).\n",
                "               sendReceipt              orders/receipt.server.lr (orders/receipt.server.lr:18)\n",
                "                 → o.email              Pii<string> (orders/receipt.server.lr:20)\n",
                "                 → resend.emails.send   the npm package \"resend\", its field to: (orders/receipt.server.lr:20)\n",
                "             Write o.email.reveal(\"…\") here, with the reason it leaves.\n",
                "1 error\n",
                "Read more: laros explain F010\n",
            )
        );

        let json: serde_json::Value =
            serde_json::from_str(&render_json(&[diag])).expect("valid json");
        let link_json = |text: &str, note: &str, line: u32, column: u32| {
            serde_json::json!({
                "text": text,
                "note": note,
                "file": "orders/receipt.server.lr",
                "line": line,
                "column": column
            })
        };
        assert_eq!(
            json,
            serde_json::json!({
                "diagnostics": [{
                    "code": "F010",
                    "severity": "error",
                    "lint": null,
                    "message": "resend.emails.send can't take o.email: it's a Pii, and the compiler can't follow it into a package",
                    "fix": "Write o.email.reveal(\"…\") here, with the reason it leaves.",
                    "file": "orders/receipt.server.lr",
                    "line": 20,
                    "column": 9,
                    "endLine": 20,
                    "endColumn": 16,
                    "chain": [
                        link_json("sendReceipt", "orders/receipt.server.lr", 18, 10),
                        link_json("o.email", "Pii<string>", 20, 9),
                        link_json(
                            "resend.emails.send",
                            "the npm package \"resend\", its field to:",
                            20,
                            5
                        )
                    ],
                    "more": 0
                }]
            })
        );
    }
}
