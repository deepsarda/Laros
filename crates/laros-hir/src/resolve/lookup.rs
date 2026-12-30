//! Name lookup: the lexical walk for values, the one global lookup every namespace shares, and
//! the one report for a name that resolves to nothing (Front end → Scopes inside a body,
//! rules 1, 2 and 4).

use laros_base::Name;
use laros_diagnostics::{
    Arg,
    messages::{F006, F055},
};

use crate::body::{ExprId, LocalId};
use crate::scope::FileBinding;
use crate::std_lib::{lookup_std, lookup_std_component};

use super::ctx::ResolveCtx;
use super::nearest::Wanted;
use super::scopes::Upcoming;
use super::words::{is_laros_case, is_word};
use super::{Resolution, ResolveAnchor};

/// Where a name is looked up. Each namespace's order is spelled out in
/// [`ResolveCtx::resolve_global`] and [`ResolveCtx::report_unresolved`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Namespace<'n> {
    /// A value: a path expression's head, a `mock` target's head. `next` is what's written after
    /// it, and `place` where it stands.
    Value { next: Next<'n>, place: Place },
    /// The head of a case pattern's path; `qualified` when more segments follow
    /// (`Shape.Circle`), so the head must be a type.
    CasePattern { qualified: bool },
    /// A component tag (`<TodoItem />`).
    Component,
    /// A type reference's head.
    Type,
    /// The bare name on the right of `is`: a type, or a union case written without its fields
    /// (Expressions → is, rule 1).
    IsTarget,
}

/// What's written after a value's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Next<'n> {
    /// `.` and the name `name`, like `max` in `Math.max`, which is the expression `dotted`.
    Member { name: &'n Name, dotted: ExprId },
    /// The arguments of a call, or the name stands where only a function can: it's the target
    /// of a `mock`.
    Arguments,
    /// The string that the name is the tag of: `f"hi {name}"`.
    Text,
    /// Anything else: the name is a value on its own.
    Other,
}

/// Where a value's name stands, as far as that rules out a union's case whatever its [`Next`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    /// Anywhere else: a case can stand there.
    Any,
    /// The tag of a `@reads` or a `@writes`: only a `tag` can.
    Tag,
    /// Before a `[`, since a case holds no items, or the function in `@shared(paths: articlePaths())`,
    /// which gives a list.
    List,
    /// What an assignment sets, what a setup statement starts with, or the function that a `mock`
    /// replaces. A case of the file's own there is a mistake with a message of its own, whatever its name.
    Target,
}

impl<'n> Next<'n> {
    /// Whether a union's case can stand before it. Nothing is a member of a case, so before a `.`
    /// stands the union's name (`Shape.Circle`), and before a string its tag, a function's.
    pub(super) const fn may_follow_a_case(self) -> bool {
        match self {
            Self::Arguments | Self::Other => true,
            Self::Member { .. } | Self::Text => false,
        }
    }

    pub(super) const fn member(self) -> Option<&'n Name> {
        match self {
            Self::Member { name, .. } => Some(name),
            Self::Arguments | Self::Text | Self::Other => None,
        }
    }
}

/// What a value lookup found.
#[derive(Debug, Clone)]
pub(super) struct ValueLookup {
    pub(super) resolution: Resolution,
    /// `true` when the name is declared below this use in a block around it: the use has its
    /// error already, and resolves to that declaration so nothing else is reported.
    pub(super) used_before_declaration: bool,
}

impl ValueLookup {
    const fn found(resolution: Resolution) -> Self {
        Self {
            resolution,
            used_before_declaration: false,
        }
    }
}

