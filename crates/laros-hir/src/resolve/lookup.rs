//! Name lookup: the lexical walk for values, the one global lookup every namespace shares, and
//! the one report for a name that resolves to nothing (Front end → Scopes inside a body,
//! rules 1, 2 and 4).

use laros_base::Name;
use laros_diagnostics::{
    Arg, Message,
    messages::{F006, F007, F034, F036, F037, F055},
};

use crate::body::{ExprId, StrPart};
use crate::scope::FileBinding;
use crate::std_lib::{lookup_std, lookup_std_component};

use super::ctx::{ResolveCtx, Upcoming};
use super::nearest::Wanted;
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
    /// The string that the name is the tag of, `whole`, by its parts, and whether it has escapes:
    /// `f"hi {name}"`.
    Text {
        parts: &'n [StrPart],
        has_escapes: bool,
        whole: ExprId,
    },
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
    /// The function in `@shared(paths: articlePaths())`, which gives a list.
    Paths,
    /// Before a `[`: a case holds no items.
    Indexed,
    /// What an assignment sets, or what a setup statement starts with. A case of the file's own there
    /// is a mistake with a message of its own, whatever its name.
    Target,
    /// The function that a `mock` replaces, which is like a [`Self::Target`].
    Mocked,
}

impl<'n> Next<'n> {
    /// Whether a union's case can stand before it. Nothing is a member of a case, so before a `.`
    /// stands the union's name (`Shape.Circle`), and before a string its tag, a function's.
    const fn may_follow_a_case(self) -> bool {
        match self {
            Self::Arguments | Self::Other => true,
            Self::Member { .. } | Self::Text { .. } => false,
        }
    }

    pub(super) const fn member(self) -> Option<&'n Name> {
        match self {
            Self::Member { name, .. } => Some(name),
            Self::Arguments | Self::Text { .. } | Self::Other => None,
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
            .filter(|_| self.file_scope.declared(name, false).is_none());
        match upcoming {
            Some(Upcoming {
                local,
                default_of: Some(owner),
            }) => {
                self.report_default_reading_later(owner, local, anchor);
                return ValueLookup::found(Resolution::Local(local));
            }
            Some(Upcoming {
                local,
                default_of: None,
            }) => {
                // A nearer declaration of the name that an error refused is what the use means, and
                // that error is the only one.
                if !self.scopes.refuses(name) {
                    let used = Arg::Name(name.clone());
                    if self.in_first_value_of.contains(&local) {
                        self.report(F055 { name: used }, anchor);
                    } else {
                        let place = Arg::At(self.anchor(ResolveAnchor::Local(local)));
                        self.report(
                            F006 {
                                name: used,
                                line: place,
                            },
                            anchor,
                        );
                    }
                }
                return ValueLookup {
                    resolution: Resolution::Local(local),
                    used_before_declaration: true,
                };
            }
            None => {}
        }

        let namespace = Namespace::Value { next, place };
        ValueLookup::found(self.resolve_global(name, namespace, anchor))
    }

