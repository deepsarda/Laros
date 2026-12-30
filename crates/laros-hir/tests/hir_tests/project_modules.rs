//! What `db`, `content` and `env` are made from (Compiler → 10. The front end → Name resolution →
//! Imports, item 3): which file is the config file, which entries `env` holds, and which database
//! file `db.<name>` names. Names are compared in exact letter case, and then once more with case
//! ignored, where one match is the file that was meant (the table "Where the name is compared").

use std::collections::BTreeMap;

use laros_base::{FilePath, Name};
use laros_hir::{
    DbLookup, DbModuleInfo, EnvVarInfo, ItemKey, ItemKind, ItemName, ItemTree, ProjectModules,
    lower_item_tree,
};
use laros_syntax::parse_file;

use crate::{config_key, fp};

/// The modules of the project made of `files`, each a path and its text.
fn modules(files: &[(&str, &str)]) -> ProjectModules {
    let trees: BTreeMap<FilePath, ItemTree> = files
        .iter()
        .map(|&(path, text)| {
            let path = fp(path);
            let parsed = parse_file(&path, text);
            assert_eq!(parsed.errors(), &[], "{path}");
            let (tree, _) = lower_item_tree(&path, &parsed.syntax());
            (path, tree)
        })
        .collect();
    let list: Vec<FilePath> = trees.keys().cloned().collect();
    ProjectModules::build(&list, |path| trees.get(path))
}

fn env(config: &ItemKey, entries: &[(&str, bool)]) -> BTreeMap<Name, EnvVarInfo> {
    entries
        .iter()
        .map(|&(name, is_public)| {
            let name = Name::new(name);
            let info = EnvVarInfo {
                config: config.clone(),
                name: name.clone(),
                is_public,
            };
            (name, info)
        })
        .collect()
}

/// A project with nothing but `env` entries.
fn only_env(entries: &[(&str, bool)]) -> ProjectModules {
    ProjectModules {
        env_vars: env(&config_key(), entries),
        ..ProjectModules::default()
    }
}

/// The database file at `file`, reached as `db.<stem>`, with one function `function`.
fn database(file: &str, stem: &str, function: &str) -> (Name, DbModuleInfo) {
    let key = ItemKey {
        file: fp(file),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new(function)),
        nth: 0,
        container: None,
    };
    let info = DbModuleInfo {
        stem: Name::new(stem),
        file: fp(file),
        functions: BTreeMap::from([(Name::new(function), key)]),
    };
    (info.stem.clone(), info)
}

fn only_databases<const N: usize>(files: [(Name, DbModuleInfo); N]) -> ProjectModules {
    ProjectModules {
        db_files: BTreeMap::from(files),
        ..ProjectModules::default()
    }
}

const READ_ALL: &str = "@reads()\nfunction number all() { return 0 }\n";
const READ_ONE: &str = "@reads()\nfunction number one() { return 1 }\n";

/// "Until the rename, the compiler checks the file as what its name was meant to say": a config
/// file spelled in another letter case is the project's, unless one has the exact name.
#[test]
fn a_config_file_in_another_letter_case_counts_only_when_none_has_the_exact_name() {
    let exact = ("app.config.lr", "config { env { string exact } }\n");
    let other = (
        "App.Config.lr",
        "config { env { public string other = \"a\" } }\n",
    );
    let in_other = ItemKey {
        file: fp("App.Config.lr"),
        ..config_key()
    };
    let only_other = ProjectModules {
        env_vars: env(&in_other, &[("other", true)]),
        ..ProjectModules::default()
    };
    assert_eq!(modules(&[other]), only_other);
    assert_eq!(modules(&[other, exact]), only_env(&[("exact", false)]));
    assert_eq!(modules(&[exact, other]), only_env(&[("exact", false)]));
}

#[test]
fn a_project_with_no_config_file_has_no_env_entry() {
    assert_eq!(modules(&[]), ProjectModules::default());
    assert_eq!(
        modules(&[("lib/a.lr", "function number one() { return 1 }\n")]),
        ProjectModules::default()
    );
}

/// Two entries of one name are one name of `env`, the first's: like any name declared twice, the
/// first keeps it, and the second is the error's place.
#[test]
fn an_env_name_written_twice_is_the_first_entrys() {
    assert_eq!(
        modules(&[(
            "app.config.lr",
            "config {\n  env {\n    public string url = \"a\"\n    number url\n    string key\n  }\n}\n",
        )]),
        only_env(&[("url", true), ("key", false)])
    );
    // One entry in the `env` block of a setting, the other in the config's own.
    assert_eq!(
        modules(&[(
            "app.config.lr",
            "config {\n  db { env { string url } }\n  env { public string url = \"a\" }\n}\n",
        )]),
        only_env(&[("url", false)])
    );
}

/// So is a function that a database file declares twice.
#[test]
fn a_database_function_declared_twice_is_the_first_one() {
    let twice = [READ_ALL, READ_ALL].concat();
    let first = database("db/todos.lr", "todos", "all");
    assert_eq!(modules(&[("db/todos.lr", &twice)]), only_databases([first]));
}

/// The extension's own letter case is the file's to fix, by a rename, so `db.todos` names
/// `db/todos.LR` exactly, until a `db/todos.lr` stands beside it.
#[test]
fn a_database_file_whose_extension_is_in_another_letter_case_keeps_its_name() {
    let alone = modules(&[("db/todos.LR", READ_ALL)]);
    let misnamed = database("db/todos.LR", "todos", "all");
    assert_eq!(alone, only_databases([misnamed.clone()]));
    assert_eq!(alone.lookup_db_file("todos"), DbLookup::Exact(&misnamed.1));
    assert_eq!(
        alone.lookup_db_file("Todos"),
        DbLookup::WrongCase(&misnamed.1)
    );

    let both = modules(&[("db/todos.LR", READ_ALL), ("db/todos.lr", READ_ONE)]);
    let named = database("db/todos.lr", "todos", "one");
    assert_eq!(both, only_databases([named.clone()]));
    assert_eq!(both.lookup_db_file("todos"), DbLookup::Exact(&named.1));
}

/// Case ignored, "one match" is the file that was meant. Two are none.
#[test]
fn a_database_name_that_two_files_match_with_case_ignored_names_neither() {
    let project = modules(&[("db/Todos.lr", READ_ALL), ("db/todos.lr", READ_ONE)]);
    let capital = database("db/Todos.lr", "Todos", "all");
    let small = database("db/todos.lr", "todos", "one");
    assert_eq!(project, only_databases([capital.clone(), small.clone()]));
    for (name, found) in [
        ("Todos", DbLookup::Exact(&capital.1)),
        ("todos", DbLookup::Exact(&small.1)),
        ("TODOS", DbLookup::Missing),
        ("todo", DbLookup::Missing),
    ] {
        assert_eq!(project.lookup_db_file(name), found, "{name}");
    }
}

/// Letter case is the same question for a letter outside ASCII.
#[test]
fn a_database_name_is_compared_with_case_ignored_beyond_ascii() {
    let project = modules(&[("db/über.lr", READ_ALL)]);
    let file = database("db/über.lr", "über", "all");
    assert_eq!(project, only_databases([file.clone()]));
    for (name, found) in [
        ("über", DbLookup::Exact(&file.1)),
        ("Über", DbLookup::WrongCase(&file.1)),
        ("ÜBER", DbLookup::WrongCase(&file.1)),
        ("uber", DbLookup::Missing),
    ] {
        assert_eq!(project.lookup_db_file(name), found, "{name}");
    }
}
