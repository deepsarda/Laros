//! File-kind classification from a project-relative [`FilePath`] alone
//! (`docs/design.md:12174-12229, 28649, 28695-28698`).

use laros_base::FilePath;
use laros_diagnostics::{Anchor, Arg, Change, Code, Diagnostic, Edit};

/// The semantic kind of a `.lr` file, determined strictly from its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FileKind {
    Page,
    Layout,
    NotFound,
    Forbidden,
    RouteServer,
    Server,
    Database,
    Client,
    Worker,
    Component,
    Store,
    Content,
    Test,
    Tokens,
    Config,
    Ordinary,
    /// A `.lr` file inside `node_modules/` or a dot-folder outside root `routes/` and `static/`.
    Ignored,
}

impl FileKind {
    /// Returns `true` if this file kind runs exclusively on the server (`*.server.lr`, `route.server.lr`, `db/*.lr`).
    #[must_use]
    pub const fn is_server_file(self) -> bool {
        matches!(self, Self::Server | Self::RouteServer | Self::Database)
    }

    /// Returns `true` if this file is a route entry file (`page.lr`, `layout.lr`, `not-found.lr`, `forbidden.lr`, `route.server.lr`).
    #[must_use]
    pub const fn is_route_file(self) -> bool {
        matches!(
            self,
            Self::Page | Self::Layout | Self::NotFound | Self::Forbidden | Self::RouteServer
        )
    }
}

/// Output of classifying a file path: its [`FileKind`] and any `F001` path/casing diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileKindResult {
    pub kind: FileKind,
    pub diagnostics: Vec<Diagnostic>,
}

const WHOLE_NAMES: &[(&str, FileKind)] = &[
    ("page.lr", FileKind::Page),
    ("layout.lr", FileKind::Layout),
    ("not-found.lr", FileKind::NotFound),
    ("forbidden.lr", FileKind::Forbidden),
    ("route.server.lr", FileKind::RouteServer),
    ("tokens.lr", FileKind::Tokens),
    ("app.config.lr", FileKind::Config),
];

const ENDINGS: &[(&str, FileKind)] = &[
    (".server.lr", FileKind::Server),
    (".client.lr", FileKind::Client),
    (".worker.lr", FileKind::Worker),
    (".component.lr", FileKind::Component),
    (".store.lr", FileKind::Store),
    (".content.lr", FileKind::Content),
    (".test.lr", FileKind::Test),
];

