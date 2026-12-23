//! Counts the Laros examples of `docs/design.md` (`cargo xtask doc-examples [--stats]`), as
//! `laros-docs` reads them.
//!
//! Whether each one parses as the document marks it is a test of `laros-syntax`, not a task
//! here (`cargo test -p laros-syntax --test doc_examples`): `xtask` generates part of
//! `laros-syntax`, so it must build when `laros-syntax` doesn't. That test counts the marks too,
//! since they're comments of the parsed examples.

use std::path::Path;

use laros_docs::{DESIGN_DOC_PATH, DocExample, Entry, ExtractionResult, choose_entry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Stats,
    Help,
}

fn parse_args(args: &[String]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Stats),
        [flag] if flag == "--stats" => Ok(Mode::Stats),
        [flag] if flag == "--help" || flag == "-h" => Ok(Mode::Help),
        _ => Err(format!(
            "invalid arguments `{}` for `doc-examples` (expected `--stats`; \
             `cargo test -p laros-syntax --test doc_examples` checks that the examples parse)",
            args.join(" ")
        )),
    }
}

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    if parse_args(args)? == Mode::Help {
        println!("USAGE: cargo xtask doc-examples [--stats]");
        return Ok(());
    }
    print_stats(&laros_docs::design_doc_examples(workspace_root)?);
    Ok(())
}

fn print_stats(result: &ExtractionResult) {
    let count =
        |holds: fn(&DocExample) -> bool| result.examples.iter().filter(|ex| holds(ex)).count();

    println!("Design document: {DESIGN_DOC_PATH}");
    println!("  Laros examples extracted:  {}", result.examples.len());
    println!(
        "    with message fences:     {}",
        count(|ex| ex.expected_messages.is_some())
    );
    println!("    excerpts:                {}", count(|ex| ex.is_excerpt));
    println!(
        "    of later features:       {}",
        count(DocExample::is_later)
    );
    for entry in Entry::ALL {
        let count = result
            .examples
            .iter()
            .filter(|ex| choose_entry(&ex.code) == entry)
            .count();
        println!("    {:<24} {count}", format!("{} entry:", entry.name()));
    }
    println!("  Tagged fences skipped:     {}", result.tagged_fences);
    println!(
        "  Message fences (paired):   {}",
        result.paired_message_fences
    );
    println!(
        "  Message fences (isolated): {}",
        result.standalone_message_fences
    );
    println!("  Non-Laros untagged skips:  {}", result.skipped_non_laros);
    println!("  Empty untagged skips:      {}", result.skipped_empty);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_cli_arguments() {
        assert_eq!(parse_args(&[]), Ok(Mode::Stats));
        assert_eq!(parse_args(&[String::from("--stats")]), Ok(Mode::Stats));
        assert_eq!(parse_args(&[String::from("--help")]), Ok(Mode::Help));
        assert_eq!(parse_args(&[String::from("-h")]), Ok(Mode::Help));
        for args in [&["--stats", "--extra"][..], &["--check"]] {
            let args: Vec<String> = args.iter().map(|arg| String::from(*arg)).collect();
            assert_eq!(
                parse_args(&args),
                Err(format!(
                    "invalid arguments `{}` for `doc-examples` (expected `--stats`; \
                     `cargo test -p laros-syntax --test doc_examples` checks that the examples parse)",
                    args.join(" ")
                ))
            );
        }
    }
}
