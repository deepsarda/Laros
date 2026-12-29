//! The check of a config against the [table](super::SETTINGS), without types: its names and its values
//! (`docs/errors.md`, "The config file"). "A setting is a value, not code" (Guide → Rules for the config
//! file), so little waits for type checking: what Vite's plugins are, and whether a type of the app's fits where
//! its variable goes.

mod report;
mod together;
mod value;

use std::collections::HashMap;

use laros_diagnostics::words::Topic;
use laros_diagnostics::{
    Anchor, BodyPart, BodyRef, Diagnostic, ItemPart, Message,
    messages::{G002, G003},
};

use crate::body::{Body, Expr, ExprId, Stmt, StmtId};
use crate::item_tree::{ConfigItem, EnvEntry, Item, SettingKey, Signature};
use crate::resolve::BodyResolution;

use self::report::{At, setting};
use self::together::Written;
use super::{SettingRow, Takes};

/// What the check of a config found.
#[derive(Debug, Clone, Default)]
pub struct ConfigCheck {
    pub errors: Vec<Diagnostic>,
    /// The values that the check has settled. What name lookup said of one, that nothing of that name
    /// is declared, is no error, or no second one.
    pub settled: Vec<Anchor>,
}

/// Checks the config `item`, whose block is `body` and whose signature body is `signature`
/// (which holds the `env` entries' written types).
#[must_use]
pub fn check_config(
    item: &Item,
    body: &Body,
    signature: &Body,
    resolution: &BodyResolution,
) -> ConfigCheck {
    let mut check = Check {
        block: BodyRef {
            item: item.key.clone(),
            part: BodyPart::Block,
        },
        variables: item.signature.env_entries(),
        unfound: resolution
            .diagnostics
            .iter()
            .filter(|error| !says_where_a_setting_goes(error))
            .map(|error| (&error.anchor, error))
            .collect(),
        body,
        signature,
        resolution,
        next: 0,
        out: ConfigCheck::default(),
    };
    let written = check.settings(&body.blocks[body.root].stmts, "config");
    check.together("config", &written, At::Part(ItemPart::Word));
    if let Signature::Config { items } = &item.signature {
        check.variables(items, Some(("config", Takes::Block)), &mut 0);
    }
    check.out
}

/// Whether `error` is about a name like `process.env`, whose row says how a config has it. That's more
/// than what the setting takes.
fn says_where_a_setting_goes(error: &Diagnostic) -> bool {
    let row = error.message.row();
    row.is_some_and(|row| row.row().topic == Topic::Config)
}

struct Check<'a> {
    block: BodyRef,
    variables: Vec<&'a EnvEntry>,
    /// Where name lookup has an error that the check may take the place of.
    unfound: HashMap<&'a Anchor, &'a Diagnostic>,
    body: &'a Body,
    signature: &'a Body,
    resolution: &'a BodyResolution,
    /// The number of the next setting, as [`ItemPart::Setting`] counts them.
    next: u32,
    out: ConfigCheck,
}

/// What a value is for: a row, and the name that a message calls it by.
#[derive(Clone, Copy)]
struct For<'a> {
    row: &'static SettingRow,
    name: &'a str,
}

