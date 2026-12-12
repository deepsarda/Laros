//! Local import path parsing, exact-case matching, case-mismatch rewriting, and missing-file suggestions.

use laros_base::FilePath;
use laros_diagnostics::nearest_name;

use super::AssetKind;

pub(super) fn is_local_path(raw: &str) -> bool {
    raw.starts_with("./") || raw.starts_with("../") || raw.starts_with("~/")
}

pub(super) fn extension_of(raw: &str) -> Option<&str> {
    let last = raw.rsplit('/').next()?;
    let (_, ext) = last.rsplit_once('.')?;
    // Ignore Laros kind endings like `.server`, `.component`, `.store`, `.client`, `.worker`, `.content`, `.test`.
    if matches!(
        ext.to_ascii_lowercase().as_str(),
        "server" | "client" | "worker" | "component" | "store" | "content" | "test"
    ) {
        return None;
    }
    Some(ext)
}

pub(super) fn classify_asset_extension(ext: &str) -> Option<AssetKind> {
    match ext.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "avif" | "gif" => Some(AssetKind::Image),
        "svg" => Some(AssetKind::Svg),
        "mp4" | "webm" | "mp3" | "wav" | "ogg" | "pdf" | "wasm" => Some(AssetKind::MediaOrBinary),
        _ => None,
    }
}

pub(super) enum LocalLookup {
    Exact(FilePath),
    WrongCase(FilePath),
    Missing(Option<FilePath>, Vec<FilePath>),
}

pub(super) fn resolve_local_candidate(
    importer: &FilePath,
    candidate_raw: &str,
    exists_exact: &mut impl FnMut(&FilePath) -> bool,
    all_paths: &mut impl FnMut() -> Vec<FilePath>,
) -> LocalLookup {
    let target = if let Some(rest) = candidate_raw.strip_prefix("~/") {
        FilePath::new(rest).ok()
    } else {
        importer.resolve_relative(candidate_raw).ok()
    };

    let Some(expected) = target else {
        return LocalLookup::Missing(None, Vec::new());
    };

    // Pass 1: exact-case match on every OS (`docs/design.md:28688`).
    if exists_exact(&expected) {
        return LocalLookup::Exact(expected);
    }

    // Pass 2: case-insensitive fallback -> emit F003 with the real spelling.
    let paths = all_paths();
    let ci_matches: Vec<&FilePath> = paths
        .iter()
        .filter(|p| p.eq_ignore_case(&expected))
        .collect();
    if ci_matches.len() == 1 {
        return LocalLookup::WrongCase(ci_matches[0].clone());
    }

    LocalLookup::Missing(Some(expected), paths)
}

pub(super) fn rewrite_import_path_with_real_case(
    importer: &FilePath,
    raw_path: &str,
    real_file: &FilePath,
    strip_lr: bool,
) -> String {
    let real_str = if strip_lr {
        real_file
            .as_str()
            .strip_suffix(".lr")
            .unwrap_or(real_file.as_str())
    } else {
        real_file.as_str()
    };

    if raw_path.starts_with("~/") {
        return format!("~/{real_str}");
    }

    // Compute exact relative path from `importer`'s parent directory to `real_str`.
    let importer_dir: Vec<&str> = importer
        .as_str()
        .rsplit_once('/')
        .map(|(d, _)| d.split('/').collect())
        .unwrap_or_default();
    let real_segs: Vec<&str> = real_str.split('/').collect();

    let mut common = 0usize;
    while common < importer_dir.len()
        && common < real_segs.len().saturating_sub(1)
        && importer_dir[common] == real_segs[common]
    {
        common += 1;
    }

    let up_count = importer_dir.len() - common;
    let mut parts: Vec<&str> = Vec::new();
    if up_count == 0 {
        parts.push(".");
    } else {
        parts.extend(std::iter::repeat_n("..", up_count));
    }
    parts.extend_from_slice(&real_segs[common..]);
    parts.join("/")
}

pub(super) fn suggest_missing_file_fix(
    expected: Option<&FilePath>,
    file_list: &[FilePath],
) -> String {
    if let Some(exp) = expected {
        let exp_dir = exp.parent();
        let exp_name = exp.file_name();
        let siblings: Vec<&str> = file_list
            .iter()
            .filter(|p| p.parent() == exp_dir)
            .map(FilePath::file_name)
            .collect();
        if let Some(nearest) = nearest_name(exp_name, siblings.iter().copied()) {
            return format!(
                "Check the path: there is no `{}`. Did you mean `{nearest}`?",
                exp.as_str()
            );
        }
        return format!("Check the path: there is no `{}`.", exp.as_str());
    }
    String::from("Check the import path.")
}
