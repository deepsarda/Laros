//! Workspace maintenance tasks (`cargo xtask <command>`).
//!
//! Subcommands:
//! - `doc-examples [--stats]` — Count the Laros examples of `docs/design.md` (their parse check is the
//!   `doc_examples` test of `laros-syntax`).
//! - `dom-types <lib.dom.d.ts>` — Make the types of the browser that the checker reads out of TypeScript's.
//! - `features [--check]` — Check that naming fewer crates gives no outside library other features.
//! - `codegen [--check]` — Validate/generate typed AST views from `crates/laros-syntax/laros.ungram`.
//! - `toc [--check | --write]` — Verify or regenerate `.agents/skills/laros-spec-lookup/references/toc.md`.
//! - `citations [--check]` — Reject citations of `docs/design.md` by line number, or of a section
//!   it doesn't hold, under `crates/` and in `AGENTS.md` and `README.md`.

mod citations;
mod codegen;
mod doc_examples;
mod dom_types;
mod features;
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
        Some("dom-types") => dom_types::run(&root, &args[1..]),
        Some("features") => features::run(&root, &args[1..]),
        Some("toc") => toc::run(&root, &args[1..]),
        Some("citations") => citations::run(&root, &args[1..]),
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
  doc-examples [--stats]             Count the Laros examples of docs/design.md
  dom-types <lib.dom.d.ts>           Make the types of the browser out of TypeScript's
  features [--check]                 Check that every selection of crates builds the outside
                                     libraries with the same features
  codegen [--check]                  Parse laros.ungram and generate/verify typed AST views
  toc [--check | --write]            Check or regenerate the indexed design-doc TOC
  citations [--check]                Reject citations of docs/design.md by line number, or of a
                                     section it doesn't hold"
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
