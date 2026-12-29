//! The table of settings against API reference → 17. Configuration, setting by setting, read from
//! `docs/design.md`: the same settings, defaults and versions in both, and no error at what either
//! of them writes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use laros_db::{DbLocate, LarosDb, front_end_diagnostics, parse};
use laros_diagnostics::{Code, Locate};
use laros_docs::{Entry, choose_entry, design_doc_examples, read_design_doc};
use laros_hir::{SETTINGS, SettingDefault, SettingRow, SettingStatus, Takes};

use crate::project::file_path;
use crate::whole_files::{line_of, marked_lines};

/// The document's tables of settings: the text each comes after, and the block its rows stand in.
const TABLES: [(&str, &str); 16] = [
    ("### 17.1 General", "config"),
    ("### 17.3 Data and services", "config"),
    ("### 17.4 Sign-in and pages", "config"),
    ("### 17.5 Build and budgets", "config"),
    ("### 17.7 The runtime's own text", "runtimeText"),
    ("##### `Destination`", "Destination"),
    ("##### `Allow`", "Allow"),
    ("error: serverFiles names", "observability"),
    ("#### `offline { enabled, fallback }`", "offline"),
    ("#### `push { contact, publicKey", "push"),
    ("#### `app { … }`, the setting", "app"),
    ("### 18.1 Targets", "target"),
    ("**`Vercel`'s option.**", "Vercel"),
    ("**`Node`'s options**", "Node"),
    ("**`Custom`'s options.**", "Custom"),
    // Last, since `locales` and `navigation` are here for their later fields.
    ("### 17.6 Later settings", "config"),
];

/// The settings that the chapter describes in a sentence, and that sentence's words.
const IN_A_SENTENCE: [(&str, &str); 20] = [
    ("config.env", "#### `env { … }`"),
    ("plural.count", "The first argument is the count"),
    ("plural.zero", "`zero`, `one`, `two`, `few`, `many`"),
    ("plural.one", "`zero`, `one`, `two`, `few`, `many`"),
    ("plural.two", "`zero`, `one`, `two`, `few`, `many`"),
    ("plural.few", "`zero`, `one`, `two`, `few`, `many`"),
    ("plural.many", "`zero`, `one`, `two`, `few`, `many`"),
    ("plural.other", "`other:` is required"),
    ("Memory.limit", "**`Memory(limit:)`**"),
    ("Redis.url", "**`Redis(url)`**"),
    ("Cdn.purgeByTag", "`Cdn(purgeByTag: boolean)`"),
    ("Bearer.value", "`Bearer(value)`"),
    ("Basic.user", "`Basic(user:, password:)`"),
    ("Basic.password", "`Basic(user:, password:)`"),
    ("Header.name", "`Header(name:, value:)`"),
    ("Header.value", "`Header(name:, value:)`"),
    ("Query.name", "**`Query(name:, value:)`**"),
    ("Query.value", "**`Query(name:, value:)`**"),
    (
        "Breaker.failures",
        "`Breaker { failures: 5, cooldown: 30s }`",
    ),
    (
        "Breaker.cooldown",
        "`Breaker { failures: 5, cooldown: 30s }`",
    ),
];

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The texts in backticks of `cell`.
fn code_of(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}

/// The cells of the table's row `line`.
fn cells(line: &str) -> Vec<&str> {
    let inside = line.trim().trim_start_matches('|').trim_end_matches('|');
    inside.split('|').map(str::trim).collect()
}

/// `name { a, b }`, `name(a:, b:)` or `name:` as its name and the names in it.
fn names_in(code: &str) -> (&str, Vec<&str>) {
    let is_name = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    let (name, inside) = code.split_once([' ', '(', ':']).unwrap_or((code, ""));
    let inside = inside.trim_matches(['{', '}', ')', ' ']).split(", ");
    let inside = inside.map(|s| s.trim_end_matches(':'));
    (name, inside.filter(|s| is_name(s)).collect())
}

/// Every setting of the document's tables as `block.name`, with its default and whether it's later.
fn documented(spec: &str) -> BTreeMap<String, (String, bool)> {
    let mut found = BTreeMap::new();
    for (after, block) in TABLES {
        let from = &spec[spec.find(after).unwrap_or_else(|| panic!("no {after}"))..];
        let is_row = |line: &&str| line.starts_with('|');
        // A table of an API's facts has an empty header, and is no table of settings.
        let mut tables = from.split("\n\n").filter(|part| is_row(part));
        let table = tables.find(|table| !cells(table.lines().next().unwrap_or(""))[0].is_empty());
        let mut rows = table.expect("a table").lines().take_while(is_row);
        let header = cells(rows.next().expect("a header"));
        let defaults = header.iter().position(|cell| *cell == "Default");
        for row in rows.skip(1) {
            let row = row.replace("**", "").replace("\\|", "or");
            let cells = cells(&row);
            let default = defaults.map_or("", |n| cells[n]);
            let later = after.contains("Later") || cells.last() == Some(&"later");
            let needed = matches!(default, "Required" | "None: required")
                || (block == "Custom" && !cells[0].contains("proxies"));
            let written = default.starts_with('`').then(|| code_of(default)[0]);
            let own = match written {
                Some(text) => text,
                None if needed => "required",
                None => "none",
            };
            let mut add = |block: &str, name: &str, default: &str| {
                found
                    .entry(format!("{block}.{name}"))
                    .or_insert((String::from(default), later));
            };
            if let Some((owner, field)) = cells[0].split_once("'s ") {
                add(code_of(owner)[0], code_of(field)[0], own);
                continue;
            }
            // `serverFiles.path(name)` is what code calls, no setting.
            for code in code_of(cells[0]).into_iter().filter(|c| !c.contains('.')) {
                let (name, fields) = names_in(code);
                // These have a table of their own for their fields.
                let elsewhere = ["offline", "observability"].contains(&name);
                for field in &fields {
                    let in_braces = written.and_then(|text| {
                        let (_, rest) = text.split_once(&format!("{field}: "))?;
                        rest.split([',', ' ']).next()
                    });
                    if block == "config" && !elsewhere {
                        add(name, field, in_braces.unwrap_or(own));
                    }
                }
                let holds_others = !fields.is_empty() || block == "target";
                // `locales { supported }` ships later, and `locales` doesn't.
                add(block, name, if holds_others { "none" } else { own });
            }
        }
    }
    found
}