impl<'a> Check<'a> {
    /// Checks the settings `stmts`, which stand in `block`, each by itself, and gives them back.
    fn settings(&mut self, stmts: &'a [StmtId], block: &str) -> Vec<Written<'a>> {
        let body = self.body;
        let mut written = Vec::new();
        for &stmt in stmts {
            if let Stmt::EnvDefault { name, value } = &body.stmts[stmt] {
                self.env_default(name, *value);
            }
            let Stmt::Setting { key, value, nested } = &body.stmts[stmt] else {
                continue; // the default of a variable of `env`
            };
            let n = self.count();
            let (at, value) = (setting(n), *value);
            written.extend(key.text().map(|name| Written { name, at, value }));
            let row = key
                .text()
                .and_then(|name| Some((name, self.row(block, name, at)?)));
            match row {
                Some((name, row)) => {
                    self.setting(For { row, name }, row.takes, (n, key), value, nested);
                }
                None => self.pass(value, nested),
            }
        }
        written
    }

    /// Reports the variables that don't stand in the `env` block of `config`, once for each block:
    /// one in a block of its own at its name, and an `env` in another block at that word. `items` are
    /// what `block` holds: the name that the table has for it, and what it takes. It's `None` for one
    /// that has its own error. `next` counts the variables before them. One with no name has nothing to
    /// point at, and has its error from the parser.
    fn variables(
        &mut self,
        items: &[ConfigItem],
        block: Option<(&'static str, Takes)>,
        next: &mut u32,
    ) {
        let mut is_said = false;
        for item in items {
            let (message, at): (Message, _) = match (item, block) {
                (ConfigItem::Setting(setting), _) => {
                    let inner = block.and_then(|block| block_in(block, setting.key.text()?));
                    laros_base::maybe_grow(|| self.variables(&setting.items, inner, next));
                    continue;
                }
                (_, None | Some((_, Takes::EnvBlock)))
                | (ConfigItem::Env(_), Some(("config", _))) => {
                    *next += 1;
                    continue;
                }
                (ConfigItem::StrayEnv(entry), _) if entry.name.is_missing() => {
                    *next += 1;
                    continue;
                }
                (ConfigItem::Env(_), _) => (G002::EnvBlock {}.into(), ItemPart::EnvBlockOf(*next)),
                (ConfigItem::StrayEnv(entry), _) => {
                    let name = entry.name.as_str();
                    (G002::Variable { name }.into(), ItemPart::Env(*next))
                }
            };
            *next += 1;
            if !is_said {
                is_said = true;
                self.report(message, At::Part(at));
            }
        }
    }

    /// Checks the setting `n`, which writes `key`: its `value`, or what's `nested` in its block.
    fn setting(
        &mut self,
        to: For<'a>,
        takes: Takes,
        (n, key): (u32, &SettingKey),
        value: Option<ExprId>,
        nested: &'a [StmtId],
    ) {
        let body = self.body;
        let (name, example) = (to.name, to.row.example);
        match (takes, value) {
            (Takes::Block, None) => {
                let written = self.settings(nested, to.row.name);
                self.together(to.row.name, &written, setting(n));
            }
            (Takes::WithNames(each), None) => {
                for &stmt in nested {
                    if let Stmt::Setting { key, value, nested } = &body.stmts[stmt] {
                        let n = self.count();
                        match key.text() {
                            Some(name) => {
                                let to = For { row: to.row, name };
                                self.setting(to, *each, (n, key), *value, nested);
                            }
                            None => self.pass(*value, nested),
                        }
                    }
                }
            }
            (Takes::Block | Takes::WithNames(_) | Takes::EnvBlock, Some(value)) => {
                self.settle_all(value);
                if let Expr::Map(_) | Expr::EmptyBraces = body.exprs[value] {
                    self.colon_before_a_block(to, n, At::Expr(value));
                } else {
                    self.report(G003::ValueForABlock { name, example }, At::Expr(value));
                }
            }
            (_, Some(value)) => self.value(to, takes, value),
            (Takes::EnvBlock, None) => {
                if matches!(key, SettingKey::Name(_)) {
                    self.colon_before_a_block(to, n, setting(n)); // `env: { … }`
                } else {
                    // `"env" { … }`: a word of the block, and no setting's name.
                    let message = G003::Value {
                        name,
                        takes: "a block, with no quotes around its name",
                        example,
                    };
                    self.report(message, setting(n));
                }
                self.pass(None, nested);
            }
            (_, None) => {
                self.report_value(to, takes, setting(n));
                self.pass(None, nested);
            }
        }
    }

    /// The number of the setting that's read next.
    fn count(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }

    /// Passes over the `value` and the `nested` settings of one that has its error, which it counts.
    /// What they take isn't known, so neither is whether a name in them is wrong.
    fn pass(&mut self, value: Option<ExprId>, nested: &[StmtId]) {
        let body = self.body;
        if let Some(value) = value {
            self.settle_all(value);
        }
        laros_base::maybe_grow(|| {
            for &stmt in nested {
                if let Stmt::Setting { value, nested, .. } = &body.stmts[stmt] {
                    self.count();
                    self.pass(*value, nested);
                }
            }
        });
    }
}

/// The block called `name` in `block`, both by what the table calls them and what they take. `None` for
/// one that isn't in the table, ships later or takes no block.
fn block_in(block: (&'static str, Takes), name: &str) -> Option<(&'static str, Takes)> {
    let (block, takes) = block;
    if let Takes::WithNames(each) = takes {
        return Some((block, *each));
    }
    let row = SettingRow::find(block, name).filter(|row| !row.is_later())?;
    matches!(
        row.takes,
        Takes::Block | Takes::WithNames(_) | Takes::EnvBlock
    )
    .then_some((row.name, row.takes))
}
