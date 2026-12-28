//! Strict, dependency-free CLI argument parsing for `laros check` and `laros explain`.

use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) const USAGE: &str = "\
Usage:
  laros check [path] [--json]
  laros explain <target> [--json]
  laros help
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    Check { path: PathBuf, json: bool },
    Explain { target: String, json: bool },
    Help,
}

pub(crate) fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut iter = args.into_iter();
    let Some(first) = iter.next() else {
        return Err(format!("missing command\n{USAGE}"));
    };
    let first_str = first.to_string_lossy();
    match first_str.as_ref() {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "check" => parse_check(iter),
        "explain" => parse_explain(iter),
        other => Err(format!("unknown command `{other}`\n{USAGE}")),
    }
}

fn parse_check(args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut path: Option<PathBuf> = None;
    let mut json = false;

    for arg in args {
        if arg == "--json" {
            json = true;
        } else if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        } else if let Some(text) = arg.to_str()
            && text.starts_with('-')
        {
            return Err(format!("unknown flag `{text}` for `laros check`"));
        } else if path.is_none() {
            path = Some(PathBuf::from(arg));
        } else {
            return Err(format!(
                "unexpected argument `{}` for `laros check`",
                arg.to_string_lossy()
            ));
        }
    }

    Ok(Command::Check {
        path: path.unwrap_or_else(|| PathBuf::from(".")),
        json,
    })
}

fn parse_explain(args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut target: Option<String> = None;
    let mut json = false;

    for arg in args {
        if arg == "--json" {
            json = true;
        } else if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        } else if let Some(text) = arg.to_str()
            && text.starts_with('-')
        {
            return Err(format!("unknown flag `{text}` for `laros explain`"));
        } else if target.is_none() {
            let text = arg
                .into_string()
                .map_err(|_| String::from("target must be valid UTF-8"))?;
            target = Some(text);
        } else {
            return Err(format!(
                "unexpected argument `{}` for `laros explain`",
                arg.to_string_lossy()
            ));
        }
    }

    let Some(target) = target else {
        return Err(String::from("missing target for `laros explain <target>`"));
    };

    Ok(Command::Explain { target, json })
}
