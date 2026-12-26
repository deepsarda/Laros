//! A setup statement: a call into a package, with more calls chained onto it or not, or the setting
//! of a field of a package's object, at a file's top level (Declarations → The order of parts, the
//! rules of a setup statement). The grammar takes any chain of calls and any assignment there, and
//! the name it starts with decides: it must be one an import from a package brings in (rules 4 and
//! 5), in a file of a kind whose top level runs (rule 1).
//!
//! What names can't say waits for types: whether the package declares the chain's last call as
//! returning nothing, and what the arguments do (rules 3 to 5).

use laros_base::Name;
use laros_diagnostics::messages::S072;
use laros_syntax::runs_on_a_server;

use crate::body::{Body, Expr, ExprId, Stmt};
use crate::file_kind::FileKind;
use crate::item_tree::ItemKind;
use crate::scope::{FileBinding, ImportTarget};

use super::ctx::ResolveCtx;
use super::lookup::Place;
use super::{Resolution, ResolveAnchor};

/// Whose the name a setup statement starts with is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    /// A package's: the statement's target.
    Package,
    /// A variable at the top of this file or another one.
    Variable,
    /// Anything else's.
    Other,
    /// Nothing says, or the name's own error is the one.
    Unknown,
}

impl ResolveCtx<'_> {
    /// Resolves the names of the setup statement this body is, then checks whose the one it starts
    /// with is.
    pub(super) fn resolve_setup_statement(&mut self) {
        let body = self.body;
        for &stmt in &body.blocks[body.root].stmts {
            let (target, is_call) = if let Stmt::Assign { target, .. } = body.stmts[stmt] {
                (target, false)
            } else if let Stmt::Expr(call) = body.stmts[stmt]
                && let Expr::Call { callee, .. } = body.exprs[call]
            {
                (callee, true)
            } else {
                self.resolve_stmt(stmt);
                continue;
            };
            let start = head_of(body, target);
            self.caseless = start.map(|(head, _)| (head, Place::Target));
            self.resolve_stmt(stmt);
            let Some((head, name)) = start else {
                continue;
            };
            let at = ResolveAnchor::Stmt(stmt);
            match self.owner_of(head) {
                Owner::Package if takes_setup(self.file_kind) => {}
                Owner::Package => self.report(S072::Package {}, at),
                Owner::Variable if head == target && !is_call => {
                    let name = name.clone();
                    self.report(S072::ChangedVariable { name }, ResolveAnchor::Expr(head));
                }
                Owner::Variable | Owner::Other => {
                    if runs_on_a_server(&self.at.item.file) {
                        self.report(S072::ToDoOnTheServer {}, at);
                    } else {
                        self.report(S072::ToDo {}, at);
                    }
                }
                Owner::Unknown => {}
            }
        }
    }

    /// Whose the name at `head` is, which is resolved.
    fn owner_of(&self, head: ExprId) -> Owner {
        match self.out.expr_resolutions.get(head) {
            Some(Resolution::Item(item)) if item.kind == ItemKind::Constant => Owner::Variable,
            Some(Resolution::External(binding)) => match binding {
                FileBinding::PackageImport { .. }
                | FileBinding::ImportedNamespace {
                    target: ImportTarget::Package(_) | ImportTarget::PackageStylesheet(_),
                } => Owner::Package,
                FileBinding::BindingFileExport { .. } => Owner::Variable,
                FileBinding::ImportedNamespace {
                    target:
                        ImportTarget::BindingFile(_)
                        | ImportTarget::LarosFile { .. }
                        | ImportTarget::Asset(..),
                }
                | FileBinding::Asset { .. } => Owner::Other,
                FileBinding::LocalItem(_)
                | FileBinding::ImportedItem(_)
                | FileBinding::ImportError => Owner::Unknown,
            },
            // A case of a union this file doesn't know is an unknown name in this place.
            Some(Resolution::Item(_) | Resolution::Std(_) | Resolution::CaseWaiting) => {
                Owner::Other
            }
            Some(
                Resolution::Local(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::Currency(_)
                | Resolution::FieldWaiting
                | Resolution::Unknown,
            )
            | None => Owner::Unknown,
        }
    }
}

/// The name `target` starts with, `Chart` in `Chart.defaults.font.size`, and its expression. The
/// grammar starts the target of an assignment or of a setup statement with a name, followed by
/// fields and indexes, and by the calls a last one is chained onto.
pub(super) fn head_of(body: &Body, target: ExprId) -> Option<(ExprId, &Name)> {
    let mut at = target;
    loop {
        if let Expr::Path(path) = &body.exprs[at] {
            return Some((at, path.segments.first()?));
        } else if let Expr::Field { base, .. }
        | Expr::Index { base, .. }
        | Expr::Call { callee: base, .. } = &body.exprs[at]
        {
            at = *base;
        } else {
            return None;
        }
    }
}

/// Whether a file of `kind` runs in the browser, so that a package can be set up at its top. In
/// `tokens.lr` and `app.config.lr` the parser refuses whatever stands beside their one block.
const fn takes_setup(kind: FileKind) -> bool {
    match kind {
        FileKind::Page
        | FileKind::Layout
        | FileKind::NotFound
        | FileKind::Forbidden
        | FileKind::Component
        | FileKind::Store
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Tokens
        | FileKind::Config
        | FileKind::Ignored => true,
        FileKind::Server
        | FileKind::RouteServer
        | FileKind::Database
        | FileKind::Ordinary
        | FileKind::Content
        | FileKind::Test => false,
    }
}
