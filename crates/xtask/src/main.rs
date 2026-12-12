//! Workspace maintenance tasks (`cargo xtask <command>`).
//!
//! Subcommands:
//! - `doc-examples [--stats | --check]` — Extract and validate Laros examples from `docs/design.md`.
//! - `codegen [--check]` — Validate/generate typed AST views from `crates/laros-syntax/laros.ungram`.
//! - `toc [--check | --write]` — Verify or regenerate `.agents/skills/laros-spec-lookup/references/toc.md`.

mod codegen;
mod doc_examples;
mod markdown;
mod toc;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xtask error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = workspace_root()?;

    match args.first().map(String::as_str) {
        Some("doc-examples") => doc_examples::run(&root, &args[1..]),
        Some("codegen") => codegen::run(&root, &args[1..]),
        Some("toc") => toc::run(&root, &args[1..]),
        Some("--help" | "-h") | None => {
            print_help();
            Ok(())
        }
        Some(other) => {
            print_help();
            Err(format!("unknown xtask subcommand `{other}`"))
        }
    }
}

fn print_help() {
    println!(
        "\
Laros xtask — workspace automation

USAGE:
  cargo xtask <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  doc-examples [--stats | --check]   Extract and validate Laros examples from docs/design.md
  codegen [--check]                  Parse laros.ungram and generate/verify typed AST views
  toc [--check | --write]            Check or regenerate the indexed design-doc TOC"
    );
}

fn workspace_root() -> Result<PathBuf, String> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            format!(
                "could not resolve workspace root from CARGO_MANIFEST_DIR `{}`",
                manifest_dir.display()
            )
        })
}
