//! Deterministic project directory walk feeding a [`LarosDb`].

use std::fs;
use std::path::Path;

use laros_base::FilePath;
use laros_db::LarosDb;

const EXCLUDED_DIRS: &[&str] = &["node_modules", ".git", ".output", ".vercel"];

/// Walks `root` deterministically and loads every included file's raw bytes into `db`.
///
/// Excludes `node_modules/`, `.git/`, `.output/`, `.vercel/`, and `.laros/` except
/// `.laros/npm/*.json`. Raw bytes are passed to [`LarosDb::set_file_bytes`] so non-UTF-8 `.lr`
/// files are decoded with `S001` instead of failing or panicking.
pub(crate) fn load_project(root: &Path, db: &mut LarosDb) -> Result<(), String> {
    if !root.exists() {
        return Err(format!("path does not exist: {}", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("path is not a directory: {}", root.display()));
    }
    walk_dir(root, root, db)
}

fn walk_dir(root: &Path, dir: &Path, db: &mut LarosDb) -> Result<(), String> {
    let mut entries = fs::read_dir(dir)
        .map_err(|err| format!("could not read directory `{}`: {err}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("could not read entry in `{}`: {err}", dir.display()))?;

    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        let file_type = entry
            .file_type()
            .map_err(|err| format!("could not inspect `{}`: {err}", path.display()))?;

        if file_type.is_dir() {
            if name == ".laros" {
                if dir == root {
                    walk_laros_npm(root, &path.join("npm"), db)?;
                }
                continue;
            }
            if EXCLUDED_DIRS.contains(&name.as_ref()) {
                continue;
            }
            walk_dir(root, &path, db)?;
        } else if file_type.is_file() {
            load_file(root, &path, db)?;
        }
    }

    Ok(())
}

/// Loads only the `.json` files of `<root>/.laros/npm/` and of its folders, one for each scope:
/// `.laros/npm/@stripe/stripe-js.json`.
fn walk_laros_npm(root: &Path, npm_dir: &Path, db: &mut LarosDb) -> Result<(), String> {
    if !npm_dir.is_dir() {
        return Ok(());
    }
    let mut entries = fs::read_dir(npm_dir)
        .map_err(|err| format!("could not read directory `{}`: {err}", npm_dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("could not read entry in `{}`: {err}", npm_dir.display()))?;

    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|err| format!("could not inspect `{}`: {err}", path.display()))?;
        if file_type.is_dir() && entry.file_name().to_string_lossy().starts_with('@') {
            walk_laros_npm(root, &path, db)?;
        } else if file_type.is_file() && path.extension().and_then(|e| e.to_str()) == Some("json") {
            load_file(root, &path, db)?;
        }
    }

    Ok(())
}

fn load_file(root: &Path, path: &Path, db: &mut LarosDb) -> Result<(), String> {
    let rel = path
        .strip_prefix(root)
        .map_err(|err| format!("could not make `{}` relative: {err}", path.display()))?;
    let rel_str = rel
        .to_str()
        .ok_or_else(|| format!("file path is not valid UTF-8: {}", rel.display()))?;
    let file_path =
        FilePath::new(rel_str).map_err(|err| format!("invalid project path `{rel_str}`: {err}"))?;
    let bytes =
        fs::read(path).map_err(|err| format!("could not read `{}`: {err}", path.display()))?;
    db.set_file_bytes(file_path, &bytes);
    Ok(())
}
