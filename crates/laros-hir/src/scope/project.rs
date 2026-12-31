//! Project-generated standard modules (`db`, `content`, `env`) (Compiler → 10. The front end → Name resolution → Imports, item 3).

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use laros_base::{FilePath, Name, maybe_grow};
use laros_diagnostics::{Anchor, ItemPart};

use crate::database_name::{database_name, is_plain_name, reached_as, starts_name};
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::{ConfigItem, ItemKey, ItemKind, ItemTree, Setting, Signature};
use crate::settings::SettingRow;

/// Information about one `db/<stem>.lr` module for `db.<stem>.<fn>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DbModuleInfo {
    /// The name `db.<name>` reaches the file by, spelled as the file's name is, or, when that
    /// isn't one plain name (`F052`), the one the file is to have.
    pub stem: Name,
    pub file: FilePath,
    /// The functions this database file declares, by name: each the first of its name, with
    /// the key its item tree gave it.
    pub functions: BTreeMap<Name, ItemKey>,
}

/// Information about one `env` variable declared in `app.config.lr`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvVarInfo {
    /// The `config` that declares it, whose signature has its type.
    pub config: ItemKey,
    pub name: Name,
    pub is_public: bool,
}

/// Project-generated standard modules (`db`, `content`, `env`): the files that hold them, which
/// [`ProjectModules::is_database_file`], [`ProjectModules::is_content_file`] and
/// [`ProjectModules::is_config_file`] pick out of a project, read for the names they declare
/// (Compiler → 10. The front end → Name resolution → Imports, item 3).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ProjectModules {
    /// The database files, each by what its file is called.
    pub db_files: BTreeMap<Name, DbModuleInfo>,
    /// The collections of the project's content files, by name, each with the key its item tree
    /// gave it. A collection's name is unique in the app (API reference → 13.3): of two that
    /// share one, the first by path has it.
    pub collections: BTreeMap<Name, ItemKey>,
    pub env_vars: BTreeMap<Name, EnvVarInfo>,
}

impl ProjectModules {
    /// The folder whose files `db.<name>` reaches.
    pub const DATABASE_FOLDER: &'static str = "db";

    /// The project's config file, whose `env` block `env.<name>` reaches.
    pub const CONFIG_FILE: &'static str = "app.config.lr";

    /// Whether `path` is a database file `db.<name>` reaches: one directly in `db/`. One in a
    /// folder inside it is misplaced (`F016`), and no name reaches it.
    #[must_use]
    pub fn is_database_file(path: &FilePath) -> bool {
        path.parent() == Some(Self::DATABASE_FOLDER)
            && classify_file_kind(path).kind == FileKind::Database
    }

    /// Whether `path` is a content file, which declares collections. It may stand in any folder.
    #[must_use]
    pub fn is_content_file(path: &FilePath) -> bool {
        classify_file_kind(path).kind == FileKind::Content
    }

    /// Whether `path` is the project's config file: [`Self::CONFIG_FILE`], or, until it's
    /// renamed, that name in another letter case. One in a folder is misplaced (`F015`), and
    /// declares nothing.
    #[must_use]
    pub fn is_config_file(path: &FilePath) -> bool {
        path.parent().is_none() && classify_file_kind(path).kind == FileKind::Config
    }

    /// The `env` entries the config file `config` declares, each the first of its name, in the
    /// names' order: moving one, or a slip that left one without its name, changes nothing here.
    #[must_use]
    pub fn env_names(config: &ItemTree) -> Vec<EnvVarInfo> {
        let mut by_name: BTreeMap<&Name, EnvVarInfo> = BTreeMap::new();
        let entries = config.items.iter().flat_map(|item| {
            let entries = item.signature.env_entries().into_iter();
            entries.map(move |entry| (&item.key, entry))
        });
        for (config, entry) in entries.filter(|(_, entry)| !entry.name.is_missing()) {
            by_name.entry(&entry.name).or_insert_with(|| EnvVarInfo {
                config: config.clone(),
                name: entry.name.clone(),
                is_public: entry.is_public,
            });
        }
        by_name.into_values().collect()
    }

