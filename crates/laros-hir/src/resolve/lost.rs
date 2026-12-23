//! Names lost to an error (Compiler → 10. The front end → Scopes inside a body, item 4). A
//! declaration like `mut number = 0` still stands in its scope, and nothing says what it's
//! called. An unknown name there may be that one, so it gets no error of its own: the lost
//! name's error is the one.
//!
//! It may be that one only where the declaration would have been in scope, and only when it's
//! spelled the way such a declaration's name is: a type's starts with a capital letter and a
//! value's doesn't (Lexical structure → Names, rules 4 and 5). So a lost record silences no
//! misspelled value.
//!
//! A declaration the grammar refuses, like `enum Color { … }`, a `record R` in a function or the
//! `T` of `interface Box<T>`, still says its name, so there only a use of that very name is
//! silent. So does an import beside a missing `,`, and a declaration whose name is already
//! another's. A use of the last finds that other, and may mean either.

use laros_base::Name;

use crate::item_tree::ItemKind;

use super::ctx::ResolveCtx;
use super::nearest::{Sort, Wanted, item_sort};

impl ResolveCtx<'_> {
    /// Whether `name`, found nowhere and written as `wanted`, is one an error refused to
    /// declare, or may be one that a declaration or an import it can see has lost. In the type
    /// of a declaration that lacks its value every name may be: `Hello there` may be no
    /// declaration at all.
    pub(super) fn may_be_lost(&self, name: &Name, wanted: Wanted) -> bool {
        let lost = &self.file_scope.lost;
        // An import brings in names of every kind and spelling.
        if self.in_valueless_type || lost.imports || self.is_refused(name) {
            return true;
        }
        let capitalized = name.is_capitalized();
        let is_local = !capitalized && wanted.takes(Sort::Value) && self.sees_a_lost_local();
        let is_type_param = capitalized
            && wanted.takes(Sort::Type)
            && self
                .type_params_in_scope()
                .chain(&self.body.refused_names)
                .any(Name::is_missing);
        is_local
            || is_type_param
            || lost.declarations.iter().any(|&kind| {
                capitalized == is_named_capitalized(kind)
                    && item_sort(kind).is_some_and(|sort| wanted.takes(sort))
            })
    }

    /// Whether an error refused a declaration of `name` that would be in scope here.
    pub(super) fn is_refused(&self, name: &Name) -> bool {
        self.scopes.refuses(name)
            || self.body.refused_names.contains(name)
            || self.file_scope.lost.refused.contains(name)
    }

    /// Whether a value or a function declared in the body, in scope here, has lost its name.
    fn sees_a_lost_local(&self) -> bool {
        self.scopes.lost_a_name()
            || (self.enclosing.sees_body_functions && self.root.lost_function)
            || (self.enclosing.sees_all_body_decls && self.root.lost_any)
    }
}

/// Whether the name of a declaration of `kind` starts with a capital letter.
const fn is_named_capitalized(kind: ItemKind) -> bool {
    match kind {
        ItemKind::Function | ItemKind::Constant | ItemKind::Cookie | ItemKind::Metric => false,
        ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Theme => true,
        // None of these has a name.
        ItemKind::Impl
        | ItemKind::Session
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Test
        | ItemKind::Setup => false,
    }
}
