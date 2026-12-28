//! `laros explain <target> [--json]`.

use std::io::Write;
use std::process::ExitCode;

use laros_diagnostics::words::explain;
use laros_hir::explain_setting;

pub(crate) fn run(
    target: &str,
    json: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> ExitCode {
    let Some(text) = explain(target, explain_setting) else {
        let _ = writeln!(
            stderr,
            "error: nothing explains `{target}` (expected a diagnostic code, lint name, foreign word, or config setting)"
        );
        return ExitCode::from(1);
    };

    if json {
        let payload = serde_json::json!({
            "target": target,
            "text": text,
        });
        let rendered = serde_json::to_string_pretty(&payload)
            .expect("explain JSON serialization is infallible");
        let _ = writeln!(stdout, "{rendered}");
    } else {
        let _ = writeln!(stdout, "{text}");
    }

    ExitCode::SUCCESS
}
