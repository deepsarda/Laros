//! The names a name found nowhere could have meant, for its "Did you mean" line: the names in
//! scope of the same kind (Compiler → 12. Diagnostics → A nearest name: every "Did you mean"
//! line, "each caller hands the rule the name written and the names it could have meant, of
//! the same kind"). A type is offered types, a tag in markup components and stores, and a name
//! in code values, stores and modules.

use laros_base::Name;
use laros_diagnostics::nearest_name;

use crate::body::TypeRef;
use crate::item_tree::ItemKind;
use crate::scope::{AssetKind, FileBinding};
use crate::std_lib::{StdKind, std_names};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::Namespace;

/// What a name found nowhere was written as, which decides what it could have meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wanted {
    /// A name in code: offered the names code reads, values and modules (`math`, the reserved
    /// `t`), never a type or a component.
    Value,
    /// The head of a member in code (`numbr.parse(t)`): offered those, and types too, since a
    /// type's own members are reached through its name (`number.parse`, `Shape.Circle`).
    ValueHead,
    /// A type: offered types.
    Type,
    /// The head of a dotted type (`Strpe.Checkout.Session`): offered modules and imports.
    TypeHead,
    /// A tag in markup: offered components and stores.
    Component,
}

/// What a name in scope is, as far as which of those it can be offered for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sort {
    Value,
    Type,
    Component,
    /// A store: a value in code (`Theme.mode`), and an element in markup, since a store is
    /// rendered like a component (Declarations → Stores, rule 1: `<Theme mode="dark">`).
    Store,
    /// A standard library module, or a whole module imported with `import * as`.
    Module,
    /// A name imported from a package or a binding file, whose kind the front end can't see:
    /// a value, a type, or a namespace of either.
    Foreign,
}

impl Wanted {
    /// What a name found nowhere in `namespace` was written as. What's `next` after a value says
    /// whether it heads a member (`mth.floor`); a type's own segments say whether it's dotted.
    pub(super) fn of(
        ctx: &ResolveCtx<'_>,
        namespace: Namespace<'_>,
        anchor: ResolveAnchor,
    ) -> Self {
        match namespace {
            Namespace::Value { next } if next.member().is_some() => Self::ValueHead,
            Namespace::Value { .. } | Namespace::CasePattern { qualified: false } => Self::Value,
            // `Shape.Circle`: the head must be a type.
            Namespace::CasePattern { qualified: true } => Self::Type,
            Namespace::Type if is_dotted(ctx, anchor) => Self::TypeHead,
            Namespace::Type | Namespace::IsTarget => Self::Type,
            Namespace::Component => Self::Component,
        }
    }

    pub(super) const fn takes(self, sort: Sort) -> bool {
        match self {
            Self::Value => matches!(
                sort,
                Sort::Value | Sort::Store | Sort::Module | Sort::Foreign
            ),
            Self::ValueHead => matches!(
                sort,
                Sort::Value | Sort::Store | Sort::Type | Sort::Module | Sort::Foreign
            ),
            Self::Type => matches!(sort, Sort::Type | Sort::Foreign),
            Self::TypeHead => matches!(sort, Sort::Module | Sort::Foreign),
            Self::Component => matches!(sort, Sort::Component | Sort::Store),
        }
    }
}

fn is_dotted(ctx: &ResolveCtx<'_>, anchor: ResolveAnchor) -> bool {
    let ResolveAnchor::TypeRef(id) = anchor else {
        return false;
    };
    matches!(&ctx.body.types[id], TypeRef::Named { path, .. } if path.segments.len() > 1)
}

impl ResolveCtx<'_> {
    /// The nearest name in scope to `name` of the kind `wanted` takes: the body's, the file's
    /// and the standard library's. Collected only when a name resolves to nothing.
    pub(super) fn nearest_name_of_kind(&self, name: &Name, wanted: Wanted) -> Option<Name> {
        let mut candidates: Vec<&str> = Vec::new();
        if wanted.takes(Sort::Value) {
            candidates.extend(self.values_in_body().map(Name::as_str));
        }
        if wanted.takes(Sort::Type) {
            let named = self
                .type_params_in_scope()
                .filter(|name| !name.is_missing());
            candidates.extend(named.map(Name::as_str));
        }
        // What a declaration the grammar refuses would have declared, once it's written as its
        // error says: a type or a value, by its spelling.
        let refused = self
            .scopes
            .refused_names()
            .chain(&self.body.refused_names)
            .chain(&self.file_scope.lost.refused)
            .filter(|name| !name.is_missing())
            .filter(|name| {
                wanted.takes(if name.is_capitalized() {
                    Sort::Type
                } else {
                    Sort::Value
                })
            });
        candidates.extend(refused.map(Name::as_str));
        let file = self
            .file_scope
            .bindings
            .iter()
            .filter(|(_, binding)| binding_sort(binding).is_some_and(|sort| wanted.takes(sort)))
            .map(|(name, _)| name.as_str());
        candidates.extend(file);
        let std = std_names(self.std_scope)
            .filter(|&(_, kind)| wanted.takes(std_sort(kind)))
            .map(|(std_name, _)| std_name);
        candidates.extend(std);
        nearest_name(name.as_str(), candidates).map(Name::new)
    }

    /// The names of the values and the functions that the body declares and that are in scope.
    pub(super) fn values_in_body(&self) -> impl Iterator<Item = &Name> {
        let functions = self
            .enclosing
            .sees_body_functions
            .then(|| self.root.functions.keys())
            .into_iter()
            .flatten();
        let all = self
            .enclosing
            .sees_all_body_decls
            .then(|| self.root.all.keys())
            .into_iter()
            .flatten();
        self.scopes.visible_names().chain(functions).chain(all)
    }
}

fn binding_sort(binding: &FileBinding) -> Option<Sort> {
    match binding {
        FileBinding::LocalItem(key) | FileBinding::ImportedItem(key) => item_sort(key.kind),
        FileBinding::ImportedNamespace { .. } => Some(Sort::Module),
        FileBinding::BindingFileExport { .. } | FileBinding::PackageImport { .. } => {
            Some(Sort::Foreign)
        }
        // An SVG imports as a component; every other asset as a value (Imports, rule 11).
        FileBinding::Asset {
            kind: AssetKind::Svg,
            ..
        } => Some(Sort::Component),
        FileBinding::Asset {
            kind: AssetKind::Image | AssetKind::MediaOrBinary,
            ..
        } => Some(Sort::Value),
        // An import that failed names nothing to offer.
        FileBinding::ImportError => None,
    }
}

/// What a declaration of `kind` is, or `None` for one that puts no name in the file's scope.
pub(super) const fn item_sort(kind: ItemKind) -> Option<Sort> {
    match kind {
        ItemKind::Function
        | ItemKind::Constant
        | ItemKind::Tag
        | ItemKind::Cookie
        | ItemKind::Metric => Some(Sort::Value),
        ItemKind::Store => Some(Sort::Store),
        // A test renders a page or a layout as a tag: `render(<Todos />)`.
        ItemKind::Component | ItemKind::Page | ItemKind::Layout => Some(Sort::Component),
        ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Collection => Some(Sort::Type),
        ItemKind::Impl
        | ItemKind::Session
        | ItemKind::Config
        | ItemKind::Tokens
        | ItemKind::Theme
        | ItemKind::Test
        | ItemKind::Setup => None,
    }
}

const fn std_sort(kind: StdKind) -> Sort {
    match kind {
        StdKind::Api => Sort::Value,
        StdKind::Type => Sort::Type,
        StdKind::Component => Sort::Component,
        StdKind::Module => Sort::Module,
    }
}
