//! `laros check [path] [--json]`.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, SettledSeverity, render_json, render_terminal};

use crate::walk::load_project;

pub(crate) fn run(
    path: &Path,
    json: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> ExitCode {
    let mut db = LarosDb::new();
    if let Err(msg) = load_project(path, &mut db) {
        let _ = writeln!(stderr, "error: {msg}");
        return ExitCode::from(1);
    }

    let placed = placed_diagnostics(&db, CommandKind::Check);
    let has_errors = placed
        .iter()
        .any(|diag| diag.severity == SettledSeverity::Error);

    if json {
        let rendered = render_json(&placed);
        let _ = writeln!(stdout, "{rendered}");
    } else {
        let rendered = render_terminal(&placed);
        if !rendered.is_empty() {
            let _ = write!(stdout, "{rendered}");
        }
    }

    if has_errors {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