impl ResolveCtx<'_> {
    /// Resolves a value name: the scopes around the use (walking out), the body's functions or
    /// declarations where Scope rule 2 lets a lookup see below it, what those scopes declare
    /// later, which is an error, then the global lookup.
    /// `next` is what's written after it, and `place` where it stands.
    pub(super) fn lookup_value(
        &mut self,
        name: &Name,
        next: Next<'_>,
        place: Place,
        anchor: ResolveAnchor,
    ) -> ValueLookup {
        if name.is_missing() {
            return ValueLookup::found(Resolution::Unknown);
        }

        if let Some(local) = self.scopes.declared(name) {
            return ValueLookup::found(Resolution::Local(local));
        }

        // Scope rule 2: inside a function of the body, all its functions; inside `head`, all
        // its declarations.
        if self.enclosing.sees_body_functions
            && let Some(&function) = self.root.functions.get(name)
        {
            return ValueLookup::found(Resolution::Local(function));
        }
        if self.enclosing.sees_all_body_decls
            && let Some(&decl) = self.root.all.get(name)
        {
            return ValueLookup::found(Resolution::Local(decl));
        }

        // A declaration below that takes a name of the file's has an error of its own (`F005`),
        // and the use means the file's.
        let upcoming = self
            .scopes
            .upcoming(name)
            .filter(|_| self.file_scope.declared(name).is_none());
        match upcoming {
            Some(Upcoming {
                local,
                default_of: Some(owner),
            }) => {
                let resolution = self.report_default_reading_later(owner, local, anchor);
                return ValueLookup::found(resolution);
            }
            Some(Upcoming {
                local,
                default_of: None,
            }) => {
                // A nearer declaration of the name that an error refused is what the use means, and
                // that error is the only one.
                let mut resolution = Resolution::Local(local);
                if !self.scopes.refuses(name) {
                    if self.in_first_value_of.contains(&local) {
                        resolution = self.report_reading_itself(local, anchor);
                    } else {
                        let used = Arg::Name(name.clone());
                        let line = Arg::Line(self.anchor(ResolveAnchor::Local(local)));
                        self.report(F006 { name: used, line }, anchor);
                    }
                }
                return ValueLookup {
                    resolution,
                    used_before_declaration: true,
                };
            }
            None => {}
        }

        let namespace = Namespace::Value { next, place };
        ValueLookup::found(self.resolve_global(name, namespace, anchor))
    }

    /// Reports that the first value or the default of `local` names it (`F055`), and gives what that use
    /// resolves to. `Instant time = time.now()` doesn't mean the `Instant`, so nothing is said about its `now`.
    pub(super) fn report_reading_itself(
        &mut self,
        local: LocalId,
        anchor: ResolveAnchor,
    ) -> Resolution {
        let name = self.body.locals[local].name.clone();
        if lookup_std(name.as_str(), self.std_scope).is_some() {
            self.report(F055::StandardName { name }, anchor);
            Resolution::Unknown
        } else {
            self.report(F055::Directly { name }, anchor);
            Resolution::Local(local)
        }
    }

    /// The lookup outside a body's own scopes: the file's scope, then the standard library
    /// (a type's head first checks `Self`, which is an error outside an interface, and the type
    /// parameters in scope; a tag checks only the built-in components). A name found
    /// nowhere goes to [`Self::report_unresolved`].
    pub(super) fn resolve_global(
        &mut self,
        name: &Name,
        namespace: Namespace<'_>,
        anchor: ResolveAnchor,
    ) -> Resolution {
        if name.is_missing() {
            return Resolution::Unknown;
        }
        let found = match namespace {
            Namespace::Type | Namespace::IsTarget if name.as_str() == "Self" => {
                if self.in_interface() {
                    Some(Resolution::SelfType)
                } else {
                    self.report_word(name, Namespace::Type, anchor);
                    Some(Resolution::Unknown)
                }
            }
            Namespace::Type | Namespace::IsTarget if self.is_only_a_value(name, anchor) => None,
            Namespace::Type | Namespace::IsTarget | Namespace::CasePattern { qualified: false } => {
                self.find_type(name)
            }
            // `T.parse(text)`: a type parameter is declared, and what's wrong with a member of one
            // is for type checking to say.
            Namespace::Value { next, .. } if next.member().is_some() => {
                self.find_in_file(name).or_else(|| self.find_type(name))
            }
            Namespace::Value { .. } | Namespace::CasePattern { qualified: true } => {
                self.find_in_file(name)
            }
            Namespace::Component => self
                .file_binding(name)
                .or_else(|| lookup_std_component(name.as_str()).map(Resolution::Std)),
        };
        match found {
            Some(resolution) => resolution,
            None => self.report_unresolved(name, namespace, anchor),
        }
    }

    /// What `name` finds as a type: a type parameter in scope, or what [`Self::find_in_file`]
    /// does.
    pub(super) fn find_type(&self, name: &Name) -> Option<Resolution> {
        if self.is_type_param(name) {
            return Some(Resolution::TypeParam(name.clone()));
        }
        self.find_in_file(name)
    }

    /// What `name` finds in the file's scope, and then in the standard library.
    fn find_in_file(&self, name: &Name) -> Option<Resolution> {
        self.file_binding(name)
            .or_else(|| lookup_std(name.as_str(), self.std_scope).map(Resolution::Std))
    }

    fn file_binding(&self, name: &Name) -> Option<Resolution> {
        self.file_scope
            .bindings
            .get(name)
            .map(binding_to_resolution)
    }

    /// A name found nowhere. Where a bare union case may stand, a capitalized one is a case, of
    /// a union this file may never name (`p.why is Offline`), so whether it exists waits for
    /// the type of the value it's tested against. That holds whatever its spelling: a union may
    /// have a case called `Date`. Anywhere else, a name of the table of words gets its row's message
    /// ([`Self::report_word`]), unless a union the file declares or imports has a case of that name, or
    /// one of Laros's own does and the name stands alone, as in `logLevel: Error` (Modules → Replaced
    /// JavaScript built-ins, rule 2).
    /// Otherwise a capitalized value waits as a case does where one can stand
    /// ([`may_be_a_case`]). So does a case of a union the file declares or imports, wherever it
    /// stands: it's declared, so where no case can stand, as before the `.` of `Circle.area()`,
    /// that's for type checking to say. A lowercase one is an error where it's declared (Lexical
    /// structure → Names, rule 7). An unknown type is `F034`, and anything else `F007`; what they say
    /// goes by what stands there ([`missing_name`](super::missing_name)). Each names the nearest name of
    /// the same kind, when one is close enough. But a name a declaration in scope may have lost to an error
    /// ([`Self::may_be_lost`]) gets no error of its own.
    fn report_unresolved(
        &mut self,
        name: &Name,
        namespace: Namespace<'_>,
        anchor: ResolveAnchor,
    ) -> Resolution {
        let takes_a_case = matches!(
            namespace,
            Namespace::CasePattern { qualified: false } | Namespace::IsTarget
        );
        if takes_a_case && name.is_capitalized() {
            return Resolution::CaseWaiting;
        }
        let wanted = Wanted::of(self, namespace, anchor);
        if self.may_be_lost(name, wanted) {
            return Resolution::Unknown;
        }
        if self.is_known_case(name, namespace) {
            return Resolution::CaseWaiting;
        }
        if matches!(namespace, Namespace::Value { .. }) && self.report_of_self(name, anchor) {
            return Resolution::Unknown;
        }
        let may_be_a_case = match namespace {
            Namespace::Value { next, place } => may_be_a_case(name, next, place),
            Namespace::CasePattern { .. }
            | Namespace::Component
            | Namespace::Type
            | Namespace::IsTarget => false,
        };
        let errors_before = self.out.diagnostics.len();
        if self.report_word(name, namespace, anchor) {
            self.note_missing(name, (namespace, wanted), anchor, errors_before);
            return Resolution::Unknown;
        }
        if matches!(namespace, Namespace::Value { .. })
            && (may_be_a_case || self.names_own_case(name))
        {
            return Resolution::CaseWaiting;
        }
        self.report_missing(name, (namespace, wanted), anchor);
        self.note_missing(name, (namespace, wanted), anchor, errors_before);
        Resolution::Unknown
    }

    /// Whether `name`, found nowhere, is a case of a union this file knows, where that decides
    /// between the case and an error: where a case can stand, a capitalized name that's no
    /// JavaScript global's waits for its type anyway.
    fn is_known_case(&self, name: &Name, namespace: Namespace<'_>) -> bool {
        let is_decided = name.is_capitalized() && !is_word(name);
        match namespace {
            Namespace::Value { next, place } => match place {
                Place::Any if next.may_follow_a_case() => {
                    !is_decided
                        && ((next == Next::Other && is_laros_case(name.as_str()))
                            || self.names_own_case(name))
                }
                Place::Target => self.names_own_case(name),
                Place::Any | Place::Tag | Place::List => false,
            },
            Namespace::CasePattern { qualified: false } | Namespace::IsTarget => {
                !is_decided && self.names_own_case(name)
            }
            Namespace::CasePattern { qualified: true } | Namespace::Component | Namespace::Type => {
                false
            }
        }
    }

    /// Whether a union the file declares or imports has a case `name`. It reads those unions, so
    /// it's asked only where the answer decides between that case and an error, and there's a
    /// union to read.
    pub(super) fn names_own_case(&self, name: &Name) -> bool {
        self.knows_a_union() && self.project.own_cases().contains(name)
    }
}

/// Whether `name`, a value's found nowhere, may be a case of a union that this file never names: a
/// capitalized one, where a case can stand.
fn may_be_a_case(name: &Name, next: Next<'_>, place: Place) -> bool {
    name.is_capitalized() && next.may_follow_a_case() && place == Place::Any
}

pub(super) fn binding_to_resolution(binding: &FileBinding) -> Resolution {
    match binding {
        FileBinding::LocalItem(key) | FileBinding::ImportedItem(key) => {
            Resolution::Item(key.clone())
        }
        FileBinding::ImportError => Resolution::Unknown,
        other @ (FileBinding::ImportedNamespace { .. }
        | FileBinding::BindingFileExport { .. }
        | FileBinding::PackageImport { .. }
        | FileBinding::Asset { .. }) => Resolution::External(other.clone()),
    }
}
