//! What a `config` writes, read from its typed node: its settings, nested ones included, and
//! its `env` entries, in written order. Its signature body and the places of its parts are read
//! through here, so all of them count the parts alike, and as its
//! [`Signature`](super::Signature) lists them.

use laros_syntax::ast::{self, AstNode};

/// One thing a `config` writes.
pub(crate) enum ConfigPart {
    Setting(ast::ConfigEntry),
    Env(ast::EnvDecl),
}

/// Every setting and `env` entry of `config` in written order, a setting before what's nested
/// in it.
pub(crate) fn config_parts(config: &ast::ConfigDecl) -> Vec<ConfigPart> {
    let mut parts = Vec::new();
    // The nodes still to read in each open setting, the config's own first: settings nest as
    // deep as the parser lets brackets nest.
    let mut open = vec![config.syntax().children()];
    while let Some(nodes) = open.last_mut() {
        let Some(node) = nodes.next() else {
            open.pop();
            continue;
        };
        if let Some(entry) = ast::ConfigEntry::cast(node.clone()) {
            parts.push(ConfigPart::Setting(entry));
            open.push(node.children());
        } else if let Some(block) = ast::EnvBlock::cast(node) {
            parts.extend(block.env_decls().map(ConfigPart::Env));
        }
    }
    parts
}

/// Every `env` entry of `config`, in the order of
/// [`Signature::env_entries`](super::Signature::env_entries).
pub(crate) fn env_decls(config: &ast::ConfigDecl) -> Vec<ast::EnvDecl> {
    config_parts(config)
        .into_iter()
        .filter_map(|part| match part {
            ConfigPart::Env(entry) => Some(entry),
            ConfigPart::Setting(_) => None,
        })
        .collect()
}
