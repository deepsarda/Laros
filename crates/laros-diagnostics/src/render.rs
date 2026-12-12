//! Sorting, merging, template formatting, `miette` terminal rendering, and
//! `--json` serialization for Laros diagnostics.

use std::collections::BTreeMap;
use std::fmt;

use laros_base::FilePath;
use miette::{Diagnostic as MietteDiagnostic, ReportHandler};
use serde::Serialize;

use crate::{Arg, Code, CommandKind, JsonRange, SettledSeverity};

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
    pub fix: String,
    pub file: Option<FilePath>,
    pub range: Option<JsonRange>,
    pub chain: Vec<PlacedLink>,
    pub more: u32,
    pub count_in_text: bool,
}

impl PlacedDiagnostic {
    /// Builds a [`PlacedDiagnostic`] by formatting the code row's `text` and `fix`
    /// templates against `args` and settling severity for `command`.
    #[must_use]
    pub fn from_code(
        code: Code,
        command: CommandKind,
        args: &[Arg],
        file: Option<FilePath>,
        range: Option<JsonRange>,
        chain: Vec<PlacedLink>,
        more: u32,
    ) -> Self {
        let row = code.row();
        Self {
            code,
            severity: row.severity.settle(command),
            lint: row.lint,
            message: render_text(row.text, args),
            fix: render_text(row.fix, args),
            file,
            range,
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

/// Substitutes `{0}`, `{1}`, ... placeholders in a code row template with `args`.
///
/// Escaped braces `{{` and `}}` render as literal `{` and `}`.
#[must_use]
pub fn render_text(template: &str, args: &[Arg]) -> String {
    let mut out = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'{' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                out.push('{');
                i += 2;
                continue;
            }
            if let Some(close_rel) = template[i + 1..].find('}') {
                let inner = &template[i + 1..i + 1 + close_rel];
                if !inner.is_empty()
                    && inner.bytes().all(|b| b.is_ascii_digit())
                    && let Ok(idx) = inner.parse::<usize>()
                    && let Some(arg) = args.get(idx)
                {
                    out.push_str(&arg.format_value());
                    i += close_rel + 2;
                    continue;
                }
            }
        } else if bytes[i] == b'}' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
            out.push('}');
            i += 2;
            continue;
        }

        let ch = template[i..].chars().next().expect("valid UTF-8");
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

/// Deterministically merges duplicate diagnostics and sorts them in Laros's
/// canonical order:
/// 1. Project diagnostics first (`file == None`)
/// 2. Per file, ordered lexicographically by `FilePath`
/// 3. Whole-file diagnostics (`range == None`) before line-anchored diagnostics
/// 4. By 1-based `(line, column)`, then `code`, then `message`
#[must_use]
pub fn merge_and_sort(mut diagnostics: Vec<PlacedDiagnostic>) -> Vec<PlacedDiagnostic> {
    diagnostics.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));

    let mut deduped: BTreeMap<
        (Option<FilePath>, Option<JsonRange>, Code, String),
        PlacedDiagnostic,
    > = BTreeMap::new();

    for diag in diagnostics {
        let key = (
            diag.file.clone(),
            diag.range,
            diag.code,
            diag.message.clone(),
        );
        match deduped.get_mut(&key) {
            Some(existing) => {
                existing.more = existing.more.saturating_add(1).saturating_add(diag.more);
            }
            None => {
                deduped.insert(key, diag);
            }
        }
    }

    let mut out: Vec<PlacedDiagnostic> = deduped.into_values().collect();
    out.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    out
}

/// Internal `miette::Diagnostic` adapter rendered by [`LarosReportHandler`].
#[derive(Debug)]
struct LarosMietteReport<'a> {
    diag: &'a PlacedDiagnostic,
}

impl fmt::Display for LarosMietteReport<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.diag.message)
    }
}

impl std::error::Error for LarosMietteReport<'_> {}

impl MietteDiagnostic for LarosMietteReport<'_> {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(self.diag.code.as_str()))
    }

    fn severity(&self) -> Option<miette::Severity> {
        Some(match self.diag.severity {
            SettledSeverity::Error => miette::Severity::Error,
            SettledSeverity::Warning => miette::Severity::Warning,
        })
    }

    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(self.diag.fix.as_str()))
    }
}

