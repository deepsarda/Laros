//! A setup statement: a call into a package, with more calls chained onto it or not, or the setting
//! of a field of a package's object, at a file's top level (Declarations → The order of parts, the
//! rules of a setup statement). The grammar takes any chain of calls and any assignment there, and
//! the name it starts with decides: it must be one an import from a package brings in (rules 4 and
//! 5), in a file of a kind whose top level runs (rule 1).
//!
//! What names can't say waits for types: whether the package declares the chain's last call as
//! returning nothing, and what the arguments do (rules 3 to 5).

use laros_base::Name;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::body::{Body, Expr, ExprId, Stmt};
use crate::file_kind::FileKind;
use crate::item_tree::ItemKind;
use crate::scope::{FileBinding, ImportTarget};

use super::ctx::ResolveCtx;
use super::lookup::Place;
use super::{Resolution, ResolveAnchor};

/// Whose the name a setup statement starts with is.
enum Owner {
    /// A package's: the statement's target.
    Package,
    /// Not a package's, as the note says, with what to do with an assignment to it.
    Other { whose: NoteId, assigned: NoteId },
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
            match self.owner_of(head) {
                Owner::Package => {
                    if let Some(file) = takes_no_setup(self.file_kind) {
                        self.report(Code::F041, ResolveAnchor::Stmt(stmt), vec![file]);
                    }
                }
                Owner::Other { whose, assigned } => {
                    let fix = if is_call {
                        NoteId::CallItInside
                    } else {
                        assigned
                    };
                    let args = vec![
                        Arg::Name(name.clone()),
                        Arg::Note(whose, Box::new([])),
                        Arg::Note(fix, Box::new([])),
                    ];
                    self.report(Code::F040, ResolveAnchor::Expr(head), args);
                }
                Owner::Unknown => {}
            }
        }
    }

    /// Whose the name at `head` is, which is resolved.
    fn owner_of(&self, head: ExprId) -> Owner {
        let own = |whose| Owner::Other {
            whose,
            assigned: NoteId::RemoveLine,
        };
        let settable = |whose| Owner::Other {
            whose,
            assigned: NoteId::SetItInside,
        };
        match self.out.expr_resolutions.get(head) {
            Some(Resolution::Item(item)) => match item.kind {
                ItemKind::Function => own(NoteId::YourOwnFunction),
                ItemKind::Constant => settable(NoteId::YourOwnConstant),
                ItemKind::Store => settable(NoteId::YourOwnStore),
                ItemKind::Record
                | ItemKind::Union
                | ItemKind::Newtype
                | ItemKind::Interface
                | ItemKind::Collection => own(NoteId::YourOwnType),
                ItemKind::Component
                | ItemKind::Page
                | ItemKind::Layout
                | ItemKind::Tag
                | ItemKind::Cookie
                | ItemKind::Metric
                | ItemKind::Impl
                | ItemKind::Session
                | ItemKind::Config
                | ItemKind::Tokens
                | ItemKind::Theme
                | ItemKind::Test
                | ItemKind::Setup => own(NoteId::YourOwnDeclaration),
            },
            Some(Resolution::External(binding)) => match binding {
                FileBinding::PackageImport { .. }
                | FileBinding::ImportedNamespace {
                    target: ImportTarget::Package(_) | ImportTarget::PackageStylesheet(_),
                } => Owner::Package,
                FileBinding::BindingFileExport { .. }
                | FileBinding::ImportedNamespace {
                    target: ImportTarget::BindingFile(_),
                } => settable(NoteId::BindingFiles),
                FileBinding::ImportedNamespace {
                    target: ImportTarget::LarosFile { .. },
                } => own(NoteId::YourOwnModule),
                FileBinding::Asset { .. }
                | FileBinding::ImportedNamespace {
                    target: ImportTarget::Asset(..),
                } => own(NoteId::YourOwnAsset),
                FileBinding::LocalItem(_)
                | FileBinding::ImportedItem(_)
                | FileBinding::ImportError => Owner::Unknown,
            },
            Some(Resolution::Std(_)) => own(NoteId::StandardLibrarys),
            // A case of a union this file doesn't know is an unknown name in this place.
            Some(Resolution::CaseWaiting) => own(NoteId::YourOwnCase),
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

/// What a file of `kind` is, when its top level runs nothing, so it takes no setup statement.
fn takes_no_setup(kind: FileKind) -> Option<Arg> {
    let note = |id| Arg::Note(id, Box::new([]));
    let file_of = |id| Arg::Note(NoteId::FileOf, Box::new([note(id)]));
    match kind {
        FileKind::Page
        | FileKind::Layout
        | FileKind::NotFound
        | FileKind::Forbidden
        | FileKind::Component
        | FileKind::Store
        | FileKind::Client
        | FileKind::Worker => None,
        FileKind::Server | FileKind::RouteServer => Some(note(NoteId::ServerFile)),
        FileKind::Database => Some(note(NoteId::DatabaseFile)),
        FileKind::Ordinary => Some(note(NoteId::OrdinaryFile)),
        FileKind::Content => Some(note(NoteId::ContentFile)),
        FileKind::Test => Some(note(NoteId::TestFile)),
        FileKind::Tokens => Some(file_of(NoteId::TokensFile)),
        FileKind::Config => Some(file_of(NoteId::ConfigFile)),
        // Never read as Laros.
        FileKind::Ignored => None,
    }
}
