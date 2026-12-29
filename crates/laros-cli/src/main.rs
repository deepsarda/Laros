//! Entry point for the `laros` binary.

use std::process::ExitCode;

fn main() -> ExitCode {
    laros_cli::run(std::env::args_os().skip(1))
}