    /// The names in the `destinations` of the config file `config`, each of which is a tag, as in
    /// `@writes(stripe)`. `None` where one or all of them are missing, or a setting is none that Laros has.
    #[must_use]
    pub fn destination_names(config: &ItemTree) -> Option<BTreeSet<Name>> {
        let mut names = BTreeSet::new();
        for item in &config.items {
            let Signature::Config { items } = &item.signature else {
                continue;
            };
            for block in settings(items) {
                if SettingRow::find("config", block.key.text()?)?.name == "destinations" {
                    // With a `:` in front, which is an error, it's a value and holds none of its names.
                    block.items.first()?;
                    for destination in settings(&block.items) {
                        names.insert(Name::new(destination.key.text()?));
                    }
                }
            }
        }
        Some(names)
    }

    /// The addresses in the `redirects` of the config file `config`, each with its place. One that's written twice, which
    /// is an error (`F048`), is in here once.
    #[must_use]
    pub fn redirects(config: &ItemTree) -> Vec<(&str, Anchor)> {
        let mut out = BTreeMap::new();
        for item in &config.items {
            let Signature::Config { items } = &item.signature else {
                continue;
            };
            let blocks = numbered(items, 0).filter(|(_, it)| it.key.text() == Some("redirects"));
            for (n, redirect) in blocks.flat_map(|(n, block)| numbered(&block.items, n + 1)) {
                let Some(address) = redirect.key.text() else {
                    continue;
                };
                out.entry(address).or_insert_with(|| Anchor::Item {
                    item: item.key.clone(),
                    part: ItemPart::Setting(n),
                });
            }
        }
        out.into_iter().collect()
    }

