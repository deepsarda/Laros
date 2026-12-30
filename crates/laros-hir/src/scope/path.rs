//! Local import path parsing, exact-case matching, case-mismatch rewriting, and missing-file suggestions.
//!
//! "Until the rename, the compiler checks the file as what its name was meant to say" (Language
//! specification → Modules → Imports, Where a file is found). So an import is compared with the
//! name that a misnamed file is to have. One that has it already gets no error besides the file's
//! own, and an import that an error corrects gets the letters the file is to have.

use laros_base::FilePath;
use laros_diagnostics::nearest_name;

use super::{AssetKind, ProjectModules, ProjectView};
use crate::database_name::reached_as;
use crate::file_kind::{classify_file_kind, is_kind_ending};

/// Whether the import path `raw` names a file of the project, and not a package.
#[must_use]
pub fn is_local_path(raw: &str) -> bool {
    raw.starts_with("./") || raw.starts_with("../") || raw.starts_with("~/")
}

/// How a path from the top folder of a project starts in other tools: `@/lib/b` in Next.js, `~lib/b` in some
/// others, and `/logo.svg` in Vite. No package is called like that.
const OTHER_STARTS: [&str; 3] = ["@/", "~", "/"];

/// The import path `raw` with the `~/` that it starts with in Laros. `None` for one that needs no other start.
pub(super) fn with_right_start(raw: &str) -> Option<String> {
    let mut starts = OTHER_STARTS.iter().filter(|_| !is_local_path(raw));
    let rest = starts.find_map(|start| raw.strip_prefix(start))?;
    Some(format!("~/{rest}"))
}

/// The import path `raw`, of a Laros file, with the file's `.lr`. One that ends in a `/`, a `.` or
/// a `..` leads to a folder and names no file there, so the ending is no part of its last step:
/// `~/..` still climbs above the project's root.
pub(super) fn with_laros_ending(raw: &str) -> String {
    let leads_to_a_folder = matches!(raw.rsplit(['/', '\\']).next(), Some("" | "." | ".."));
    let step = if leads_to_a_folder { "/" } else { "" };
    format!("{raw}{step}.lr")
}

pub(super) fn extension_of(raw: &str) -> Option<&str> {
    let last = raw.rsplit('/').next()?;
    let (_, ext) = last.rsplit_once('.')?;
    // A kind's ending, like the `.server` of `./todos.server`, names a Laros file.
    (!is_kind_ending(ext)).then_some(ext)
}

pub(super) fn classify_asset_extension(ext: &str) -> Option<AssetKind> {
    match ext.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "avif" | "gif" => Some(AssetKind::Image),
        "svg" => Some(AssetKind::Svg),
        "mp4" | "webm" | "mp3" | "wav" | "ogg" | "pdf" | "wasm" => Some(AssetKind::MediaOrBinary),
        _ => None,
    }
}

/// What the asset that `raw` names is, as a message says it: "picture", "sound".
pub(super) fn kind_of_asset(raw: &str) -> &'static str {
    let ext = extension_of(raw).unwrap_or_default().to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "webm" => "video",
        "mp3" | "wav" | "ogg" => "sound",
        "pdf" => "PDF",
        "wasm" => "file",
        _ => "picture",
    }
}

/// The extension of the script `raw` names, like `js` or `ts`.
pub(super) fn script_extension(raw: &str) -> Option<&str> {
    extension_of(raw).filter(|ext| {
        ["ts", "js", "jsx", "tsx", "mjs", "cjs", "mts", "cts"]
            .iter()
            .any(|script| script.eq_ignore_ascii_case(ext))
    })
}

/// The files a local import can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LocalTarget {
    /// A Laros file, named without its `.lr`: only a file that is Laros source. A `.lr` file
    /// inside `node_modules/` or a dot-folder outside `routes/` and `static/` isn't, so the
    /// compiler never finds it (Modules → File kinds: such a file "gets no kind and no error").
    LarosFile,
    /// A binding file, named with its `.ts`.
    BindingFile,
    /// An asset, named with its extension, which says what kind of asset it is.
    Asset,
}

impl LocalTarget {
    fn can_name(self, file: &FilePath) -> bool {
        match self {
            Self::LarosFile => classify_file_kind(file).kind.is_laros_source(),
            Self::BindingFile | Self::Asset => true,
        }
    }

    /// The path of `file` in its right letter case: its own, unless its error says to rename it
    /// (`F020`).
    fn in_right_case(self, file: &FilePath) -> FilePath {
        let renamed = match self {
            Self::LarosFile => classify_file_kind(file).renamed_to().cloned(),
            Self::BindingFile | Self::Asset => None,
        };
        renamed.unwrap_or_else(|| file.clone())
    }

