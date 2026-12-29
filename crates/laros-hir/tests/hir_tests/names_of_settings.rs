//! What's said of each name in `app.config.lr` that's a setting to another tool, or one of another block, as
//! it reads: "Each sentence itself is written out in full once, in a snapshot of all sentences"
//! (`AGENTS.md`, Mandatory Rules). The names come from the table of settings, so none can be missing.

use std::fmt::Write as _;

use laros_diagnostics::NoSource;
use laros_hir::{BodyOwner, FileKind, SETTINGS, SettingRow, check_config, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
};
use crate::fp;

const THE_NAMES: &str = "\
What the compiler says about a name in `app.config.lr` that isn't a setting where it stands, by its place:

  the names
    What's wrong, here for the first name.
    - What to do: a line for each thing that the reader could have meant.
";

#[test]
fn every_name_of_another_tool_or_another_block_as_it_reads() {
    let mut blocks: Vec<&str> = SETTINGS.iter().map(|row| row.block).collect();
    blocks.dedup();
    let mut text = String::from(THE_NAMES);
    for &block in &blocks {
        let rows = SettingRow::of_block(block);
        let names = rows.flat_map(|row| row.elsewhere.iter().copied());
        push_names(&mut text, "names of other tools", block, names.collect());
    }
    // What stands under `target` are values of it, and no settings.
    let of_others = blocks
        .iter()
        .filter(|block| !["config", "target"].contains(block));
    let of_others = of_others.flat_map(|block| names_in(block)).collect();
    push_names(&mut text, "settings of other blocks", "config", of_others);
    push_names(
        &mut text,
        "settings of `config`",
        "auth",
        names_in("config"),
    );
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!("every_name_that_is_no_setting_where_it_stands", text);
    });
}

fn names_in(block: &str) -> Vec<&'static str> {
    SettingRow::of_block(block).map(|row| row.name).collect()
}

/// Adds what's said of each of `names` in `block`, once for those that it's the same for.
fn push_names(text: &mut String, what: &str, block: &str, names: Vec<&str>) {
    let mut told: Vec<(String, Vec<&str>)> = Vec::new();
    for name in names {
        let said = said_of(name, block).replace(&format!("`{name}`"), "`§`");
        match told.iter_mut().find(|(it, _)| *it == said) {
            Some((_, alike)) if alike.contains(&name) => {}
            Some((_, alike)) => alike.push(name),
            None => told.push((said, vec![name])),
        }
    }
    if !told.is_empty() {
        let _ = writeln!(text, "\n=== {what} in `{block}`");
    }
    for (said, alike) in told {
        let said = said.replace('§', alike[0]);
        let _ = writeln!(text, "\n  {}\n{said}", alike.join(", "));
    }
}

/// The one error at `name` where it's written as a setting of `block`.
fn said_of(name: &str, block: &str) -> String {
    let setting = format!("{name}: 1");
    let settings = match block {
        "config" => setting,
        "Node" | "Vercel" | "Custom" => format!("target: {block}({setting})"),
        "Destination" => {
            format!("destinations {{ a: Destination {{ url: \"https://a.example\", {setting} }} }}")
        }
        "Allow" => format!("contentPolicy {{ a: Allow {{ {setting} }} }}"),
        block => format!("{block} {{ {setting} }}"),
    };
    let path = fp("app.config.lr");
    let src = format!("config {{ {settings} }}\n");
    let parsed = parse_file(&path, &src);
    assert_eq!(parsed.errors(), [], "{src}");
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let (scope, _) = resolve_scope_among(&path, FileKind::Config, &tree, &[], |_| None);
    let item = &tree.items[0];
    let decl = map.item_ptr(&item.key).expect("the config");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    let (body, _) = lower_body_alone(&owner);
    let (signature, _) = lower_signature_alone(&owner);
    let names = resolve_body_alone(&item.key, FileKind::Config, &body, &scope);
    let errors = check_config(item, &body, &signature, &names).errors;
    let [error] = &errors[..] else {
        panic!("one error of {src}, not {errors:?}")
    };
    let mut said = format!("    {}.", error.message.text(&NoSource));
    for line in error.message.help(&NoSource).lines() {
        let _ = write!(said, "\n    - {line}");
    }
    said
}
