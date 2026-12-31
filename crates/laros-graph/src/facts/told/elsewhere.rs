//! The errors about code that needs something which its place doesn't have.

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::E007;
use laros_diagnostics::{Diagnostic, Message};
use laros_types::{DeclDb, package_saved_in};

use crate::body_graph::{Callee, Named, NodeKind, ValueNode};
use crate::facts::RunsOnSeed;
use crate::facts::written::Marks;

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
        RunsOnSeed::DbCall if from.saves_data(db) => E007::DatabaseSave { who, does }.into(),
        RunsOnSeed::DbCall => E007::Database { who, does }.into(),
        RunsOnSeed::ServerFile if from.calls_a_function_of_a_file() => {
            E007::ServerFunction { who, does }.into()
        }
        RunsOnSeed::ServerFile => E007::ServerValue { who, does }.into(),
        RunsOnSeed::Package(function) => {
            let package = package_saved_in(&function.file).unwrap_or_default();
            let package = Name::new(package);
            let places = db.package_places(&function.file);
            let needs = places.browser.as_ref().and_then(|it| it.needs.first());
            if let Some(needs) = needs {
                let needs = Name::new(needs);
                E007::Package {
                    who,
                    package,
                    needs,
                    does,
                }
                .into()
            } else {
                E007::PackageByFiles { who, package, does }.into()
            }
        }
        RunsOnSeed::NodeImport
        | RunsOnSeed::Http
        | RunsOnSeed::ClientFile
        | RunsOnSeed::WorkerFile
        | RunsOnSeed::Dom
        | RunsOnSeed::HttpBrowser
        | RunsOnSeed::Api(_)
        | RunsOnSeed::Analytics => unreachable!("no node is seeded with {because:?}"),
    };
    Diagnostic::new(message, refused.anchor(marked))
}

impl Place<'_> {
    /// Whether it calls one that stands by itself, and isn't a constant or a method.
    fn calls_a_function_of_a_file(&self) -> bool {
        matches!(&self.node().kind, NodeKind::Call(Callee::Item(item))
            if item.kind == ItemKind::Function && item.container.is_none())
    }

    /// Whether it calls a function of the project with a `@writes`.
    fn saves_data(&self, db: &dyn DeclDb) -> bool {
        matches!(&self.node().kind, NodeKind::Call(Callee::Item(item))
            if !Marks::on(db, item).writes.is_empty())
    }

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