fn as_lines(settings: BTreeMap<String, (String, bool)>) -> Vec<String> {
    settings
        .into_iter()
        .map(|(name, (default, later))| {
            format!("{name}: {default}{}", if later { ", later" } else { "" })
        })
        .collect()
}

#[test]
fn the_table_of_settings_and_the_document_have_the_same_settings_defaults_and_versions() {
    let spec = read_design_doc(&workspace()).expect("the document");
    let mut documented = documented(&spec);
    let is_target = |name: &String, later: bool| name.starts_with("target.") && !later;
    let targets: Vec<String> = documented
        .iter()
        .filter(|(name, (_, later))| is_target(name, *later))
        .map(|(name, _)| String::from(&name["target.".len()..]))
        .collect();
    let target = SettingRow::find("config", "target").expect("a row for `target`");
    let Takes::OneOf(offered) = target.takes else {
        panic!("`target` takes one of the targets, not {:?}", target.takes);
    };
    // One with settings of its own is listed as `Node(…)`.
    let mut offered: Vec<&str> = offered.iter().map(|case| names_in(case).0).collect();
    offered.sort_unstable();
    assert_eq!(offered, targets);
    documented.retain(|name, (_, later)| !is_target(name, *later));

    let mut table = BTreeMap::new();
    for row in SETTINGS {
        let name = format!("{}.{}", row.block, row.name);
        if let Some((_, words)) = IN_A_SENTENCE.iter().find(|(prose, _)| *prose == name) {
            assert!(spec.contains(words), "the document has no {words} any more");
            continue;
        }
        let default = match row.default {
            SettingDefault::Is(text) => text,
            SettingDefault::Required | SettingDefault::Leading => "required",
            SettingDefault::Nothing => "none",
        };
        let later = row.status == SettingStatus::Later;
        table.insert(name, (String::from(default), later));
    }
    let (table, documented) = (as_lines(table), as_lines(documented));
    let only = |of: &[String], other: &[String]| -> Vec<String> {
        let missing = of.iter().filter(|line| !other.contains(line));
        missing.cloned().collect()
    };
    assert_eq!(
        (only(&table, &documented), only(&documented, &table)),
        (vec![], vec![]),
        "what only the table says, and what only the document says"
    );
}

/// The errors about settings in the config file `text`, each with its line. The other names in it,
/// like its variables, stand elsewhere in the document.
fn errors_in(text: &str) -> Vec<(usize, Code, String)> {
    let mut db = LarosDb::default();
    db.set_file(file_path("app.config.lr"), text);
    let file = db.laros_file(&file_path("app.config.lr"));
    let file = file.expect("a `.lr` file is Laros source");
    let marked = marked_lines(&parse(&db, file).syntax(), text);
    let locate = DbLocate::new(&db);
    front_end_diagnostics(&db, file)
        .iter()
        .filter(|d| d.code().as_str().starts_with('G') || d.code() == Code::S190)
        .map(|d| {
            let at = locate.range(&d.anchor).expect("an error in the file");
            let said = d.message.text(&locate);
            (line_of(text, at.start().into()), d.code(), said)
        })
        .filter(|(line, ..)| !marked.contains(line))
        .collect()
}

#[test]
fn no_config_block_of_the_document_has_an_error_about_a_setting() {
    let extracted = design_doc_examples(&workspace()).expect("the document");
    let mut blocks = 0;
    let mut wrong = Vec::new();
    for example in extracted.examples.iter().filter(|e| !e.is_later()) {
        let code = &example.code;
        let text = match choose_entry(code) {
            Entry::ConfigEntries => format!("config {{\n{code}\n}}\n"),
            _ if code.lines().any(|line| line.starts_with("config {")) => code.clone(),
            Entry::File | Entry::Body | Entry::MatchArms | Entry::Content => continue,
        };
        blocks += 1;
        for error in errors_in(&text) {
            wrong.push(format!("{} {error:?}\n{text}", example.start_line));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(
        blocks >= 25,
        "the document printed 25 config blocks, and has {blocks}"
    );
}

/// A message tells the reader to write it.
#[test]
fn the_example_of_each_setting_has_no_error() {
    let mut wrong = Vec::new();
    for row in SETTINGS {
        // `observability { export: tracing }` names a destination.
        let around = if row.example.contains("tracing") {
            "destinations { tracing: Destination { url: \"https://otlp.example\" } }"
        } else {
            ""
        };
        let config = format!("config {{\n{around}\n{}\n}}\n", row.example);
        for (_, code, said) in errors_in(&config) {
            // The example of a later setting is that setting.
            if !(code == Code::G004 && row.is_later()) {
                wrong.push(format!("{}: {code:?} {said}", row.example));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
