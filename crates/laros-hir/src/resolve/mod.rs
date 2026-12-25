//! `body_resolution` and `resolve_signature_body` (Language specification → Declarations →
//! Scope; Compiler → 10. The front end → Name resolution → Scopes inside a body).
//!
//! Every structure here is 100% position-free (referencing only HIR arena IDs and
//! `ItemKey`s) so comment/whitespace edits backdate cleanly in Salsa.

mod anchor;
mod attribute;
mod call_graph;
mod called_statement;
mod ctx;
mod elsewhere;
mod expr;
mod field_name;
mod foreign_type;
mod init_order;
mod kept;
mod lookup;
mod lost;
mod member;
mod misnamed_db_file;
mod misspelled_keyword;
mod model;
mod nearest;
mod pat;
mod provided;
mod setup;
mod signature;
mod stmt;
mod type_params;
mod words;

use laros_diagnostics::{BodyPart, BodyRef};

use crate::body::Body;
use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind};
use crate::scope::{FileScope, ProjectNames};
use crate::std_lib::StdScope;

use ctx::ResolveCtx;
use misspelled_keyword::Leaves;

pub use called_statement::calls_of_statements;
pub use elsewhere::{MissingName, UsedAs, with_imports};
pub(crate) use kept::kept_bodies;
pub use model::{BodyResolution, ProjectMember, Resolution, ResolveAnchor};
pub use nearest::NamesToOffer;
pub use provided::provided_names;
pub use signature::{resolve_signature_body, resolve_signature_body_in_project};

/// What a declaration's body is, as far as resolving and classifying it goes: decided once,
/// here, for every query that needs it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BodyContext {
    /// In tests: the body of a `test` block, or any declaration of a `.test.lr` file
    /// (Modules → Imports, rule 14).
    pub(crate) in_test: bool,
    /// What the body sees of the standard library: the test helpers in a test, and the records
    /// only a setting takes in the config's block.
    pub(crate) std_scope: StdScope,
    /// A component, page, layout or store: a body that runs once per instance, whose
    /// functions see each other in any order (Scope, rule 2).
    pub(crate) component_body: bool,
}

impl BodyContext {
    pub(crate) fn new(item_kind: ItemKind, file_kind: FileKind) -> Self {
        let in_test = item_kind == ItemKind::Test || file_kind == FileKind::Test;
        Self {
            in_test,
            std_scope: if item_kind == ItemKind::Config {
                StdScope::Config
            } else if in_test {
                StdScope::Test
            } else {
                StdScope::Code
            },
            component_body: item_kind.has_component_body(),
        }
    }
}

/// Resolves every name inside `body` against `file_scope` and the standard library. What the
/// rest of the project settles, like the members of `db`, stays unresolved:
/// [`resolve_body_in_project`] resolves that too.
#[must_use]
pub fn resolve_body(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
) -> BodyResolution {
    resolve(item, file_kind, body, file_scope, None)
}

/// Resolves every name inside `body` like [`resolve_body`], and through `project` the members of
/// `db`, `content`, `env` and a Laros file imported whole, segment by segment.
#[must_use]
pub fn resolve_body_in_project(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
    project: &dyn ProjectNames,
) -> BodyResolution {
    resolve(item, file_kind, body, file_scope, Some(project))
}

fn resolve(
    item: &ItemKey,
    file_kind: FileKind,
    body: &Body,
    file_scope: &FileScope,
    project: Option<&dyn ProjectNames>,
) -> BodyResolution {
    let context = BodyContext::new(item.kind, file_kind);
    let at = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let mut ctx = ResolveCtx::new(at, body, file_scope, file_kind, project);
    ctx.with_own_type_params(|ctx| {
        ctx.in_scope(|ctx| {
            // A parameter's type is resolved with the signature body, which holds it.
            for &local in &body.params {
                ctx.declare_local(local);
            }
            if context.component_body {
                ctx.resolve_component_root(body.root);
            } else if item.kind == ItemKind::Function {
                ctx.leaving(Leaves::function(), |ctx| {
                    ctx.resolve_nested_block(body.root)
                });
            } else if item.kind == ItemKind::Constant {
                ctx.resolve_value_body(body.root);
            } else if item.kind == ItemKind::Setup {
                ctx.resolve_setup_statement();
            } else {
                ctx.resolve_nested_block(body.root);
            }
        });
    });

    if context.component_body {
        ctx.check_initializer_order();
    }
    ctx.out
}
