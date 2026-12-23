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
use super::nearest::Wanted;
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
    /// Checks the setup statement this body is, once its names are resolved.
    pub(super) fn check_setup_statement(&mut self) {
        let body = self.body;
        for &stmt in &body.blocks[body.root].stmts {
            let (target, is_call) = if let Stmt::Assign { target, .. } = body.stmts[stmt] {
                (target, false)
            } else if let Stmt::Expr(call) = body.stmts[stmt]
                && let Expr::Call { callee, .. } = body.exprs[call]
            {
                (callee, true)
            } else {
                continue;
            };
            let Some((head, name, member)) = head_of(body, target) else {
                continue;
            };
            match self.owner_of(head, name, member) {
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

    /// Whose `name` is, the one at `head`. A capitalized name found nowhere may be a union's
    /// case in other code, which waits for its type. No case is a setup statement's target, so
    /// here it's a case of the file's own unions, or an unknown name.
    fn owner_of(&mut self, head: ExprId, name: &Name, member: Option<&Name>) -> Owner {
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
            Some(Resolution::CaseWaiting) if self.names_own_case(name) => own(NoteId::YourOwnCase),
            Some(Resolution::CaseWaiting) => {
                let wanted = match member {
                    Some(_) => Wanted::ValueHead,
                    None => Wanted::Value,
                };
                let at = ResolveAnchor::Expr(head);
                if !self.report_replaced_js(name, member, at) {
                    let args = vec![Arg::Name(name.clone())];
                    self.report_unknown_name(Code::F007, args, name, wanted, at);
                }
                self.out.expr_resolutions.insert(head, Resolution::Unknown);
                Owner::Unknown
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

/// The name `target` starts with, `Chart` in `Chart.defaults.font.size`, with its expression and
/// the name written straight after it. The grammar starts every target with a name, followed by
/// fields and indexes, and by the calls a last one is chained onto.
fn head_of(body: &Body, target: ExprId) -> Option<(ExprId, &Name, Option<&Name>)> {
    let mut at = target;
    let mut member = None;
    loop {
        if let Expr::Path(path) = &body.exprs[at] {
            return Some((at, path.segments.first()?, member));
        } else if let Expr::Field { base, name, .. } = &body.exprs[at] {
            (at, member) = (*base, Some(name));
        } else if let Expr::Index { base, .. } | Expr::Call { callee: base, .. } = &body.exprs[at] {
            (at, member) = (*base, None);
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