/// Laros's own `miette::ReportHandler` implementing the single-shape terminal
/// format from `docs/design.md` (no source snippets, aligned fix & chain lines).
#[derive(Debug, Default)]
struct LarosReportHandler;

impl ReportHandler for LarosReportHandler {
    fn debug(&self, diagnostic: &dyn MietteDiagnostic, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sev = match diagnostic.severity() {
            Some(miette::Severity::Warning) => "warning",
            Some(miette::Severity::Advice) => "advice",
            Some(miette::Severity::Error) | None => "error",
        };
        let code = diagnostic
            .code()
            .map(|c| format!("[{c}]"))
            .unwrap_or_default();
        let prefix = format!("{sev}{code}: ");
        writeln!(f, "{prefix}{diagnostic}.")?;
        if let Some(help) = diagnostic.help() {
            let indent = " ".repeat(prefix.len());
            writeln!(f, "{indent}{help}")?;
        }
        Ok(())
    }
}

fn format_one_terminal(diag: &PlacedDiagnostic) -> String {
    let report = LarosMietteReport { diag };
    let handler = LarosReportHandler;
    struct Adapter<'a>(&'a LarosReportHandler, &'a LarosMietteReport<'a>);
    impl fmt::Display for Adapter<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.0.debug(self.1, f)
        }
    }
    let _ = &Adapter(&handler, &report);

    let prefix = format!("{}[{}]: ", diag.severity.as_str(), diag.code.as_str());
    let indent = " ".repeat(prefix.len());
    let place = match (&diag.file, diag.range) {
        (Some(file), Some(range)) => format!(" ({file}:{})", range.line),
        (Some(file), None) => format!(" ({file})"),
        (None, _) => String::new(),
    };

    let mut out = String::new();
    out.push_str(&format!("{prefix}{}{place}.\n", diag.message));
    for link in &diag.chain {
        out.push_str(&format!(
            "{indent}  → {}  {} ({}:{})\n",
            link.text, link.note, link.file, link.line
        ));
    }
    if diag.more > 0 && !diag.count_in_text {
        out.push_str(&format!("{indent}  and {} more\n", diag.more));
    }
    out.push_str(&format!("{indent}{}\n", diag.fix));
    out
}