    /// The path that `file` is to have once the errors of its name are mended: its letter case
    /// (`F020`), and the name of a database file that isn't called by one plain name (`F052`).
    fn meant_path(self, file: &FilePath) -> FilePath {
        let file = self.in_right_case(file);
        if self != Self::LarosFile || !ProjectModules::is_database_file(&file) {
            return file;
        }
        reached_as(&file)
            .and_then(|name| file.resolve_relative(&format!("./{name}.lr")).ok())
            .unwrap_or(file)
    }

    /// The ending every file it can name has, which so says nothing about which one is meant.
    /// None for an asset, which can have any of several.
    const fn shared_ending(self) -> &'static str {
        match self {
            Self::LarosFile => ".lr",
            Self::BindingFile => ".ts",
            Self::Asset => "",
        }
    }
}

/// What a local import's path names.
pub(super) enum LocalLookup {
    /// The file of exactly this path, or the one misnamed file that is to have it.
    Exact(FilePath),
    /// The path, in its right letter case, of the one file that this one names in another.
    WrongCase(FilePath),
    /// Several misnamed files are to have this path, and each has its error.
    Several,
    /// No file: the path it would name, and every file of the project it could name.
    Missing(FilePath, Vec<FilePath>),
    /// A path that climbs above the project's root.
    OutsideProject,
}

/// The path in the project that `raw`, a local import's in `importer`, leads to, or `None` when it climbs
/// above the project's root.
#[must_use]
pub fn path_in_project(importer: &FilePath, raw: &str) -> Option<FilePath> {
    // A path from the root is one from the importer's folder that first climbs to the root, so a
    // `..` in the middle is read alike in both forms: it goes up one folder from where the path is
    // by then, and never above the root (Language specification → Modules → Imports, rule 2).
    let from_importer = raw.strip_prefix("~/").map(|rest| {
        let folders = importer.segments().count() - 1;
        format!("./{}{rest}", "../".repeat(folders))
    });
    let written = from_importer.as_deref().unwrap_or(raw);
    importer.resolve_relative(written).ok()
}

/// Whether the import path `raw` in `importer` names the Laros file `file`.
pub(crate) fn names_laros_file(importer: &FilePath, raw: &str, file: &FilePath) -> bool {
    is_local_path(raw)
        && path_in_project(importer, &with_laros_ending(raw))
            .is_some_and(|path| path == LocalTarget::LarosFile.meant_path(file))
}

pub(super) fn resolve_local_candidate(
    importer: &FilePath,
    candidate_raw: &str,
    target_kind: LocalTarget,
    project: &dyn ProjectView,
) -> LocalLookup {
    let Some(expected) = path_in_project(importer, candidate_raw) else {
        return LocalLookup::OutsideProject;
    };

    // Exact letter case first, on every OS (Language specification → Modules → Imports). A path
    // that spells a misnamed file's name as it is now has to change with that name.
    if project.has_file(&expected) && target_kind.can_name(&expected) {
        let right = target_kind.in_right_case(&expected);
        return if right == expected {
            LocalLookup::Exact(expected)
        } else {
            LocalLookup::WrongCase(right)
        };
    }

    // Then the misnamed file that is to have this path.
    let mut files = project.all_files();
    files.retain(|file| target_kind.can_name(file));
    let mut to_have_it = files
        .iter()
        .filter(|file| target_kind.meant_path(file) == expected);
    match (to_have_it.next(), to_have_it.next()) {
        (Some(only), None) => return LocalLookup::Exact(only.clone()),
        (Some(_), Some(_)) => return LocalLookup::Several,
        (None, _) => {}
    }

    // Then the one file in another letter case, for `F003` with the real spelling.
    let mut in_other_case = files.iter().filter(|p| p.eq_ignore_case(&expected));
    if let (Some(only), None) = (in_other_case.next(), in_other_case.next()) {
        return LocalLookup::WrongCase(target_kind.in_right_case(only));
    }

    LocalLookup::Missing(expected, files)
}

