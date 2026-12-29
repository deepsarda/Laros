//! Checks that a cargo command shares its build with every other one, whichever crates it names.
//!
//! Cargo picks an outside library's features by the named crates, and builds everything above the
//! library again where they differ. `crates/laros-workspace-features` keeps them the same.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

/// The platforms the features are compared on. GitHub builds on both.
const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"];

/// What a command builds: with the tests, and without them.
const EDGES: [&str; 2] = ["normal,build,dev", "normal,build"];

/// Each outside library with the sets of features it's built with.
type Features = BTreeMap<String, BTreeSet<String>>;

pub(crate) fn run(workspace_root: &Path, args: &[String]) -> Result<(), String> {
    match args {
        [] => {}
        [flag] if flag == "--check" => {}
        [flag] if flag == "--help" || flag == "-h" => {
            println!("USAGE: cargo xtask features [--check]");
            return Ok(());
        }
        _ => {
            return Err(format!(
                "invalid arguments `{}` for `features`",
                args.join(" ")
            ));
        }
    }

    let crates = crate_names(workspace_root)?;
    let mut differences = BTreeMap::new();
    for target in TARGETS {
        let all = features(workspace_root, &["--workspace"], target, EDGES[0], &crates)?;
        for name in &crates {
            for edges in EDGES {
                let one = features(workspace_root, &["-p", name], target, edges, &crates)?;
                for (library, sets) in one {
                    let wanted = all.get(&library).cloned().unwrap_or_default();
                    if sets != wanted {
                        differences.entry(library).or_insert_with(|| {
                            format!(
                                "with `-p {name}` on {target}: {}\n    with `--workspace`: {}",
                                list(&sets),
                                list(&wanted)
                            )
                        });
                    }
                }
            }
        }
    }

    if differences.is_empty() {
        println!(
            "features: every crate gives the outside libraries the features of `--workspace`."
        );
        return Ok(());
    }
    let report: Vec<String> = differences
        .iter()
        .map(|(library, difference)| format!("`{library}`\n    {difference}"))
        .collect();
    Err(format!(
        "these libraries get other features by which crates a command names, so it builds again what \
         another one built. Add them to `crates/laros-workspace-features/Cargo.toml`:\n  {}",
        report.join("\n  ")
    ))
}

fn list(sets: &BTreeSet<String>) -> String {
    let sets: Vec<String> = sets.iter().map(|set| format!("[{set}]")).collect();
    sets.join(" and ")
}

/// The folders of `crates/`, which are named as their crates are.
fn crate_names(workspace_root: &Path) -> Result<BTreeSet<String>, String> {
    let dir = workspace_root.join("crates");
    let failed = |e| format!("failed to list `{}`: {e}", dir.display());
    fs::read_dir(&dir)
        .map_err(failed)?
        .map(|entry| {
            Ok(entry
                .map_err(failed)?
                .file_name()
                .to_string_lossy()
                .into_owned())
        })
        .collect()
}

/// What `cargo tree` says for the crates that `selection` names.
fn features(
    workspace_root: &Path,
    selection: &[&str],
    target: &str,
    edges: &str,
    ours: &BTreeSet<String>,
) -> Result<Features, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(workspace_root)
        .args([
            "tree", "--locked", "--color", "never", "--prefix", "none", "--format", "{p}|{f}",
        ])
        .args(["--target", target, "--edges", edges])
        .args(selection)
        .output()
        .map_err(|e| format!("failed to start `cargo tree`: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`cargo tree` failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let mut features = Features::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        // `memchr v2.8.4|alloc,std (*)`, where `(*)` marks a library that was listed before.
        let Some((package, set)) = line.trim_end_matches(" (*)").split_once('|') else {
            continue;
        };
        let mut words = package.split(' ');
        let (Some(name), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        if !ours.contains(name) {
            features
                .entry(format!("{name} {version}"))
                .or_default()
                .insert(set.to_owned());
        }
    }
    Ok(features)
}
