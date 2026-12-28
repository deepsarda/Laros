//! The `laros` command-line interface (Phase 2 minimal surface: `check` and `explain`).

mod args;
mod check;
mod explain;
mod walk;

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use args::{Command, parse_args};
use laros_db::LarosDb;

/// Walks `root` deterministically and returns a [`LarosDb`] populated with every included file.
///
/// Excludes `node_modules/`, `.git/`, `.output/`, `.vercel/`, and `.laros/` except
/// `.laros/npm/*.json`. Raw bytes are decoded via [`LarosDb::set_file_bytes`] so non-UTF-8 `.lr`
/// files report `S001`.
pub fn load_project(root: &Path) -> Result<LarosDb, String> {
    let mut db = LarosDb::new();
    walk::load_project(root, &mut db)?;
    Ok(db)
}

/// Runs the CLI with command-line arguments (excluding the program name), writing stdout/stderr
/// to the given streams and returning the process exit code.
pub fn run_with_io(
    args: impl IntoIterator<Item = OsString>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> ExitCode {
    let command = match parse_args(args) {
        Ok(cmd) => cmd,
        Err(msg) => {
            let _ = writeln!(stderr, "error: {msg}");
            return ExitCode::from(2);
        }
    };

    match command {
        Command::Check { path, json } => check::run(&path, json, stdout, stderr),
        Command::Explain { target, json } => explain::run(&target, json, stdout, stderr),
        Command::Help => {
            let _ = write!(stdout, "{}", args::USAGE);
            ExitCode::SUCCESS
        }
    }
}

/// Runs the CLI against standard output and standard error.
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_with_io(args, &mut stdout, &mut stderr)
}
