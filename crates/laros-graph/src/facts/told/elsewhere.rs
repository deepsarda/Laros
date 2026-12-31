//! The errors about code that needs something which its place doesn't have.

use laros_base::Name;
use laros_diagnostics::messages::E007;
use laros_diagnostics::{Diagnostic, Message};
use laros_types::DeclDb;

use crate::body_graph::{Named, NodeKind, ValueNode};
use crate::facts::RunsOnSeed;

use super::Place;

/// The error at `refused`, whose code needs `because` where `from` stands.
pub(super) fn told(
    db: &dyn DeclDb,
    refused: &Place<'_>,
    from: &Place<'_>,
    because: &RunsOnSeed,
) -> Diagnostic {
    let (marked, what) = refused.does(false);
    let does = if refused.id == from.id {
        what.said()
    } else {
        what.which(from.does(false).1.said())
    };
    // It's the whole declaration that runs there, so another place in it would be no better.
    let item = &refused.id.body.item;
    let word = || Name::new(item.kind.word().unwrap_or_default());
    let who = item.name.ident().cloned().unwrap_or_else(word);
    let message: Message = match because {
        RunsOnSeed::SecretEnv(name) => {
            let name = name.clone();
            if from.reads_a_masked_variable(db) {
                E007::MaskedEnv { who, does, name }.into()
            } else {
                E007::Env { who, does, name }.into()
            }
        }
        RunsOnSeed::ServerFile
        | RunsOnSeed::DbCall
        | RunsOnSeed::NodeImport
        | RunsOnSeed::Http
        | RunsOnSeed::ClientFile
        | RunsOnSeed::WorkerFile
        | RunsOnSeed::Dom
        | RunsOnSeed::HttpBrowser
        | RunsOnSeed::Api(_)
        | RunsOnSeed::Package(_)
        | RunsOnSeed::Analytics => unreachable!("no node is seeded with {because:?}"),
    };
    Diagnostic::new(message, refused.anchor(marked))
}

impl Place<'_> {
    fn reads_a_masked_variable(&self, db: &dyn DeclDb) -> bool {
        let NodeKind::Value(ValueNode::Named(Named::Env { config, name })) = &self.node().kind
        else {
            return false;
        };
        let config = db.item(config);
        let variable = config.as_ref().and_then(|it| it.signature.variable(name));
        variable.is_some_and(|it| it.attrs.iter().any(|mark| mark.as_str() == "masked"))
    }
}