/// Renders a list of placed diagnostics to Laros's canonical terminal format.
///
/// Returns an empty string when `diagnostics` is empty (`docs/design.md:20269`).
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
    out.push_str(&summary);
    out.push('\n');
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
    use laros_base::Name;

    use super::*;

    #[test]
    fn renders_h002_terminal_and_json_matching_design_doc_exactly() {
        let diag = PlacedDiagnostic::from_code(
            Code::H002,
            CommandKind::Check,
            &[],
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
                "error[H002]: this <img> has no alt (product/page.lr:12).\n",
                "             Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.\n",
                "1 error\n",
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
                        "message": "this <img> has no alt",
                        "fix": "Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.",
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

    #[test]
    fn merges_duplicates_and_sorts_project_then_file_whole_then_line_col() {
        let project = PlacedDiagnostic::from_code(
            Code::F001,
            CommandKind::Check,
            &[
                Arg::Text("project issue".into()),
                Arg::Text("fix it".into()),
            ],
            None,
            None,
            vec![],
            0,
        );
        let file_a_whole = PlacedDiagnostic::from_code(
            Code::F001,
            CommandKind::Check,
            &[
                Arg::Text("wrong folder".into()),
                Arg::Text("move it".into()),
            ],
            Some(FilePath::new("a.lr").unwrap()),
            None,
            vec![],
            0,
        );
        let file_a_line2 = PlacedDiagnostic::from_code(
            Code::S005,
            CommandKind::Check,
            &[],
            Some(FilePath::new("a.lr").unwrap()),
            Some(JsonRange {
                line: 2,
                column: 1,
                end_line: 2,
                end_column: 4,
            }),
            vec![],
            0,
        );
        let file_b_line1 = PlacedDiagnostic::from_code(
            Code::S004,
            CommandKind::Check,
            &[],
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

        let sorted = merge_and_sort(vec![
            file_b_line1.clone(),
            file_a_line2.clone(),
            file_a_line2.clone(),
            file_a_whole.clone(),
            project.clone(),
        ]);

        assert_eq!(sorted.len(), 4);
        assert_eq!(sorted[0].file, None);
        assert_eq!(sorted[1].file.as_ref().map(FilePath::as_str), Some("a.lr"));
        assert_eq!(sorted[1].range, None);
        assert_eq!(sorted[2].file.as_ref().map(FilePath::as_str), Some("a.lr"));
        assert_eq!(sorted[2].range.unwrap().line, 2);
        assert_eq!(sorted[2].more, 1);
        assert_eq!(sorted[3].file.as_ref().map(FilePath::as_str), Some("b.lr"));

        let rendered = render_terminal(&sorted);
        assert_eq!(
            rendered,
            concat!(
                "error[F001]: project issue.\n",
                "             fix it\n",
                "error[F001]: wrong folder (a.lr).\n",
                "             move it\n",
                "error[S005]: --> ends a comment, and no comment is open here (a.lr:2).\n",
                "               and 1 more\n",
                "             Remove it, or add the <!-- it was meant to close.\n",
                "error[S004]: this <!-- is never closed, so the comment runs to the end of the file (b.lr:1).\n",
                "             Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.\n",
                "4 errors\n",
            )
        );
    }

    #[test]
    fn template_substitutes_args_and_handles_escaped_braces_and_edge_cases() {
        let s = render_text(
            "`{0}` is {1} and braces {{stay}} literally; {99} {abc} {0",
            &[Arg::Name(Name::new("count")), Arg::Count(3)],
        );
        assert_eq!(s, "`count` is 3 and braces {stay} literally; {99} {abc} {0");
    }

    #[test]
    fn renders_warnings_mixed_summary_count_in_text_and_preexisting_more() {
        let mut w1 =
            PlacedDiagnostic::from_code(Code::H002, CommandKind::Check, &[], None, None, vec![], 2);
        w1.severity = SettledSeverity::Warning;
        let mut w2 = w1.clone();
        w2.more = 3;
        let merged = merge_and_sort(vec![w1, w2]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].more, 6);
        assert_eq!(
            render_terminal(&merged),
            concat!(
                "warning[H002]: this <img> has no alt.\n",
                "                 and 6 more\n",
                "               Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.\n",
                "1 warning\n",
            )
        );

        let mut count_in_text = merged[0].clone();
        count_in_text.count_in_text = true;
        let e1 = PlacedDiagnostic::from_code(
            Code::F001,
            CommandKind::Check,
            &[Arg::Text("bad".into()), Arg::Text("fix".into())],
            None,
            None,
            vec![],
            0,
        );
        assert_eq!(
            render_terminal(&[e1, count_in_text]),
            concat!(
                "error[F001]: bad.\n",
                "             fix\n",
                "warning[H002]: this <img> has no alt.\n",
                "               Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.\n",
                "1 error, 1 warning\n",
            )
        );
    }

    #[test]
    fn renders_chain_links_in_terminal_and_json() {
        let diag = PlacedDiagnostic::from_code(
            Code::F006,
            CommandKind::Check,
            &[Arg::Name(Name::new("toggle"))],
            Some(FilePath::new("basket.component.lr").unwrap()),
            Some(JsonRange {
                line: 4,
                column: 32,
                end_line: 4,
                end_column: 38,
            }),
            vec![PlacedLink {
                text: String::from("toggle"),
                note: String::from("declared here"),
                file: FilePath::new("basket.component.lr").unwrap(),
                line: 5,
                column: 17,
            }],
            0,
        );

        let terminal = render_terminal(std::slice::from_ref(&diag));
        assert_eq!(
            terminal,
            concat!(
                "error[F006]: `toggle` isn't declared yet (basket.component.lr:4).\n",
                "               → toggle  declared here (basket.component.lr:5)\n",
                "             Move the declaration of `toggle` above this use.\n",
                "1 error\n",
            )
        );

        let json: serde_json::Value =
            serde_json::from_str(&render_json(&[diag])).expect("valid json");
        assert_eq!(
            json,
            serde_json::json!({
                "diagnostics": [{
                    "code": "F006",
                    "severity": "error",
                    "lint": null,
                    "message": "`toggle` isn't declared yet",
                    "fix": "Move the declaration of `toggle` above this use.",
                    "file": "basket.component.lr",
                    "line": 4,
                    "column": 32,
                    "endLine": 4,
                    "endColumn": 38,
                    "chain": [{
                        "text": "toggle",
                        "note": "declared here",
                        "file": "basket.component.lr",
                        "line": 5,
                        "column": 17
                    }],
                    "more": 0
                }]
            })
        );
    }
}