    /// The lookup outside a body's own scopes: the file's scope, then the standard library
    /// (a type's head first checks `Self`, which is an error outside an interface, `F037`, and
    /// the type parameters in scope; a tag checks only the built-in components). A name found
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
                    self.report(F037 {}, anchor);
                    Some(Resolution::Unknown)
                }
            }
            Namespace::Type | Namespace::IsTarget => self.find_type(name),
            // `T.parse(text)`: a type parameter is declared, and what's wrong with a member of one
            // is for type checking to say.
            Namespace::Value { next, .. } if next.member().is_some() => {
                self.find_in_file(name).or_else(|| self.find_type(name))
            }
            Namespace::Value { .. } | Namespace::CasePattern { .. } => self.find_in_file(name),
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
    /// JavaScript built-ins, rule 2). Another type of another language gets Laros's own
    /// ([`Self::report_foreign_type`]).
    /// Otherwise a capitalized value waits as a case does where one can stand
    /// ([`may_be_a_case`]). So does a case of a union the file declares or imports, wherever it
    /// stands: it's declared, so where no case can stand, as before the `.` of `Circle.area()`,
    /// that's for type checking to say. A lowercase one is an error where it's declared (Lexical
    /// structure → Names, rule 7). An unknown type is `F034`, and an
    /// unknown first part of a dotted type, which names a module, `F036`; anything else is the
    /// one "isn't declared" error (`F007`). Each names the nearest name of the same kind, when
    /// one is close enough. But a name a declaration in scope may have lost to an error
    /// ([`Self::may_be_lost`]) gets no error of its own, and neither does one that a clause
    /// names, whatever it's used as: its error is there ([`Self::is_missing_in_a_clause`]).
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
        // One that waits as a case does has no error to leave to a clause.
        let may_be_a_case = match namespace {
            Namespace::Value { next, place } => may_be_a_case(name, next, place),
            Namespace::CasePattern { .. }
            | Namespace::Component
            | Namespace::Type
            | Namespace::IsTarget => false,
        };
        if !may_be_a_case && self.is_missing_in_a_clause(name) {
            return Resolution::Unknown;
        }
        let errors_before = self.out.diagnostics.len();
        let is_type = matches!(namespace, Namespace::Type | Namespace::IsTarget);
        if (namespace != Namespace::Type && self.report_word(name, namespace, anchor))
            || (is_type
                && (self.report_foreign_type(anchor)
                    || self.report_word(name, Namespace::Type, anchor)))
        {
            self.note_missing(name, (namespace, wanted), anchor, errors_before);
            return Resolution::Unknown;
        }
        if matches!(namespace, Namespace::Value { .. })
            && (may_be_a_case || self.names_own_case(name))
        {
            return Resolution::CaseWaiting;
        }
        // The first part of a dotted type is a module, never a type (Types → Writing types, rule 6:
        // `Stripe.Checkout.Session`, `dom.HTMLCanvasElement`), and the error points at that part alone.
        let is_module = wanted == Wanted::TypeHead;
        let at = if is_module {
            first_segment(anchor)
        } else {
            anchor
        };
        // The nearest name that may stand here, or with none near, the keyword that this one misspells.
        let near = self
            .nearest_name_of_kind(name, wanted)
            .or_else(|| self.nearest_keyword(name, at));
        let message: Message = {
            let name = name.clone();
            match (namespace, near) {
                (Namespace::Type, Some(near)) if is_module => F036::Near { name, near }.into(),
                (Namespace::Type, None) if is_module => F036::Unknown { name }.into(),
                (Namespace::Type | Namespace::IsTarget { .. }, Some(near)) => {
                    F034::Near { name, near }.into()
                }
                (Namespace::Type | Namespace::IsTarget { .. }, None) => {
                    F034::Unknown { name }.into()
                }
                (_, Some(near)) => F007::Near { name, near }.into(),
                (_, None) => F007::Unknown { name }.into(),
            }
        };
        self.report(message, at);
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
                Place::Target | Place::Mocked => self.names_own_case(name),
                Place::Any | Place::Tag | Place::Paths | Place::Indexed => false,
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
        self.knows_a_union()
            && self
                .project
                .is_some_and(|project| project.own_cases().contains(name))
    }
}

/// Whether `name`, a value's found nowhere, may be a case of a union that this file never names: a
/// capitalized one, where a case can stand.
fn may_be_a_case(name: &Name, next: Next<'_>, place: Place) -> bool {
    name.is_capitalized() && next.may_follow_a_case() && place == Place::Any
}

/// The first part of the type `anchor` names, which a dotted type's head is looked up as.
pub(super) const fn first_segment(anchor: ResolveAnchor) -> ResolveAnchor {
    match anchor {
        ResolveAnchor::TypeRef(ty) => ResolveAnchor::TypeSegment { ty, segment: 0 },
        ResolveAnchor::Expr(_)
        | ResolveAnchor::Local(_)
        | ResolveAnchor::TypeSegment { .. }
        | ResolveAnchor::TypePath { .. }
        | ResolveAnchor::ExprName { .. }
        | ResolveAnchor::Pat(_)
        | ResolveAnchor::PatSegment { .. }
        | ResolveAnchor::PatPath { .. }
        | ResolveAnchor::TypeParam { .. }
        | ResolveAnchor::Element(_)
        | ResolveAnchor::Stmt(_)
        | ResolveAnchor::StmtWord(_) => anchor,
    }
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