pub(super) fn rewrite_import_path_with_real_case(
    importer: &FilePath,
    raw_path: &str,
    real_file: &FilePath,
    target_kind: LocalTarget,
) -> String {
    // A Laros file is named without its `.lr`; any other file with its extension.
    let real_str = match target_kind {
        LocalTarget::LarosFile => real_file
            .as_str()
            .strip_suffix(".lr")
            .unwrap_or(real_file.as_str()),
        LocalTarget::BindingFile | LocalTarget::Asset => real_file.as_str(),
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

/// The path by which any file imports from the Laros file `file`: `~/lib/shop`. For one with a mistake in
/// its own name, it's the one that names it once that's mended.
pub(crate) fn path_from_root(file: &FilePath) -> String {
    let file = LocalTarget::LarosFile.meant_path(file);
    let path = file.as_str();
    format!("~/{}", path.strip_suffix(".lr").unwrap_or(path))
}

/// What `importer` most likely means by `raw_path`, a script's path with the extension `ext`: the Laros
/// file of that name, or else the binding file. With it, the path that names it. A script that's in the
/// project, in any letter case, is itself what the path means.
pub(super) fn named_like_script(
    importer: &FilePath,
    raw_path: &str,
    ext: &str,
    project: &dyn ProjectView,
) -> Option<(LocalTarget, String)> {
    let script = resolve_local_candidate(importer, raw_path, LocalTarget::Asset, project);
    if let LocalLookup::Exact(_) | LocalLookup::WrongCase(_) = script {
        return None;
    }
    let stem = raw_path.strip_suffix(ext)?.strip_suffix('.')?;
    [LocalTarget::LarosFile, LocalTarget::BindingFile]
        .into_iter()
        .find_map(|target| {
            let path = path_with_ending(importer, raw_path, stem, target, project)?;
            Some((target, path))
        })
}

/// The path of the binding file that `raw_path` names but for its ending: `~/bindings/slug.ts` for
/// `~/bindings/slug`.
pub(super) fn binding_file_without_ending(
    importer: &FilePath,
    raw_path: &str,
    project: &dyn ProjectView,
) -> Option<String> {
    path_with_ending(
        importer,
        raw_path,
        raw_path,
        LocalTarget::BindingFile,
        project,
    )
}

/// The path by which `importer`, which wrote `raw_path`, imports the file `stem` with the ending of a
/// `target`, when there's one that it can import.
fn path_with_ending(
    importer: &FilePath,
    raw_path: &str,
    stem: &str,
    target: LocalTarget,
    project: &dyn ProjectView,
) -> Option<String> {
    let candidate = format!("{stem}{}", target.shared_ending());
    let file = match resolve_local_candidate(importer, &candidate, target, project) {
        LocalLookup::Exact(file) | LocalLookup::WrongCase(file) => file,
        LocalLookup::Several | LocalLookup::Missing(..) | LocalLookup::OutsideProject => {
            return None;
        }
    };
    let can_import = match target {
        LocalTarget::LarosFile => &file != importer,
        LocalTarget::BindingFile | LocalTarget::Asset => is_in_bindings(&file),
    };
    can_import.then(|| {
        let file = target.in_right_case(&file);
        rewrite_import_path_with_real_case(importer, raw_path, &file, target)
    })
}

/// Whether `file` is in the project's `bindings/` folder, where binding files live.
pub(super) fn is_in_bindings(file: &FilePath) -> bool {
    file.segments().next() == Some("bindings")
}

/// The file in the folder `expected` would be in that its path most likely meant: one of the same name
/// and another kind, like `todo-item.component.lr` for `./todo-item`, or else, among those of its kind,
/// the one with the nearest name, by the nearest-name rule. Never `importer`, since no file imports itself.
///
/// Names are compared without the ending every file `target_kind` can name shares, so a
/// one-letter `./b` is one letter to the rule, and isn't offered `d.lr`. A file in the wrong letter
/// case is offered by the name it's to have.
pub(super) fn nearest_sibling(
    expected: &FilePath,
    target_kind: LocalTarget,
    importer: &FilePath,
    files: &[FilePath],
) -> Option<FilePath> {
    let folder = expected.parent();
    let ending = target_kind.shared_ending();
    let siblings: Vec<FilePath> = files
        .iter()
        .filter(|&p| p.parent() == folder && p != importer)
        .map(|p| target_kind.in_right_case(p))
        .collect();
    let siblings = siblings
        .iter()
        .filter_map(|p| p.file_name().strip_suffix(ending));
    let siblings = siblings.map(split_kind);
    // The path may spell its ending in other letters, like the `.TS` of `./todos.TS`.
    let written = expected.file_name();
    let written = written
        .get(..written.len().saturating_sub(ending.len()))
        .unwrap_or(written);
    let (name, kind) = split_kind(written);
    let same_name = siblings
        .clone()
        .find(|(sibling, _)| sibling.eq_ignore_ascii_case(name));
    let (near, kind) = same_name.or_else(|| {
        let of_kind = siblings.filter(|(_, sibling)| *sibling == kind);
        Some((nearest_name(name, of_kind.map(|(name, _)| name))?, kind))
    })?;
    expected
        .resolve_relative(&format!("./{near}{kind}{ending}"))
        .ok()
}

/// A file's name without its `.lr`, parted before the ending of its kind: `card` and `.component`. The
/// second part is empty when it has none.
fn split_kind(name: &str) -> (&str, &str) {
    let dot = name
        .rfind('.')
        .filter(|&dot| is_kind_ending(&name[dot + 1..]));
    name.split_at(dot.unwrap_or(name.len()))
}