    /// The project's modules, from its database and content files, sorted by path, each with its
    /// items, and the config file's [`Self::env_names`]. A file of another kind adds nothing.
    pub fn new<'a>(
        files: impl IntoIterator<Item = (&'a FilePath, &'a ItemTree)>,
        env_names: &[EnvVarInfo],
    ) -> Self {
        let mut out = Self {
            env_vars: env_names
                .iter()
                .map(|env| (env.name.clone(), env.clone()))
                .collect(),
            ..Self::default()
        };
        for (path, tree) in files {
            if Self::is_database_file(path) {
                out.add_database_file(path, tree);
            } else if Self::is_content_file(path) {
                for (name, collection) in first_of_each_name(tree, ItemKind::Collection) {
                    out.collections.entry(name).or_insert(collection);
                }
            }
        }
        out
    }

    /// The project's modules from every file of the project, sorted by path, and each one's
    /// items: what the query database works out by reading only the files that matter.
    pub fn build<'a>(
        file_list: &[FilePath],
        mut item_tree_of: impl FnMut(&FilePath) -> Option<&'a ItemTree>,
    ) -> Self {
        let config = file_list
            .iter()
            .find(|path| path.as_str() == Self::CONFIG_FILE)
            .or_else(|| file_list.iter().find(|path| Self::is_config_file(path)));
        let env_names = config
            .and_then(&mut item_tree_of)
            .map(Self::env_names)
            .unwrap_or_default();
        let files: Vec<(&FilePath, &ItemTree)> = file_list
            .iter()
            .filter(|path| Self::is_database_file(path) || Self::is_content_file(path))
            .filter_map(|path| Some((path, item_tree_of(path)?)))
            .collect();
        Self::new(files, &env_names)
    }

    /// Adds the functions `db.<name>` reaches in the database file at `path`. Of two files whose
    /// names differ only in the letter case of `.lr`, the later in path order, the one spelled
    /// `.lr`, has the name.
    fn add_database_file(&mut self, path: &FilePath, tree: &ItemTree) {
        let (Some(name), Some(stem)) = (database_name(path), reached_as(path)) else {
            return;
        };
        self.db_files.insert(
            Name::new(name),
            DbModuleInfo {
                stem,
                file: path.clone(),
                functions: first_of_each_name(tree, ItemKind::Function).collect(),
            },
        );
    }

    /// The database file `db.<name>` names: the one spelled exactly so, or else a misnamed one
    /// that is to have the name (`F052`), or else the one file whose name is `name` in another letter case. That one is an error where the name is
    /// written, which is the code's to fix, so the lookup hands back the file that was meant
    /// (Compiler → 10. The front end → Name resolution → Imports, the table of where a name is
    /// compared). Two files that differ from `name` only in letter case name neither.
    #[must_use]
    pub fn lookup_db_file(&self, name: &str) -> DbLookup<'_> {
        if let Some(info) = self.db_files.get(name) {
            return DbLookup::Exact(info);
        }
        if let Some(info) = self
            .db_files
            .values()
            .find(|info| info.stem.as_str() == name)
        {
            return DbLookup::Exact(info);
        }
        // Compared as the files' own paths are, so every place that compares a name with a
        // file's agrees on what another letter case is.
        let Ok(written) = FilePath::new(&format!("{}/{name}.lr", Self::DATABASE_FOLDER)) else {
            return DbLookup::Missing;
        };
        let mut in_other_case = self
            .db_files
            .values()
            .filter(|info| info.file.eq_ignore_case(&written));
        match (in_other_case.next(), in_other_case.next()) {
            (Some(only), None) => DbLookup::WrongCase(only),
            _ => DbLookup::Missing,
        }
    }

    /// Whether `written` is what a misnamed database file is called (`F052`), or the start of it
    /// up to a character no name holds, as `order` is of `db/order-items.lr`.
    pub(crate) fn starts_a_misnamed_file(&self, written: &str) -> bool {
        self.db_files
            .range::<str, _>((Bound::Included(written), Bound::Unbounded))
            .map(|(name, _)| name.as_str())
            .take_while(|name| name.starts_with(written))
            .any(|name| starts_name(written, name) && !is_plain_name(name))
    }
}

/// The settings among `items`.
fn settings(items: &[ConfigItem]) -> impl Iterator<Item = &Setting> {
    items.iter().filter_map(|item| match item {
        ConfigItem::Setting(setting) => Some(setting),
        ConfigItem::Env(_) | ConfigItem::StrayEnv(_) => None,
    })
}

/// The settings among `items`, each with its number in the config, as [`ItemPart::Setting`] counts them. The first one
/// has the number `first`.
fn numbered(items: &[ConfigItem], first: u32) -> impl Iterator<Item = (u32, &Setting)> {
    let mut next = first;
    settings(items).map(move |setting| {
        let n = next;
        next += count(setting);
        (n, setting)
    })
}

/// How many settings `setting` is, those that are nested in it included.
fn count(setting: &Setting) -> u32 {
    maybe_grow(|| 1 + settings(&setting.items).map(count).sum::<u32>())
}

/// The declarations of `kind` at the top of `tree`, each the first of its name.
fn first_of_each_name(
    tree: &ItemTree,
    kind: ItemKind,
) -> impl Iterator<Item = (Name, ItemKey)> + '_ {
    tree.items
        .iter()
        .filter(move |item| item.kind() == kind && item.key.nth == 0 && !item.name.is_missing())
        .map(|item| (item.name.clone(), item.key.clone()))
}

/// Result of looking up a database file name under `db.<name>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbLookup<'a> {
    /// `db/<name>.lr`, in exact letter case, or the file that is to be renamed to it.
    Exact(&'a DbModuleInfo),
    /// The one file whose name is the written one in another letter case. Its `stem` is the real
    /// spelling: an error at the written name, whose fix writes the stem there.
    WrongCase(&'a DbModuleInfo),
    /// No file, or several that differ from the name only in letter case.
    Missing,
}
