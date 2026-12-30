//! The names a name found nowhere could have meant, for its "Did you mean" line: the names in
//! scope of the same kind (Compiler → 12. Diagnostics → A nearest name: every "Did you mean"
//! line, "each caller hands the rule the name written and the names it could have meant, of
//! the same kind"). A type is offered types, a tag in markup components and stores, and a name
//! in code values, stores and modules.
//!
//! A file with a thousand unknown names among a thousand declared ones shouldn't compare each with
//! each. So the file's own names are sorted once, for all its bodies ([`NamesToOffer`]). A body's
//! change with every statement, so those are compared one by one, up to a number no body written
//! by hand comes near ([`MOST_COMPARED`]).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{NearestName, SortedNames};

use crate::body::{LocalOrigin, TypeRef};
use crate::item_tree::ItemKind;
use crate::scope::{AssetKind, FileBinding, FileScope};
use crate::std_lib::{CurrencyId, StdKind, lookup_std, std_names};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::{Namespace, Place};
use super::words::is_type_of_another_language;

/// What a name found nowhere was written as, which decides what it could have meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wanted {
    /// A name in code: offered the names code reads, values and modules (`math`, the reserved
    /// `t`), never a type or a component.
    Value,
    /// The head of a member in code (`numbr.parse(t)`): offered those, and types too, since a
    /// type's own members are reached through its name (`number.parse`, `Shape.Circle`).
    ValueHead,
    /// What a line gives a value to, `widht = 5`: offered what the body itself holds. No function and
    /// nothing of the file's can get one, and a new variable is meant as often as a misspelled one.
    Changed,
    /// The tag of a `@reads` or a `@writes`: offered tags.
    Tag,
    /// A type: offered types.
    Type,
    /// A type that a `uses` clause names: offered types and stores, since a component names a
    /// store it reads there (Declarations → Stores, rule 3: `uses Theme`).
    Used,
    /// The head of a dotted type (`Strpe.Checkout.Session`): offered modules and imports.
    TypeHead,
    /// A tag in markup: offered components and stores.
    Component,
}

/// What a name in scope is, as far as which of those it can be offered for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Sort {
    Value,
    /// A `tag`, the one thing a `@reads` or a `@writes` names.
    Tag,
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
            Namespace::Value { next, .. } if next.member().is_some() => Self::ValueHead,
            Namespace::Value {
                place: Place::Tag, ..
            } => Self::Tag,
            Namespace::Value { next, .. } if ctx.assigned_at(anchor, next).is_some() => {
                Self::Changed
            }
            Namespace::Value { .. } | Namespace::CasePattern { qualified: false } => Self::Value,
            // `Shape.Circle`: the head must be a type.
            Namespace::CasePattern { qualified: true } => Self::Type,
            Namespace::Type if is_dotted(ctx, anchor) => Self::TypeHead,
            Namespace::Type if ctx.in_uses_clause => Self::Used,
            Namespace::Type | Namespace::IsTarget { .. } => Self::Type,
            Namespace::Component => Self::Component,
        }
    }

    pub(super) const fn takes(self, sort: Sort) -> bool {
        match self {
            Self::Value => matches!(
                sort,
                Sort::Value | Sort::Tag | Sort::Store | Sort::Module | Sort::Foreign
            ),
            Self::ValueHead => matches!(
                sort,
                Sort::Value | Sort::Tag | Sort::Store | Sort::Type | Sort::Module | Sort::Foreign
            ),
            Self::Changed => matches!(sort, Sort::Value),
            Self::Tag => matches!(sort, Sort::Tag),
            Self::Type => matches!(sort, Sort::Type | Sort::Foreign),
            Self::Used => matches!(sort, Sort::Type | Sort::Store | Sort::Foreign),
            Self::TypeHead => matches!(sort, Sort::Module | Sort::Foreign),
            Self::Component => matches!(sort, Sort::Component | Sort::Store),
        }
    }
}

fn is_dotted(ctx: &ResolveCtx<'_>, anchor: ResolveAnchor) -> bool {
    let ResolveAnchor::TypeSegment { ty: id, .. } = anchor else {
        return false;
    };
    matches!(&ctx.body.types[id], TypeRef::Named { path, .. } if path.segments.len() > 1)
}

/// What a file's declarations and imports offer a name found nowhere. Every body of the file asks
/// the same, so it's made once for all of them, and only when one has such a name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NamesToOffer {
    /// The names, by what they are.
    by_sort: BTreeMap<Sort, SortedNames>,
    /// Whether one of them is a union, whose cases such a name may be.
    has_union: bool,
}

impl NamesToOffer {
    /// What the names in `scope` offer.
    #[must_use]
    pub fn of(scope: &FileScope) -> Self {
        let mut names: BTreeMap<Sort, Vec<Name>> = BTreeMap::new();
        for (name, binding) in &scope.bindings {
            if let Some(sort) = binding_sort(binding) {
                names.entry(sort).or_default().push(name.clone());
            }
        }
        for name in scope.lost.refused.iter().filter(|name| !name.is_missing()) {
            let sort = refused_sort(name);
            names.entry(sort).or_default().push(name.clone());
        }
        Self {
            by_sort: names
                .into_iter()
                .map(|(sort, names)| (sort, SortedNames::from_iter(names)))
                .collect(),
            has_union: scope.unions().next().is_some(),
        }
    }
}