/// Classifies a project-relative [`FilePath`] into its [`FileKind`] and reports
/// any casing or wrong-folder `F001` diagnostics (with `Change::Rename` safe fixes
/// when only letter case is wrong).
#[must_use]
pub fn classify_file_kind(path: &FilePath) -> FileKindResult {
    let segments: Vec<&str> = path.segments().collect();
    let Some((&file_name, parent_segments)) = segments.split_last() else {
        return FileKindResult {
            kind: FileKind::Ignored,
            diagnostics: Vec::new(),
        };
    };

    let first_dir = parent_segments.first().copied();
    let in_root_routes = first_dir == Some("routes");
    let in_root_static = first_dir == Some("static");
    let in_root_db = first_dir == Some("db");

    // Rule: Outside root `routes/` and `static/`, ignore `.lr` files inside `node_modules/`
    // or any dot-folder (like `.git/` or `.laros/`).
    if !in_root_routes && !in_root_static {
        for &dir in parent_segments {
            if dir == "node_modules" || dir.starts_with('.') {
                return FileKindResult {
                    kind: FileKind::Ignored,
                    diagnostics: Vec::new(),
                };
            }
        }
    }

    // Check `.lr` extension (exact vs wrong-case like `.LR`), using UTF-8-safe ASCII byte suffix matching.
    let mut diagnostics = Vec::new();
    let mut ext_wrong_case = false;
    let normalized_file_name: String;
    let effective_name: &str = if file_name.ends_with(".lr") {
        file_name
    } else if ends_with_ascii_ignore_case(file_name, ".lr") && file_name.len() > 3 {
        ext_wrong_case = true;
        normalized_file_name = format!("{}.lr", &file_name[..file_name.len() - 3]);
        &normalized_file_name
    } else {
        return FileKindResult {
            kind: FileKind::Ignored,
            diagnostics: Vec::new(),
        };
    };

    // Rule 4 of folder rules: no `.lr` file under root `static/`.
    if in_root_static {
        diagnostics.push(Diagnostic::new(
            Code::F001,
            Anchor::File(path.clone()),
            [
                Arg::Text(
                    format!(
                        "static/ serves its files as they are, so {} would publish its code",
                        path.as_str()
                    )
                    .into(),
                ),
                Arg::Text(
                    "Move it out of static/, or give it an ending like .txt if it's meant to be served as text."
                        .into(),
                ),
            ],
        ));
    }

    // Step 1: Whole-name match (exact case first, then case-insensitive fallback).
    let mut matched_kind: Option<FileKind> = None;
    let mut emitted_rename = false;
    for &(canonical, kind) in WHOLE_NAMES {
        if effective_name == canonical {
            matched_kind = Some(kind);
            break;
        } else if effective_name.eq_ignore_ascii_case(canonical) {
            matched_kind = Some(kind);
            emitted_rename = true;
            diagnostics.push(make_rename_diag(
                path,
                canonical,
                format!(
                    "{} is named like {canonical} in another letter case",
                    path.as_str()
                ),
                format!("Rename it to {canonical}. laros fix renames it."),
            ));
            break;
        }
    }

    // Step 2 & 3: Check endings (exact case first, then UTF-8-safe ASCII byte suffix fallback).
    let mut matched_ending: Option<(&'static str, FileKind)> = None;
    if matched_kind.is_none() {
        for &(ending, kind) in ENDINGS {
            if effective_name.len() > ending.len() && effective_name.ends_with(ending) {
                matched_ending = Some((ending, kind));
                break;
            } else if effective_name.len() > ending.len()
                && ends_with_ascii_ignore_case(effective_name, ending)
            {
                matched_ending = Some((ending, kind));
                emitted_rename = true;
                let fixed_name = format!(
                    "{}{}",
                    &effective_name[..effective_name.len() - ending.len()],
                    ending
                );
                diagnostics.push(make_rename_diag(
                    path,
                    &fixed_name,
                    format!(
                        "{} uses the ending `{ending}` in another letter case",
                        path.as_str()
                    ),
                    format!("Rename it to {fixed_name}. laros fix renames it."),
                ));
                break;
            }
        }
    }

    // If ONLY the `.lr` extension had wrong casing (not already coalesced into a whole-name/ending rename):
    if ext_wrong_case && !emitted_rename {
        diagnostics.push(make_rename_diag(
            path,
            effective_name,
            format!(
                "{} uses the extension in another letter case instead of `.lr`",
                path.as_str()
            ),
            format!("Rename it to {effective_name}. laros fix renames it."),
        ));
    }

    // Resolve final kind respecting folder priority (db/ check + folder validation).
    let kind = if in_root_db {
        // Inside root `db/`: ONLY direct plain `db/<name>.lr` (Database) or `db/<name>.test.lr` (Test).
        let directly_in_db = parent_segments.len() == 1;
        if !directly_in_db {
            diagnostics.push(Diagnostic::new(
                Code::F001,
                Anchor::File(path.clone()),
                [
                    Arg::Text(
                        format!(
                            "db/ holds only database files and their tests, and {} is in a subfolder",
                            path.as_str()
                        )
                        .into(),
                    ),
                    Arg::Text(
                        "Move it directly into db/ as `db/<name>.lr`, or move it out of db/."
                            .into(),
                    ),
                ],
            ));
            matched_kind
                .or_else(|| matched_ending.map(|(_, k)| k))
                .unwrap_or(FileKind::Database)
        } else if let Some(whole) = matched_kind {
            diagnostics.push(Diagnostic::new(
                Code::F001,
                Anchor::File(path.clone()),
                [
                    Arg::Text(
                        format!(
                            "db/ holds only database files and their tests, and {} has a reserved file name",
                            path.as_str()
                        )
                        .into(),
                    ),
                    Arg::Text("Move it out of db/, or rename it.".into()),
                ],
            ));
            whole
        } else if let Some((ending, end_kind)) = matched_ending {
            if end_kind == FileKind::Test {
                FileKind::Test
            } else {
                diagnostics.push(Diagnostic::new(
                    Code::F001,
                    Anchor::File(path.clone()),
                    [
                        Arg::Text(
                            format!(
                                "db/ holds only database files and their tests, and {} ends with `{ending}`",
                                path.as_str()
                            )
                            .into(),
                        ),
                        Arg::Text(
                            format!(
                                "Rename it to db/{}.lr, or move it out of db/.",
                                &effective_name[..effective_name.len() - ending.len()]
                            )
                            .into(),
                        ),
                    ],
                ));
                end_kind
            }
        } else {
            FileKind::Database
        }
    } else if let Some(whole) = matched_kind {
        // Validate folder requirements for whole-name files.
        match whole {
            FileKind::Page
            | FileKind::Layout
            | FileKind::NotFound
            | FileKind::Forbidden
            | FileKind::RouteServer => {
                if !in_root_routes && !in_root_static {
                    diagnostics.push(Diagnostic::new(
                        Code::F001,
                        Anchor::File(path.clone()),
                        [
                            Arg::Text(
                                format!(
                                    "{effective_name} belongs under routes/, not at {}",
                                    path.as_str()
                                )
                                .into(),
                            ),
                            Arg::Text(
                                format!("Move {} under routes/, or rename it.", path.as_str())
                                    .into(),
                            ),
                        ],
                    ));
                }
            }
            FileKind::Tokens | FileKind::Config => {
                if !parent_segments.is_empty() && !in_root_static {
                    diagnostics.push(Diagnostic::new(
                        Code::F001,
                        Anchor::File(path.clone()),
                        [
                            Arg::Text(
                                format!(
                                    "{effective_name} belongs at the project root, not at {}",
                                    path.as_str()
                                )
                                .into(),
                            ),
                            Arg::Text(
                                format!(
                                    "Move {} to the project root, or rename it.",
                                    path.as_str()
                                )
                                .into(),
                            ),
                        ],
                    ));
                }
            }
            FileKind::Server
            | FileKind::Database
            | FileKind::Client
            | FileKind::Worker
            | FileKind::Component
            | FileKind::Store
            | FileKind::Content
            | FileKind::Test
            | FileKind::Ordinary
            | FileKind::Ignored => {}
        }
        whole
    } else if let Some((_, end_kind)) = matched_ending {
        end_kind
    } else {
        FileKind::Ordinary
    };

    FileKindResult { kind, diagnostics }
}

fn ends_with_ascii_ignore_case(haystack: &str, ascii_suffix: &str) -> bool {
    debug_assert!(ascii_suffix.is_ascii());
    let hb = haystack.as_bytes();
    let sb = ascii_suffix.as_bytes();
    hb.len() >= sb.len() && hb[hb.len() - sb.len()..].eq_ignore_ascii_case(sb)
}

fn make_rename_diag(path: &FilePath, fixed_name: &str, msg: String, fix: String) -> Diagnostic {
    let mut diag = Diagnostic::new(
        Code::F001,
        Anchor::File(path.clone()),
        [Arg::Text(msg.into()), Arg::Text(fix.into())],
    );
    if let Some(to) = replace_file_name(path, fixed_name) {
        diag = diag.with_edit(Edit {
            changes: vec![Change::Rename {
                file: path.clone(),
                to,
            }]
            .into(),
            safe: true,
        });
    }
    diag
}

fn replace_file_name(path: &FilePath, new_name: &str) -> Option<FilePath> {
    let s = path.as_str();
    let replaced = match s.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/{new_name}"),
        None => new_name.to_owned(),
    };
    FilePath::new(&replaced).ok()
}
