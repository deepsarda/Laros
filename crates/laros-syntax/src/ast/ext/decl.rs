//! Children that a token tells apart, not their place among children of their type: the
//! types of an `impl`, split at `for`, and of a function type, split at `=>`.

use crate::ast::{AstNode, Attribute, FunctionDecl, FunctionType, ImplDecl, Type};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// The types directly under `node` before the first `split` token, and after it. With no
/// `split`, every type is before it.
fn types_around(node: &SyntaxNode, split: SyntaxKind) -> (Vec<Type>, Option<Vec<Type>>) {
    let mut before = Vec::new();
    let mut after: Option<Vec<Type>> = None;
    for element in node.children_with_tokens() {
        match element {
            SyntaxElement::Token(token) => {
                if token.kind() == split && after.is_none() {
                    after = Some(Vec::new());
                }
            }
            SyntaxElement::Node(child) => {
                if let Some(ty) = Type::cast(child) {
                    after.as_mut().unwrap_or(&mut before).push(ty);
                }
            }
        }
    }
    (before, after)
}

impl ImplDecl {
    /// The interface of `impl Comparable for Version`; `None` for `impl Version`, which
    /// adds the type's own functions.
    #[must_use]
    pub fn interface(&self) -> Option<Type> {
        match types_around(self.syntax(), SyntaxKind::KW_FOR) {
            (before, Some(_)) => before.into_iter().next(),
            (_, None) => None,
        }
    }

    /// The type the functions belong to: the one after `for`, or the only one.
    #[must_use]
    pub fn target(&self) -> Option<Type> {
        match types_around(self.syntax(), SyntaxKind::KW_FOR) {
            (_, Some(after)) => after.into_iter().next(),
            (before, None) => before.into_iter().next(),
        }
    }
}

impl FunctionType {
    /// The parameters' types: the ones before `=>`.
    #[must_use]
    pub fn params(&self) -> Vec<Type> {
        types_around(self.syntax(), SyntaxKind::FAT_ARROW).0
    }

    /// The return type: the one after `=>`.
    #[must_use]
    pub fn return_type(&self) -> Option<Type> {
        types_around(self.syntax(), SyntaxKind::FAT_ARROW)
            .1
            .and_then(|after| after.into_iter().next())
    }
}

/// Whether a function with the attribute `attr` may have a `requires` and a `uses`: a provider or a raw route.
#[must_use]
pub fn gets_a_clause(attr: &str) -> bool {
    matches!(
        attr,
        "identity" | "provides" | "get" | "post" | "put" | "patch" | "delete"
    )
}

impl FunctionDecl {
    /// Whether it may have a `requires` and a `uses`: an exposed function, a raw route or a provider (Clauses, the
    /// table).
    #[must_use]
    pub fn may_have_a_clause(&self) -> bool {
        // Both stand in front of the clauses, and each clause asks.
        let mut before_clauses = self
            .syntax()
            .children_with_tokens()
            .take_while(|it| it.kind() != SyntaxKind::CLAUSE);
        before_clauses.any(|it| {
            it.kind() == SyntaxKind::KW_EXPOSE
                || it
                    .into_node()
                    .and_then(Attribute::cast)
                    .and_then(|attr| attr.name_ref())
                    .is_some_and(|name| gets_a_clause(name.syntax().text().to_string().trim()))
        })
    }

    /// Whether its return type is `void`, so its block's last value is no result.
    #[must_use]
    pub fn returns_void(&self) -> bool {
        let Some(Type::NameType(name)) = self.return_type() else {
            return false;
        };
        name.syntax()
            .children_with_tokens()
            .any(|element| element.kind() == SyntaxKind::KW_VOID)
    }
}