/// How many of its own names a body's errors are compared with before the rest offer nothing:
/// enough for a thousand errors among a thousand names, which no body written by hand has.
const MOST_COMPARED: usize = 1_000_000;

impl ResolveCtx<'_> {
    /// The file's names, sorted for a search. Its other bodies share them.
    fn names_of_file(&self) -> &NamesToOffer {
        self.names_of_file
            .get_or_init(|| self.project.names_to_offer(self.file_scope))
    }

    /// Whether the file declares or imports a union.
    pub(super) fn knows_a_union(&self) -> bool {
        self.names_of_file().has_union
    }

    /// The nearest name in scope to `name` of the kind `wanted` takes: the body's, the file's
    /// and the standard library's. Collected only when a name resolves to nothing.
    ///
    /// Past [`MOST_COMPARED`] it's none, rather than one of the file's when the body has a nearer
    /// one.
    pub(super) fn nearest_name_of_kind(&mut self, name: &Name, wanted: Wanted) -> Option<Name> {
        if self.names_compared >= MOST_COMPARED {
            return None;
        }
        let mut of_body = self.names_of_body(wanted);
        if wanted == Wanted::Tag {
            // A destination of the config file is a tag too.
            let destinations = self.project.destination_names();
            of_body.extend(destinations.iter().flat_map(|names| names.iter().cloned()));
        }
        let found = {
            let mut search = NearestName::to(name.as_str());
            search.look_at(of_body.iter().map(Name::as_str));
            if self.expects_currency {
                search.look_at(CurrencyId::all().map(|it| -> &str { it.name() }));
            }
            if wanted != Wanted::Changed {
                let of_file = self.names_of_file().by_sort.iter();
                for (_, names) in of_file.filter(|&(&sort, _)| wanted.takes(sort)) {
                    search.look_through(names);
                }
                if !(wanted.takes(Sort::Type) && is_type_of_another_language(name)) {
                    let std = std_names(self.std_scope);
                    let std = std.filter(|&(name, kind)| wanted.takes(std_sort(name, kind)));
                    search.look_at(std.map(|(name, _)| name));
                }
            }
            search.found().map(Name::new)
        };
        self.names_compared += of_body.len();
        found
    }

    /// Whether the type `name` at `anchor` is none, though a value or a module has that name: `todo t = load()`
    /// means `Todo`, and `todo` is a function. `a is owner` compares with no value either. Of a capitalized name, or
    /// one before a `.`, type checking tells.
    pub(super) fn is_only_a_value(&self, name: &Name, anchor: ResolveAnchor) -> bool {
        let wanted = Wanted::of(self, Namespace::Type, anchor);
        if name.is_capitalized() || wanted == Wanted::TypeHead || self.is_type_param(name) {
            return false;
        }
        let sort = match self.file_scope.bindings.get(name) {
            Some(binding) => binding_sort(binding),
            None => {
                lookup_std(name.as_str(), self.std_scope).map(|id| std_sort(id.name(), id.kind()))
            }
        };
        sort.is_some_and(|sort| !wanted.takes(sort))
    }

    /// The names of the kind `wanted` takes that are the body's own.
    fn names_of_body(&self, wanted: Wanted) -> Vec<Name> {
        let mut candidates: Vec<Name> = Vec::new();
        if wanted == Wanted::Changed {
            let held = self.scopes.visible().filter(|&(_, local)| {
                !matches!(self.body.locals[local].origin, LocalOrigin::Function)
            });
            candidates.extend(held.map(|(name, _)| name.clone()));
        } else if wanted.takes(Sort::Value) {
            candidates.extend(self.values_in_body().cloned());
        }
        if wanted.takes(Sort::Type) {
            let named = self
                .type_params_in_scope()
                .filter(|name| !name.is_missing());
            candidates.extend(named.cloned());
        }
        let refused = self
            .scopes
            .refused_names()
            .chain(self.refused_in_head.iter().copied())
            .filter(|name| !name.is_missing() && wanted.takes(refused_sort(name)));
        candidates.extend(refused.cloned());
        candidates
    }

    /// The names of the values and the functions that the body declares and that are in scope.
    fn values_in_body(&self) -> impl Iterator<Item = &Name> {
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

/// What a declaration of `name` that the grammar refuses would have declared, once it's written as
/// its error says: a type or a value, by its spelling.
fn refused_sort(name: &Name) -> Sort {
    if name.is_capitalized() {
        Sort::Type
    } else {
        Sort::Value
    }
}

/// What the name that `binding` stands for is.
pub(super) fn binding_sort(binding: &FileBinding) -> Option<Sort> {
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
        ItemKind::Function | ItemKind::Constant | ItemKind::Cookie | ItemKind::Metric => {
            Some(Sort::Value)
        }
        ItemKind::Tag => Some(Sort::Tag),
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

/// What the library's `name` is. The table lists some of its types as `api`, like `Markup` and `Request`: those that
/// start with a capital.
fn std_sort(name: &str, kind: StdKind) -> Sort {
    match kind {
        StdKind::Api if name.starts_with(char::is_uppercase) => Sort::Type,
        StdKind::Api => Sort::Value,
        StdKind::Type => Sort::Type,
        StdKind::Component => Sort::Component,
        StdKind::Module => Sort::Module,
    }
}
