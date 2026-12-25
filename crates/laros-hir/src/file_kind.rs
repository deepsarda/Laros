//! File-kind classification from a project-relative [`FilePath`] alone
//! (Language specification → Modules → File kinds; Compiler → 10. The front end → Name resolution →
//! Imports, the table of where a name is compared).

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Change, Code, Diagnostic, Edit, NoteId,
    messages::{F014, F015, F016, F017, F018, F019, F020, F052},
};

use crate::database_name::{database_name, is_plain_name, plain_name_for};

/// The semantic kind of a project file, determined strictly from its path: a kind of Laros
/// source, or [`FileKind::Ignored`] for every file that isn't one.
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
    /// Not Laros source: a file that doesn't end in `.lr` in any letter case (a binding file,
    /// other TypeScript or JavaScript, a stylesheet, an asset), or a `.lr` file inside
    /// `node_modules/` or a dot-folder outside root `routes/` and `static/`.
    Ignored,
}

impl FileKind {
    /// Whether a file of this kind is Laros source, which the compiler parses and lowers. Every
    /// kind is but [`FileKind::Ignored`].
    #[must_use]
    pub const fn is_laros_source(self) -> bool {
        match self {
            Self::Page
            | Self::Layout
            | Self::NotFound
            | Self::Forbidden
            | Self::RouteServer
            | Self::Server
            | Self::Database
            | Self::Client
            | Self::Worker
            | Self::Component
            | Self::Store
            | Self::Content
            | Self::Test
            | Self::Tokens
            | Self::Config
            | Self::Ordinary => true,
            Self::Ignored => false,
        }
    }

    /// Returns `true` if this file kind runs exclusively on the server (`*.server.lr`, `route.server.lr`, `db/*.lr`).
    #[must_use]
    pub const fn is_server_file(self) -> bool {
        match self {
            Self::Server | Self::RouteServer | Self::Database => true,
            Self::Page
            | Self::Layout
            | Self::NotFound
            | Self::Forbidden
            | Self::Client
            | Self::Worker
            | Self::Component
            | Self::Store
            | Self::Content
            | Self::Test
            | Self::Tokens
            | Self::Config
            | Self::Ordinary
            | Self::Ignored => false,
        }
    }

    /// The one name that a file of this kind has, like `page.lr`, where it goes by its whole name.
    pub(crate) fn whole_name(self) -> Option<&'static str> {
        let mut names = WHOLE_NAMES.iter();
        names
            .find(|whole| whole.kind == self)
            .map(|whole| whole.name)
    }

    /// The ending that gives a file this kind, like `.server.lr`, where one does.
    pub(crate) fn ending(self) -> Option<&'static str> {
        let mut endings = ENDINGS.iter();
        endings
            .find(|&&(_, kind, _)| kind == self)
            .map(|&(ending, ..)| ending)
    }

    /// Whether a file of this kind can be given any other name where it is. One that goes by its whole
    /// name can't, and neither can one in `db/`, which holds no other kind but tests.
    pub(crate) fn takes_any_name(self) -> bool {
        self != Self::Database && self.whole_name().is_none()
    }

    /// Returns `true` if this file is a route entry file (`page.lr`, `layout.lr`, `not-found.lr`, `forbidden.lr`, `route.server.lr`).
    #[must_use]
    pub const fn is_route_file(self) -> bool {
        match self {
            Self::Page | Self::Layout | Self::NotFound | Self::Forbidden | Self::RouteServer => {
                true
            }
            Self::Server
            | Self::Database
            | Self::Client
            | Self::Worker
            | Self::Component
            | Self::Store
            | Self::Content
            | Self::Test
            | Self::Tokens
            | Self::Config
            | Self::Ordinary
            | Self::Ignored => false,
        }
    }
}

/// Output of classifying a file path: its [`FileKind`] and the errors of its name and folder
/// (`F014` to `F020`, and `F052`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileKindResult {
    pub kind: FileKind,
    pub diagnostics: Vec<Diagnostic>,
}

