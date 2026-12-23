//! The declaration a body belongs to, typed by its kind.

use laros_syntax::SyntaxNode;
use laros_syntax::ast::{self, AstNode};

/// A declaration, by what its body holds. [`lower_body`](super::lower_body) and
/// [`lower_signature_body`](super::lower_signature_body) read everything they need from it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BodyOwner {
    /// Its block's last value is its result, unless it returns `void`.
    Function(ast::FunctionDecl),
    /// Its block is markup.
    Component(ast::ComponentDecl),
    /// Its block is markup.
    Page(ast::PageDecl),
    /// Its block is markup.
    Layout(ast::LayoutDecl),
    Store(ast::StoreDecl),
    Test(ast::TestDecl),
    /// A top-level constant: its body is its value.
    Constant(ast::ValueDecl),
    /// Its body is its values and `env` defaults, in written order; its signature body, its
    /// `env` entries' types and their attributes' arguments.
    Config(ast::ConfigDecl),
    /// A top-level statement: an assignment or one value.
    Setup(ast::SetupStmt),
    /// A declaration with no code of its own (a record, a union, an `impl`, a tag, …). Its
    /// body holds only its parameters and type parameters; its signature body, its attribute
    /// arguments, its field defaults and the types it writes.
    Declaration(ast::Item),
}

impl BodyOwner {
    /// The owner a declaration's node is, or `None` for a node that's no declaration.
    #[must_use]
    pub fn cast(node: SyntaxNode) -> Option<Self> {
        Some(match ast::Item::cast(node)? {
            ast::Item::FunctionDecl(decl) => Self::Function(decl),
            ast::Item::ComponentDecl(decl) => Self::Component(decl),
            ast::Item::PageDecl(decl) => Self::Page(decl),
            ast::Item::LayoutDecl(decl) => Self::Layout(decl),
            ast::Item::StoreDecl(decl) => Self::Store(decl),
            ast::Item::TestDecl(decl) => Self::Test(decl),
            ast::Item::ValueDecl(decl) => Self::Constant(decl),
            ast::Item::ConfigDecl(decl) => Self::Config(decl),
            ast::Item::SetupStmt(stmt) => Self::Setup(stmt),
            item @ (ast::Item::RecordDecl(_)
            | ast::Item::UnionDecl(_)
            | ast::Item::NewtypeDecl(_)
            | ast::Item::InterfaceDecl(_)
            | ast::Item::ImplDecl(_)
            | ast::Item::CollectionDecl(_)
            | ast::Item::TagDecl(_)
            | ast::Item::SessionDecl(_)
            | ast::Item::CookieDecl(_)
            | ast::Item::MetricDecl(_)
            | ast::Item::TokensDecl(_)
            | ast::Item::ThemeDecl(_)) => Self::Declaration(item),
        })
    }

    /// The declaration's node.
    #[must_use]
    pub fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::Function(decl) => decl.syntax(),
            Self::Component(decl) => decl.syntax(),
            Self::Page(decl) => decl.syntax(),
            Self::Layout(decl) => decl.syntax(),
            Self::Store(decl) => decl.syntax(),
            Self::Test(decl) => decl.syntax(),
            Self::Constant(decl) => decl.syntax(),
            Self::Config(decl) => decl.syntax(),
            Self::Setup(stmt) => stmt.syntax(),
            Self::Declaration(item) => item.syntax(),
        }
    }

    /// Whether its fields are locals of its signature body: a record's or a collection's.
    pub(super) fn has_fields(&self) -> bool {
        matches!(
            self,
            Self::Declaration(ast::Item::RecordDecl(_) | ast::Item::CollectionDecl(_))
        )
    }
}
