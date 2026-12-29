//! Project-relative, normalized file paths with exact-case semantics.
//!
//! Per `docs/design.md` (Language specification -> Modules -> Imports):
//! Laros compares file names in exact letter case on every OS (never relying
//! on case-insensitive macOS/Windows filesystems) and falls back to a
//! case-insensitive scan only to produce a targeted diagnostic and fix.

use std::borrow::Borrow;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

/// Errors returned when constructing a [`FilePath`] from a raw path string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilePathError {
    /// The input path was empty or reduced to empty after normalization.
    Empty,
    /// The input path was absolute (started with `/`, `\`, or a Windows drive prefix).
    Absolute,
    /// The input path ended with a path separator (`/` or `\`), denoting a directory rather than a file.
    TrailingSlash,
    /// The input path contained a parent-directory segment (`..`) that escapes or is unnormalized.
    ParentSegment,
    /// The input path contained an embedded NUL byte.
    NulByte,
}

impl fmt::Display for FilePathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("file path must not be empty"),
            Self::Absolute => f.write_str("file path must be project-relative, not absolute"),
            Self::TrailingSlash => f.write_str("file path must not end with a directory separator"),
            Self::ParentSegment => f.write_str("file path must not contain `..` segments"),
            Self::NulByte => f.write_str("file path must not contain NUL bytes"),
        }
    }
}

impl std::error::Error for FilePathError {}

/// A normalized, forward-slash-separated, project-relative file path.
///
/// Guarantees:
/// - Non-empty
/// - Uses `/` as the sole path separator (even on Windows)
/// - No leading or trailing `/`, no repeated `//`, no `.` or `..` segments
/// - No Windows drive prefix (`C:...`), even after leading `./`
/// - No NUL bytes
/// - Exact-case `Eq` / `Ord` / `Hash` across all platforms
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FilePath(Arc<str>);

impl FilePath {
    /// Where the standard library's own files are. A project has no source file there, since a folder whose
    /// name starts with a dot has none.
    pub const LIBRARY: &str = ".laros/std/";

    /// The path inside the [library's folder](Self::LIBRARY): `None` for a file of the project.
    #[must_use]
    pub fn in_library(&self) -> Option<&str> {
        self.0.strip_prefix(Self::LIBRARY)
    }

    /// Normalizes a raw project-relative file path into a canonical [`FilePath`].
    pub fn new(raw: &str) -> Result<Self, FilePathError> {
        if raw.as_bytes().contains(&0) {
            return Err(FilePathError::NulByte);
        }
        if raw.starts_with('/') || raw.starts_with('\\') || has_windows_drive_prefix(raw) {
            return Err(FilePathError::Absolute);
        }

        let ends_with_sep = raw.ends_with('/') || raw.ends_with('\\');

        // Normalize separators and remove `.` segments, rejecting `..` segments.
        let mut normalized = String::with_capacity(raw.len());
        for segment in raw.split(['/', '\\']) {
            match segment {
                "" | "." => continue,
                ".." => return Err(FilePathError::ParentSegment),
                part => {
                    if normalized.is_empty() && has_windows_drive_prefix(part) {
                        return Err(FilePathError::Absolute);
                    }
                    if !normalized.is_empty() {
                        normalized.push('/');
                    }
                    normalized.push_str(part);
                }
            }
        }

        if normalized.is_empty() {
            return Err(FilePathError::Empty);
        }
        if ends_with_sep {
            return Err(FilePathError::TrailingSlash);
        }

        Ok(Self(Arc::from(normalized)))
    }

    /// Returns the normalized path string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the final segment (file name).
    #[must_use]
    pub fn file_name(&self) -> &str {
        match self.0.rsplit_once('/') {
            Some((_, name)) => name,
            None => &self.0,
        }
    }

    /// Returns the parent directory path, or `None` for a root-level file.
    #[must_use]
    pub fn parent(&self) -> Option<&str> {
        self.0.rsplit_once('/').map(|(dir, _)| dir)
    }

    /// Iterates over the `/`-separated path segments from root to file name.
    pub fn segments(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }

    /// Resolves a relative path (`./...` or `../...`) against this file's parent directory.
    ///
    /// Returns [`FilePathError::ParentSegment`] if `..` escapes above the project root.
    pub fn resolve_relative(&self, rel: &str) -> Result<Self, FilePathError> {
        if rel.as_bytes().contains(&0) {
            return Err(FilePathError::NulByte);
        }
        if rel.starts_with('/') || rel.starts_with('\\') || has_windows_drive_prefix(rel) {
            return Err(FilePathError::Absolute);
        }
        let ends_with_sep = rel.ends_with('/') || rel.ends_with('\\');

        let mut stack: Vec<&str> = match self.parent() {
            Some(dir) => dir.split('/').collect(),
            None => Vec::new(),
        };

        let mut saw_file_segment = false;
        for seg in rel.split(['/', '\\']) {
            match seg {
                "" | "." => {
                    saw_file_segment = false;
                }
                ".." => {
                    saw_file_segment = false;
                    if stack.pop().is_none() {
                        return Err(FilePathError::ParentSegment);
                    }
                }
                part => {
                    if stack.is_empty() && has_windows_drive_prefix(part) {
                        return Err(FilePathError::Absolute);
                    }
                    stack.push(part);
                    saw_file_segment = true;
                }
            }
        }

        if stack.is_empty() || (!ends_with_sep && !saw_file_segment) {
            return Err(FilePathError::Empty);
        }
        if ends_with_sep {
            return Err(FilePathError::TrailingSlash);
        }
        Ok(Self(Arc::from(stack.join("/"))))
    }

    /// Returns `true` if `self` and `other` match under ASCII case-insensitive
    /// comparison (or Unicode `to_lowercase` heuristic for non-ASCII paths).
    ///
    /// Note: This is a diagnostic hint helper used exclusively *after* an exact-case
    /// lookup fails to suggest the real file spelling for errors and `laros fix`.
    /// It does not perform full Unicode case folding or NFC/NFD normalization.
    #[must_use]
    pub fn eq_ignore_case(&self, other: &Self) -> bool {
        if self.0.is_ascii() && other.0.is_ascii() {
            self.0.eq_ignore_ascii_case(&other.0)
        } else {
            self.0.to_lowercase() == other.0.to_lowercase()
        }
    }
}