impl FileKindResult {
    /// Whether a file of this kind can't be where it is (`F014` to `F019`). Its error says to move
    /// it or to rename it, and a new name may give it another kind.
    pub(crate) fn is_in_a_wrong_folder(&self) -> bool {
        self.diagnostics.iter().any(|diagnostic| {
            matches!(
                diagnostic.code(),
                Code::F014 | Code::F015 | Code::F016 | Code::F017 | Code::F018 | Code::F019
            )
        })
    }

    /// The path the file is to have, when its name is right but for its letter case (`F020`).
    pub(crate) fn renamed_to(&self) -> Option<&FilePath> {
        let edits = self.diagnostics.iter().filter_map(|d| d.edit.as_ref());
        edits
            .flat_map(|edit| edit.changes.iter())
            .find_map(|change| match change {
                Change::Rename { to, .. } => Some(to),
                Change::Text { .. } => None,
            })
    }
}

/// A kind by its whole name: the name, the kind, and the note naming what the file is ("page.lr
/// is the file of a page").
struct WholeName {
    name: &'static str,
    kind: FileKind,
    is: NoteId,
}

const WHOLE_NAMES: &[WholeName] = &[
    WholeName {
        name: "page.lr",
        kind: FileKind::Page,
        is: NoteId::PageFile,
    },
    WholeName {
        name: "layout.lr",
        kind: FileKind::Layout,
        is: NoteId::LayoutFile,
    },
    WholeName {
        name: "not-found.lr",
        kind: FileKind::NotFound,
        is: NoteId::NotFoundFile,
    },
    WholeName {
        name: "forbidden.lr",
        kind: FileKind::Forbidden,
        is: NoteId::ForbiddenFile,
    },
    WholeName {
        name: "route.server.lr",
        kind: FileKind::RouteServer,
        is: NoteId::RouteFile,
    },
    WholeName {
        name: "tokens.lr",
        kind: FileKind::Tokens,
        is: NoteId::TokensFile,
    },
    WholeName {
        name: "app.config.lr",
        kind: FileKind::Config,
        is: NoteId::ConfigFile,
    },
];

/// A route's whole name, with the notes for its kind in the plural ("pages live under
/// routes/") and for the one file a folder of `routes/` gives it ("the page of /about").
struct RouteName {
    plural: NoteId,
    of_url: NoteId,
}

/// The notes of a route's whole name; `None` for `tokens.lr` and `app.config.lr`.
const fn route_name(kind: FileKind) -> Option<RouteName> {
    let (plural, of_url) = match kind {
        FileKind::Page => (NoteId::PageFiles, NoteId::PageOf),
        FileKind::Layout => (NoteId::LayoutFiles, NoteId::LayoutOf),
        FileKind::NotFound => (NoteId::NotFoundFiles, NoteId::NotFoundOf),
        FileKind::Forbidden => (NoteId::ForbiddenFiles, NoteId::ForbiddenOf),
        FileKind::RouteServer => (NoteId::RouteFiles, NoteId::RouteOf),
        FileKind::Server
        | FileKind::Database
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Test
        | FileKind::Tokens
        | FileKind::Config
        | FileKind::Ordinary
        | FileKind::Ignored => return None,
    };
    Some(RouteName { plural, of_url })
}

/// A kind by its ending, with the note naming what such a file is ("a server file").
const ENDINGS: &[(&str, FileKind, NoteId)] = &[
    (".server.lr", FileKind::Server, NoteId::ServerFile),
    (".client.lr", FileKind::Client, NoteId::ClientFile),
    (".worker.lr", FileKind::Worker, NoteId::WorkerFile),
    (".component.lr", FileKind::Component, NoteId::ComponentFile),
    (".store.lr", FileKind::Store, NoteId::StoreFile),
    (".content.lr", FileKind::Content, NoteId::ContentFile),
    (".test.lr", FileKind::Test, NoteId::TestFile),
];

