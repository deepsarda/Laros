//! Name lookup: the lexical walk for values, the one global lookup every namespace shares, and
//! the one report for a name that resolves to nothing (Front end → Scopes inside a body,
//! rules 1, 2 and 4).

use laros_base::Name;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::scope::FileBinding;
use crate::std_lib::{JsReplacement, lookup_std, lookup_std_component, replaced_js_global};

use super::ctx::{ResolveCtx, Upcoming};
use super::nearest::Wanted;
use super::{Resolution, ResolveAnchor};

/// Where a name is looked up. Each namespace's order is spelled out in
/// [`ResolveCtx::resolve_global`] and [`ResolveCtx::report_unresolved`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Namespace<'n> {
    /// A value: a path expression's head, a `mock` target's head. `member` is the name written
    /// after it, like `max` in `Math.max`.
    Value { member: Option<&'n Name> },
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
    /// `member` is the name written after it, if any.
    pub(super) fn lookup_value(
        &mut self,
        name: &Name,
        member: Option<&Name>,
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
                        self.report(Code::F055, anchor, vec![used]);
                    } else {
                        let place = Arg::At(self.anchor(ResolveAnchor::Local(local)));
                        self.report(Code::F006, anchor, vec![used, place]);
                    }
                }
                return ValueLookup {
                    resolution: Resolution::Local(local),
                    used_before_declaration: true,
                };
            }
            None => {}
        }

        ValueLookup::found(self.resolve_global(name, Namespace::Value { member }, anchor))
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
                    self.report(Code::F037, anchor, Vec::new());
                    Some(Resolution::Unknown)
                }
            }
            Namespace::Type | Namespace::IsTarget => self.find_type(name),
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
    /// have a case called `Date`. Anywhere else, a type's name from another language gets
    /// Laros's own ([`Self::report_foreign_type`]), and a JavaScript name Laros replaces gets that
    /// table's message ([`Self::report_replaced_js`]), unless a union the file declares or
    /// imports has a case of that name (Modules → Replaced JavaScript built-ins, rule 2).
    /// Otherwise a capitalized value waits as a case does; an unknown type is `F034`, and an
    /// unknown first part of a dotted type, which names a module, `F036`; anything else is the
    /// one "isn't declared" error (`F007`). Each names the nearest name of the same kind, when
    /// one is close enough. But a name a declaration in scope may have lost to an error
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
        let member = match namespace {
            Namespace::Value { member } => {
                if name.is_capitalized()
                    && replaced_js_global(name.as_str(), None).is_some()
                    && self.names_own_case(name)
                {
                    return Resolution::CaseWaiting;
                }
                member
            }
            Namespace::Type | Namespace::IsTarget if self.report_foreign_type(name, anchor) => {
                return Resolution::Unknown;
            }
            Namespace::CasePattern { .. }
            | Namespace::Component
            | Namespace::Type
            | Namespace::IsTarget => None,
        };
        if self.report_replaced_js(name, member, anchor) {
            return Resolution::Unknown;
        }
        let written = Arg::Name(name.clone());
        let (code, args, at) = match namespace {
            Namespace::Value { .. } if name.is_capitalized() => return Resolution::CaseWaiting,
            // The first part of a dotted type is a module, never a type (Types → Writing
            // types, rule 6: `Stripe.Checkout.Session`, `dom.HTMLCanvasElement`), and the
            // error points at that part alone.
            Namespace::Type if wanted == Wanted::TypeHead => {
                (Code::F036, vec![written], first_segment(anchor))
            }
            Namespace::Type | Namespace::IsTarget => {
                let fix = Arg::Note(NoteId::ImportTheType, Box::new([written.clone()]));
                (Code::F034, vec![written, fix], anchor)
            }
            Namespace::Value { .. } | Namespace::CasePattern { .. } | Namespace::Component => {
                (Code::F007, vec![written], anchor)
            }
        };
        self.report_unknown_name(code, args, name, wanted, at);
        Resolution::Unknown
    }

    /// Reports `code` at `at` for `name`, found nowhere, with `args` for its message and its
    /// fix, and after them the nearest name `wanted` takes, or with none near, the keyword the
    /// name misspells ([`Self::nearest_keyword`]).
    pub(super) fn report_unknown_name(
        &mut self,
        code: Code,
        mut args: Vec<Arg>,
        name: &Name,
        wanted: Wanted,
        at: ResolveAnchor,
    ) {
        let near = self
            .nearest_name_of_kind(name, wanted)
            .or_else(|| self.nearest_keyword(name, at));
        args.extend(near.map(Arg::Name));
        self.report(code, at, args);
    }

    /// Reports `name` at `at` when it's a JavaScript global Laros replaces, and says whether it
    /// is: `F008` with what to write instead, or `F035` where Laros needs nothing in its place.
    /// `member` is the name written after it. The compiler knows those spellings only to name
    /// the replacement where it would otherwise report an unknown name (Modules → Replaced
    /// JavaScript built-ins, rule 1).
    pub(super) fn report_replaced_js(
        &mut self,
        name: &Name,
        member: Option<&Name>,
        at: ResolveAnchor,
    ) -> bool {
        let written = Arg::Name(name.clone());
        let use_instead = |note, holes: Vec<Arg>| Arg::Note(note, holes.into());
        let (code, args) = match replaced_js_global(name.as_str(), member.map(Name::as_str)) {
            Some(JsReplacement::Use(note)) => {
                (Code::F008, vec![written, use_instead(note, Vec::new())])
            }
            Some(JsReplacement::UseMember(note)) => {
                let member = Arg::Name(member.cloned().unwrap_or_else(Name::missing));
                (Code::F008, vec![written, use_instead(note, vec![member])])
            }
            Some(JsReplacement::Nothing) => (Code::F035, vec![written]),
            None => return false,
        };
        self.report(code, at, args);
        true
    }

    /// Whether a union the file declares or imports has a case `name`. It reads those unions, so
    /// it's asked only where the answer decides between that case and an error.
    pub(super) fn names_own_case(&self, name: &Name) -> bool {
        self.project
            .is_some_and(|project| project.own_cases().contains(name))
    }
}

/// The first part of the type `anchor` names, which a dotted type's head is looked up as.
const fn first_segment(anchor: ResolveAnchor) -> ResolveAnchor {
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
        | ResolveAnchor::Stmt(_) => anchor,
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