impl AsRef<str> for FilePath {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for FilePath {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl TryFrom<&str> for FilePath {
    type Error = FilePathError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl FromStr for FilePath {
    type Err = FilePathError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl fmt::Display for FilePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn has_windows_drive_prefix(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};

    use super::*;

    #[test]
    fn normalizes_separators_and_dot_segments() {
        let p = FilePath::new(r".\routes\shop\\.\page.lr").expect("valid relative path");
        assert_eq!(p.as_str(), "routes/shop/page.lr");
        assert_eq!(p.as_ref(), "routes/shop/page.lr");
        assert_eq!(p.file_name(), "page.lr");
        assert_eq!(p.parent(), Some("routes/shop"));
        assert_eq!(p.to_string(), "routes/shop/page.lr");

        // Normalized equivalent inputs produce equal FilePaths with equal Hash & Ord.
        let canonical = FilePath::new("routes/shop/page.lr").unwrap();
        assert_eq!(p, canonical);
        assert_eq!(p.cmp(&canonical), std::cmp::Ordering::Equal);
        let mut set = HashSet::new();
        set.insert(p);
        assert!(set.contains("routes/shop/page.lr"));
    }

    #[test]
    fn handles_root_level_and_edge_valid_names() {
        let root = FilePath::new("./laros.config.lr").unwrap();
        assert_eq!(root.as_str(), "laros.config.lr");
        assert_eq!(root.file_name(), "laros.config.lr");
        assert_eq!(root.parent(), None);

        // Dotfiles, double-dots inside names, non-drive colons, 1-byte names.
        for (raw, expected) in [
            (".env", ".env"),
            ("routes/...", "routes/..."),
            ("routes/a..b.lr", "routes/a..b.lr"),
            ("routes/a:b.lr", "routes/a:b.lr"),
            ("1:foo.lr", "1:foo.lr"),
            (":foo.lr", ":foo.lr"),
            ("a", "a"),
        ] {
            let p: FilePath = raw
                .parse()
                .unwrap_or_else(|e| panic!("expected `{raw}` valid, got {e}"));
            assert_eq!(p.as_str(), expected);
            assert_eq!(FilePath::try_from(raw), Ok(p));
        }
    }

    #[test]
    fn rejects_invalid_paths_with_exact_errors_and_precedence() {
        let cases = [
            ("", FilePathError::Empty),
            (".", FilePathError::Empty),
            ("./", FilePathError::Empty),
            (r".\", FilePathError::Empty),
            ("./.", FilePathError::Empty),
            ("././", FilePathError::Empty),
            ("/", FilePathError::Absolute),
            (r"\", FilePathError::Absolute),
            ("/etc/passwd", FilePathError::Absolute),
            (r"\windows\sys", FilePathError::Absolute),
            (r"\\server\share\a.lr", FilePathError::Absolute),
            (r"C:\Users\dev\a.lr", FilePathError::Absolute),
            ("C:", FilePathError::Absolute),
            ("z:", FilePathError::Absolute),
            ("d:foo.lr", FilePathError::Absolute),
            // Drive prefix hidden behind leading `./` must also be rejected!
            ("./C:/Windows/System32", FilePathError::Absolute),
            (r".\d:foo.lr", FilePathError::Absolute),
            ("././Z:bar.lr", FilePathError::Absolute),
            // Trailing slashes denote directories, not files.
            ("routes/shop/", FilePathError::TrailingSlash),
            (r"routes\shop\", FilePathError::TrailingSlash),
            ("routes/shop///", FilePathError::TrailingSlash),
            // Parent segments anywhere.
            ("..", FilePathError::ParentSegment),
            ("../a.lr", FilePathError::ParentSegment),
            ("routes/..", FilePathError::ParentSegment),
            ("routes/../db/todos.lr", FilePathError::ParentSegment),
            (r"routes\..\a.lr", FilePathError::ParentSegment),
            // NUL byte anywhere (highest precedence).
            ("\0", FilePathError::NulByte),
            ("a.lr\0", FilePathError::NulByte),
            ("routes/\0page.lr", FilePathError::NulByte),
            ("/\0", FilePathError::NulByte),
            // Absolute beats ParentSegment.
            ("/..", FilePathError::Absolute),
        ];

        for (raw, expected) in cases {
            assert_eq!(
                FilePath::new(raw),
                Err(expected.clone()),
                "mismatch for input `{raw:?}`"
            );
        }
    }

    #[test]
    fn error_display_messages_are_exact() {
        assert_eq!(
            FilePathError::Empty.to_string(),
            "file path must not be empty"
        );
        assert_eq!(
            FilePathError::Absolute.to_string(),
            "file path must be project-relative, not absolute"
        );
        assert_eq!(
            FilePathError::TrailingSlash.to_string(),
            "file path must not end with a directory separator"
        );
        assert_eq!(
            FilePathError::ParentSegment.to_string(),
            "file path must not contain `..` segments"
        );
        assert_eq!(
            FilePathError::NulByte.to_string(),
            "file path must not contain NUL bytes"
        );
    }

    #[test]
    fn preserves_exact_case_and_supports_case_insensitive_fallback() {
        let exact = FilePath::new("ui/banner.component.lr").unwrap();
        let wrong_case = FilePath::new("ui/Banner.component.lr").unwrap();
        let different = FilePath::new("ui/header.component.lr").unwrap();

        assert_ne!(exact, wrong_case);
        assert!(exact.eq_ignore_case(&exact));
        assert!(exact.eq_ignore_case(&wrong_case));
        assert!(wrong_case.eq_ignore_case(&exact));
        assert!(!exact.eq_ignore_case(&different));
    }

    #[test]
    fn supports_non_ascii_case_comparison_positive_and_negative() {
        let lower = FilePath::new("docs/über.lr").unwrap();
        let upper = FilePath::new("docs/Über.lr").unwrap();
        let other = FilePath::new("docs/öber.lr").unwrap();
        let ascii = FilePath::new("docs/uber.lr").unwrap();
        let eszett_upper = FilePath::new("docs/ẞ.lr").unwrap();
        let eszett_lower = FilePath::new("docs/ß.lr").unwrap();

        assert_ne!(lower, upper);
        assert!(lower.eq_ignore_case(&upper));
        assert!(upper.eq_ignore_case(&lower));
        assert!(!lower.eq_ignore_case(&other));
        assert!(!ascii.eq_ignore_case(&upper));
        assert!(eszett_upper.eq_ignore_case(&eszett_lower));
    }

    #[test]
    fn borrow_str_enables_zero_alloc_map_lookup() {
        let mut map = BTreeMap::new();
        map.insert(FilePath::new("routes/shop/page.lr").unwrap(), 42);
        assert_eq!(map.get("routes/shop/page.lr"), Some(&42));
        assert_eq!(map.get("routes/Shop/page.lr"), None);
    }

    #[test]
    fn deterministic_ordering_is_exact_case_lexicographic() {
        let mut paths = [
            FilePath::new("routes/z/page.lr").unwrap(),
            FilePath::new("routes/a/page.lr").unwrap(),
            FilePath::new("routes/A/page.lr").unwrap(),
            FilePath::new("a/b/c").unwrap(),
            FilePath::new("a/b").unwrap(),
            FilePath::new("db/todos.lr").unwrap(),
        ];
        paths.sort();
        let strs: Vec<&str> = paths.iter().map(FilePath::as_str).collect();
        assert_eq!(
            strs,
            vec![
                "a/b",
                "a/b/c",
                "db/todos.lr",
                "routes/A/page.lr",
                "routes/a/page.lr",
                "routes/z/page.lr",
            ]
        );
    }

    #[test]
    fn segments_and_resolve_relative_handle_parents_and_reject_escapes() {
        let page = FilePath::new("routes/shop/page.lr").unwrap();
        assert_eq!(
            page.segments().collect::<Vec<_>>(),
            vec!["routes", "shop", "page.lr"]
        );
        assert_eq!(
            page.resolve_relative("./todo-item.component.lr").unwrap(),
            FilePath::new("routes/shop/todo-item.component.lr").unwrap()
        );
        assert_eq!(
            page.resolve_relative("../shared/card.component.lr")
                .unwrap(),
            FilePath::new("routes/shared/card.component.lr").unwrap()
        );
        assert_eq!(
            page.resolve_relative("../../db/todos.lr").unwrap(),
            FilePath::new("db/todos.lr").unwrap()
        );
        assert_eq!(
            page.resolve_relative("../../../outside.lr"),
            Err(FilePathError::ParentSegment)
        );
        assert_eq!(
            page.resolve_relative("/abs.lr"),
            Err(FilePathError::Absolute)
        );
        assert_eq!(
            page.resolve_relative("./dir/"),
            Err(FilePathError::TrailingSlash)
        );
        assert_eq!(
            page.resolve_relative("bad\0.lr"),
            Err(FilePathError::NulByte)
        );
        assert_eq!(
            page.resolve_relative("../../C:/foo.lr"),
            Err(FilePathError::Absolute)
        );
        assert_eq!(page.resolve_relative(""), Err(FilePathError::Empty));
        assert_eq!(page.resolve_relative("."), Err(FilePathError::Empty));
        assert_eq!(page.resolve_relative(".."), Err(FilePathError::Empty));
        assert_eq!(page.resolve_relative("../.."), Err(FilePathError::Empty));
        assert_eq!(
            page.resolve_relative(r"..\shared\card.lr").unwrap(),
            FilePath::new("routes/shared/card.lr").unwrap()
        );
        let root_file = FilePath::new("app.config.lr").unwrap();
        assert_eq!(
            root_file.resolve_relative("./tokens.lr").unwrap(),
            FilePath::new("tokens.lr").unwrap()
        );
        assert_eq!(
            root_file.resolve_relative("../escape.lr"),
            Err(FilePathError::ParentSegment)
        );
    }
}