/// Whether `word` is a file kind's ending, the word before `.lr` in `todos.server.lr`, in any
/// letter case: a path that ends in one names a Laros file without its `.lr`, and has no
/// extension of its own.
#[must_use]
pub(crate) fn is_kind_ending(word: &str) -> bool {
    ENDINGS.iter().any(|(ending, ..)| {
        ending
            .strip_prefix('.')
            .and_then(|ending| ending.strip_suffix(".lr"))
            .is_some_and(|ending| ending.eq_ignore_ascii_case(word))
    })
}

/// Classifies a project-relative [`FilePath`] into its [`FileKind`] and reports the errors of
/// its name and folder: a kind in the wrong folder (`F014` to `F019`), a name in another letter
/// case (`F020`, with a safe `Change::Rename`), and a database file no code can name (`F052`).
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
            F019 {
                file: path_arg(path),
            },
            Anchor::File(path.clone()),
        ));
    }

    // Step 1: Whole-name match (exact case first, then case-insensitive fallback).
    let mut matched_whole: Option<&WholeName> = None;
    let mut emitted_rename = false;
    for whole in WHOLE_NAMES {
        if effective_name == whole.name {
            matched_whole = Some(whole);
            break;
        } else if effective_name.eq_ignore_ascii_case(whole.name) {
            matched_whole = Some(whole);
            emitted_rename = true;
            let isnt = match route_name(whole.kind) {
                Some(route) if in_root_routes => Arg::Note(
                    route.of_url,
                    Box::new([Arg::Text(route_url(parent_segments).into())]),
                ),
                Some(_) | None => Arg::Note(NoteId::FileOf, Box::new([note(whole.is)])),
            };
            diagnostics.push(make_rename_diag(path, whole.name, isnt));
            break;
        }
    }
    let matched_kind = matched_whole.map(|whole| whole.kind);

    // Step 2 & 3: Check endings (exact case first, then UTF-8-safe ASCII byte suffix fallback).
    let mut matched_ending: Option<(&'static str, FileKind, NoteId)> = None;
    if matched_kind.is_none() {
        for &(ending, kind, is) in ENDINGS {
            if effective_name.len() > ending.len() && effective_name.ends_with(ending) {
                matched_ending = Some((ending, kind, is));
                break;
            } else if effective_name.len() > ending.len()
                && ends_with_ascii_ignore_case(effective_name, ending)
            {
                matched_ending = Some((ending, kind, is));
                emitted_rename = true;
                let fixed_name = format!(
                    "{}{}",
                    &effective_name[..effective_name.len() - ending.len()],
                    ending
                );
                diagnostics.push(make_rename_diag(path, &fixed_name, note(is)));
                break;
            }
        }
    }

    // If ONLY the `.lr` extension had wrong casing (not already coalesced into a whole-name/ending rename):
    if ext_wrong_case && !emitted_rename {
        diagnostics.push(make_rename_diag(
            path,
            effective_name,
            note(NoteId::LarosFile),
        ));
    }

    // Resolve final kind respecting folder priority (db/ check + folder validation).
    let kind = if in_root_db {
        // Inside root `db/`: ONLY direct plain `db/<name>.lr` (Database) or `db/<name>.test.lr` (Test).
        let directly_in_db = parent_segments.len() == 1;
        if !directly_in_db {
            diagnostics.push(Diagnostic::new(
                F016 {
                    file: path_arg(path),
                },
                Anchor::File(path.clone()),
            ));
            matched_kind
                .or_else(|| matched_ending.map(|(_, k, _)| k))
                .unwrap_or(FileKind::Database)
        } else if let Some(whole) = matched_whole {
            diagnostics.push(Diagnostic::new(
                F017 {
                    file: path_arg(path),
                    kind: whole.is,
                },
                Anchor::File(path.clone()),
            ));
            whole.kind
        } else if let Some((ending, end_kind, is)) = matched_ending {
            if end_kind == FileKind::Test {
                FileKind::Test
            } else {
                let stem = &effective_name[..effective_name.len() - ending.len()];
                let stem = plain_name_for(stem).unwrap_or_else(|| stem.to_owned());
                diagnostics.push(Diagnostic::new(
                    F018 {
                        file: path_arg(path),
                        kind: is,
                        right: format!("db/{stem}.lr"),
                    },
                    Anchor::File(path.clone()),
                ));
                end_kind
            }
        } else {
            diagnostics.extend(not_a_plain_name(path));
            FileKind::Database
        }
    } else if let Some(whole) = matched_whole {
        // Validate folder requirements for whole-name files: a route's under `routes/`, the
        // project's at its root.
        let misplaced = match route_name(whole.kind) {
            Some(route) if !in_root_routes && !in_root_static => Some(Diagnostic::new(
                F014 {
                    file: whole.name,
                    kind: whole.is,
                    kinds: route.plural,
                    name: path_arg(path),
                },
                Anchor::File(path.clone()),
            )),
            None if !parent_segments.is_empty() && !in_root_static => Some(Diagnostic::new(
                F015 {
                    file: whole.name,
                    kind: whole.is,
                    name: path_arg(path),
                },
                Anchor::File(path.clone()),
            )),
            Some(_) | None => None,
        };
        diagnostics.extend(misplaced);
        whole.kind
    } else if let Some((_, end_kind, _)) = matched_ending {
        end_kind
    } else {
        FileKind::Ordinary
    };

    FileKindResult { kind, diagnostics }
}

/// `F052` for the database file `path`, when what it's called isn't one plain name, so server
/// code can't write it as `db.<name>` (File kinds, folder rule 3).
fn not_a_plain_name(path: &FilePath) -> Option<Diagnostic> {
    let written = database_name(path).filter(|name| !is_plain_name(name))?;
    let fix = match plain_name_for(written) {
        Some(plain) => NoteId::RenameItTo.with([format!("db/{plain}.lr")]),
        None => NoteId::RenameWithNameLetters.into(),
    };
    let message = F052 {
        file: path_arg(path),
        name: Name::new(written),
        fix,
    };
    Some(Diagnostic::new(message, Anchor::File(path.clone())))
}

fn ends_with_ascii_ignore_case(haystack: &str, ascii_suffix: &str) -> bool {
    debug_assert!(ascii_suffix.is_ascii());
    let hb = haystack.as_bytes();
    let sb = ascii_suffix.as_bytes();
    hb.len() >= sb.len() && hb[hb.len() - sb.len()..].eq_ignore_ascii_case(sb)
}

/// A file, as an argument: its path.
fn path_arg(path: &FilePath) -> Arg {
    Arg::At(Anchor::File(path.clone()))
}

/// A note with no holes, as an argument.
fn note(id: NoteId) -> Arg {
    Arg::Note(id, Box::new([]))
}

/// The URL a route's folder answers: its folders under `routes/`, group folders like `(app)`
/// left out (Guide → Routing and layouts).
fn route_url(parent_segments: &[&str]) -> String {
    let mut url = String::new();
    for folder in parent_segments.iter().skip(1) {
        if folder.starts_with('(') && folder.ends_with(')') {
            continue;
        }
        url.push('/');
        url.push_str(folder);
    }
    if url.is_empty() {
        url.push('/');
    }
    url
}

/// `F020` for `path`, whose name is `fixed_name` in another letter case, so it isn't `isnt`,
/// with the rename as a safe edit.
fn make_rename_diag(path: &FilePath, fixed_name: &str, isnt: Arg) -> Diagnostic {
    let mut diag = Diagnostic::new(
        F020 {
            found: path_arg(path),
            right: fixed_name,
            kind: isnt,
        },
        Anchor::File(path.clone()),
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
