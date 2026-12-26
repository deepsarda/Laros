//! Resolver state: the scopes around the code being resolved, what encloses that code
//! ([`Enclosing`]), and local declaration (`F005`).
//!
//! Every piece of state that changes while descending into a construct is scoped by a closure
//! ([`ResolveCtx::in_scope`], [`ResolveCtx::with_enclosing`], `ResolveCtx::with_type_params`), so
//! it is restored on the way out by construction rather than by each caller.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{Container, ItemName, Name};
use laros_diagnostics::{Anchor, Arg, BodyRef, Diagnostic, Edit, Message, messages::F005};

use crate::body::{Body, ExprId, LocalId, LocalOrigin, TypeRefId};
use crate::declared::{local_declared, taken_in_file};
use crate::file_kind::FileKind;
use crate::scope::{FileScope, ProjectNames};
use crate::std_lib::{StdScope, is_std_module_name};

use super::init_order::{InitUses, RootDecls, UseSite};
use super::lookup::Place;
use super::misnamed_db_file::WrittenSoFar;
use super::nearest::NamesToOffer;
use super::new_variable::{Assigned, Written};
use super::type_params::TypeParams;
use super::{BodyContext, BodyResolution, ResolveAnchor};

/// The lexical scopes around the code being resolved: blocks, a lambda's or function's
/// parameters, `match` arms, loop bodies.
///
/// They're kept as one stack of declarations per name rather than one map per scope, so a
/// lookup reads one entry however deeply the code is nested, and closing a scope undoes only
/// what that scope declared. A scope declares a name at most once, so each stack holds at most
/// one declaration per depth, innermost last.
#[derive(Default)]
pub(super) struct Scopes {
    /// Every name declared and visible, with the scopes that declare it.
    declared: BTreeMap<Name, Vec<Binding>>,
    /// Every name declared *later* in a scope around: in a block, for `F006` ("isn't declared
    /// yet"), or among the parameters or fields a default stands in, for `F009` and `F055`.
    upcoming: BTreeMap<Name, Vec<Binding>>,
    /// Every name an error refuses to declare in a scope around, with how many times: a
    /// [`Stmt::Refused`]'s, one that was already declared (`F005`), and the one a declaration
    /// there is to have once its first letter is right (`S106`).
    ///
    /// [`Stmt::Refused`]: crate::body::Stmt::Refused
    refused: BTreeMap<Name, usize>,
    frames: Vec<Frame>,
    /// How many of [`Self::frames`] hold a declaration that lost its name.
    frames_that_lost: usize,
}

/// What a scope declared, once it closes.
pub(super) struct Declared {
    pub(super) names: BTreeMap<Name, LocalId>,
    /// The names an error refused to declare in it.
    pub(super) refused: Vec<Name>,
    /// Whether it held a declaration that lost its name to an error.
    pub(super) lost_a_name: bool,
}

#[derive(Debug, Clone, Copy)]
struct Binding {
    depth: usize,
    local: LocalId,
}

#[derive(Default)]
struct Frame {
    /// The names this scope declared, to undo when it closes.
    declared: Vec<Name>,
    /// The names this scope marked as declared later, to undo when it closes.
    upcoming: Vec<Name>,
    /// The names refused in this scope, to undo when it closes.
    refused: Vec<Name>,
    /// When this scope resolves one alternative of an or-pattern: the names earlier
    /// alternatives bind. Binding one again is the same variable, not a redeclaration, so a
    /// shadowing mistake is reported once, at the first alternative.
    or_siblings: BTreeSet<Name>,
    /// When this scope is one of parameters or fields and resolves a default: the one whose
    /// default it is. Its upcoming names are that one and those written after it.
    default_of: Option<LocalId>,
    /// Whether this scope holds a declaration that lost its name to an error.
    lost_a_name: bool,
}

/// A name declared later than the code that uses it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Upcoming {
    pub(super) local: LocalId,
    /// The parameter or field the use is in the default of, when `local` is declared among the
    /// same ones; `None` when it's declared in a block around the use.
    pub(super) default_of: Option<LocalId>,
}

impl Scopes {
    fn depth(&self) -> usize {
        self.frames.len()
    }

    fn push(&mut self, or_siblings: BTreeSet<Name>) {
        self.frames.push(Frame {
            or_siblings,
            ..Frame::default()
        });
    }

    /// Closes the innermost scope, giving back what it declared.
    fn pop(&mut self) -> Declared {
        let depth = self.depth();
        let frame = self.frames.pop().expect("a scope is open");
        if frame.lost_a_name {
            self.frames_that_lost -= 1;
        }
        let mut names = BTreeMap::new();
        for name in frame.declared {
            if let Some(binding) = pop_at(&mut self.declared, &name, depth) {
                names.insert(name, binding.local);
            }
        }
        for name in frame.upcoming {
            pop_at(&mut self.upcoming, &name, depth);
        }
        for name in &frame.refused {
            if let Some(times) = self.refused.get_mut(name) {
                *times -= 1;
                if *times == 0 {
                    self.refused.remove(name);
                }
            }
        }
        Declared {
            names,
            refused: frame.refused,
            lost_a_name: frame.lost_a_name,
        }
    }

    /// The innermost scope holds a declaration that lost its name to an error.
    pub(super) fn lose_a_name(&mut self) {
        let frame = self.frames.last_mut().expect("a scope is open");
        if !frame.lost_a_name {
            frame.lost_a_name = true;
            self.frames_that_lost += 1;
        }
    }

    /// Whether a declaration in a scope around the code, above it, lost its name to an error.
    pub(super) const fn lost_a_name(&self) -> bool {
        self.frames_that_lost > 0
    }

    /// The innermost scope holds a declaration of `names` that an error refuses.
    pub(super) fn refuse(&mut self, names: &[Name]) {
        let frame = self.frames.last_mut().expect("a scope is open");
        frame.refused.extend_from_slice(names);
        for name in names {
            *self.refused.entry(name.clone()).or_default() += 1;
        }
    }

    /// Whether a declaration of `name` in a scope around the code is one an error refuses.
    pub(super) fn refuses(&self, name: &Name) -> bool {
        self.refused.contains_key(name)
    }

    /// Every name of a refused declaration in a scope around the code.
    pub(super) fn refused_names(&self) -> impl Iterator<Item = &Name> {
        self.refused.keys()
    }

    /// The innermost declaration of `name` in scope.
    pub(super) fn declared(&self, name: &Name) -> Option<LocalId> {
        innermost(&self.declared, name)
    }

    /// The innermost declaration of `name` below the code, in a scope around it.
    pub(super) fn upcoming(&self, name: &Name) -> Option<Upcoming> {
        let binding = self.upcoming.get(name)?.last()?;
        Some(Upcoming {
            local: binding.local,
            default_of: self.frames[binding.depth - 1].default_of,
        })
    }

    /// The code resolved now, straight in the innermost scope, is the default of `member`.
    pub(super) fn enter_default_of(&mut self, member: LocalId) {
        self.frames.last_mut().expect("a scope is open").default_of = Some(member);
    }

    /// The declaration of `name` in the innermost scope itself.
    fn in_current(&self, name: &Name) -> Option<LocalId> {
        let depth = self.depth();
        self.declared
            .get(name)?
            .last()
            .filter(|binding| binding.depth == depth)
            .map(|binding| binding.local)
    }

    /// The innermost declaration of `name` in a scope around the innermost one.
    fn around(&self, name: &Name) -> Option<LocalId> {
        let depth = self.depth();
        self.declared
            .get(name)?
            .iter()
            .rev()
            .find(|binding| binding.depth < depth)
            .map(|binding| binding.local)
    }

    fn declare(&mut self, name: Name, local: LocalId) {
        let depth = self.depth();
        let frame = self.frames.last_mut().expect("a scope is open");
        frame.declared.push(name.clone());
        self.declared
            .entry(name)
            .or_default()
            .push(Binding { depth, local });
    }

    /// Marks `name` as declared later in the innermost scope; the first mark wins.
    fn declare_upcoming(&mut self, name: Name, local: LocalId) {
        let depth = self.depth();
        let stack = self.upcoming.entry(name.clone()).or_default();
        if stack.last().is_some_and(|binding| binding.depth == depth) {
            return;
        }
        stack.push(Binding { depth, local });
        let frame = self.frames.last_mut().expect("a scope is open");
        frame.upcoming.push(name);
    }

    /// `name` is declared now, so it's no longer below the code in the innermost scope.
    fn reached(&mut self, name: &Name) {
        let depth = self.depth();
        pop_at(&mut self.upcoming, name, depth);
    }

    fn is_or_sibling(&self, name: &Name) -> bool {
        self.frames
            .last()
            .is_some_and(|frame| frame.or_siblings.contains(name))
    }

    /// Every name a scope around the code declares, for a nearest-name suggestion.
    pub(super) fn visible_names(&self) -> impl Iterator<Item = &Name> {
        self.declared.keys()
    }

    /// The same, each with its innermost declaration.
    pub(super) fn visible(&self) -> impl Iterator<Item = (&Name, LocalId)> {
        self.declared
            .iter()
            .filter_map(|(name, stack)| Some((name, stack.last()?.local)))
    }
}

fn innermost(stacks: &BTreeMap<Name, Vec<Binding>>, name: &Name) -> Option<LocalId> {
    stacks.get(name)?.last().map(|binding| binding.local)
}

/// Removes the declaration of `name` at `depth`, if it's the innermost one, dropping the
/// name's entry once nothing declares it.
fn pop_at(stacks: &mut BTreeMap<Name, Vec<Binding>>, name: &Name, depth: usize) -> Option<Binding> {
    let stack = stacks.get_mut(name)?;
    if stack.last()?.depth != depth {
        return None;
    }
    let binding = stack.pop();
    if stack.is_empty() {
        stacks.remove(name);
    }
    binding
}

/// What encloses the code being resolved, as far as lookups, their errors and the
/// initializer-order check go.
/// `Copy`, and only ever changed through [`ResolveCtx::with_enclosing`].
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Enclosing {
    /// Inside a function of a component, page, layout or store body (or anything nested in
    /// one, lambdas included): every function of that body is visible, in any order
    /// (Scope, rule 2).
    pub(super) sees_body_functions: bool,
    /// Inside `head { ... }`: every declaration of the body is visible (Scope, rule 2).
    pub(super) sees_all_body_decls: bool,
    /// Code that runs when `site` runs: reads of the body's values and calls of its functions
    /// are recorded there for the initializer-order check. `None` for code that runs later
    /// (handlers, timers, effects, ...) or that no initializer can run.
    pub(super) record: Option<UseSite>,
    /// Inside a function, a handler, a timer or an `effect`: a variable made there is gone once that's
    /// done.
    pub(super) is_done_soon: bool,
}

impl Enclosing {
    /// The same lookups, for code that runs later than the code around it: nothing it reads is
    /// read by the initializer that is running now.
    pub(super) const fn runs_later(self) -> Self {
        Self {
            record: None,
            is_done_soon: true,
            ..self
        }
    }
}

/// What has the name of a declaration already.
#[derive(Debug, Clone)]
pub(super) enum First {
    /// A declaration of the body.
    Local(LocalId),
    /// One of the file or an import, which stands there.
    InFile(Anchor),
}

pub(super) struct ResolveCtx<'a> {
    pub(super) body: &'a Body,
    pub(super) file_scope: &'a FileScope,
    pub(super) file_kind: FileKind,
    /// The names an error in the declaration's head refuses to declare, in all of this body:
    /// [`Body::refused_names`], and those that its lost parameters take apart.
    pub(super) refused_in_head: Vec<&'a Name>,
    /// What this body sees of the standard library.
    pub(super) std_scope: StdScope,
    /// The body this is, which every diagnostic's anchor names.
    pub(super) at: BodyRef,
    pub(super) enclosing: Enclosing,
    pub(super) scopes: Scopes,
    /// The function each parameter of a named one around the code belongs to: the body lists a
    /// function's parameters, and nothing in it leads from a parameter back.
    pub(super) function_of_param: BTreeMap<LocalId, &'a Name>,
    /// The type parameters in scope, one non-empty list per generic declaration around.
    pub(super) type_params: Vec<TypeParams<'a>>,
    /// The root declarations of a component-like body (empty for any other body).
    pub(super) root: RootDecls,
    /// What each initializer and body function reads, for the initializer-order check.
    pub(super) uses: InitUses,
    /// Whether a name found nowhere has no error in the type being resolved: it's in a
    /// [`TypeRef::Valueless`].
    ///
    /// [`TypeRef::Valueless`]: crate::body::TypeRef::Valueless
    pub(super) in_quiet_type: bool,
    /// Whether the type being resolved is one a `uses` clause names.
    pub(super) in_uses_clause: bool,
    /// The name of a misnamed database file, as far as the code resolved last writes it.
    pub(super) db_file_name: Option<WrittenSoFar>,
    /// The path that is a part of such a name, like the `items` of `db.order-items.all()`.
    pub(super) db_file_name_part: Option<ExprId>,
    /// The name that stands where no union's case can although its [`Next`] doesn't say so, and
    /// what that place is.
    ///
    /// [`Next`]: super::lookup::Next
    pub(super) caseless: Option<(ExprId, Place)>,
    /// The variables whose first value is being resolved: a use of one there is `F055`.
    pub(super) in_first_value_of: BTreeSet<LocalId>,
    /// The variables of the body with a type and a first value that are declared so far.
    pub(super) variables: BTreeMap<LocalId, Written>,
    /// The assignment being resolved, as far as its target goes.
    pub(super) assigned: Option<Assigned>,
    /// The error at each name that a line gives a value to and nothing declares, as its place among the
    /// errors: the last one of that name.
    pub(super) new_variables: BTreeMap<Name, usize>,
    /// The value resolved last that a text could stand for: all that's returned, handed to a call or
    /// kept somewhere.
    pub(super) whole_value: Option<ExprId>,
    /// The first value resolved last that a type is declared for, and that type.
    pub(super) first_value: Option<(ExprId, TypeRefId)>,
    /// The function that the call resolved last calls, and its value, when that's the only one and has no
    /// name.
    pub(super) called_with_one: Option<(ExprId, ExprId)>,
    /// The value resolved last that stands on its own.
    pub(super) standing_alone: Option<ExprId>,
    /// What the file's names offer one found nowhere, once there's such a name.
    pub(super) names_of_file: OnceCell<Arc<NamesToOffer>>,
    /// How many of the body's own names were compared with such names so far.
    pub(super) names_compared: usize,
    /// The rest of the project, when the caller has one.
    pub(super) project: Option<&'a dyn ProjectNames>,
    pub(super) out: BodyResolution,
}

impl<'a> ResolveCtx<'a> {
    pub(super) fn new(
        at: BodyRef,
        body: &'a Body,
        file_scope: &'a FileScope,
        file_kind: FileKind,
        project: Option<&'a dyn ProjectNames>,
    ) -> Self {
        let params = body.params.iter();
        let taken_apart = params.flat_map(|&param| body.locals[param].names_taken_apart());
        Self {
            body,
            refused_in_head: body.refused_names.iter().chain(taken_apart).collect(),
            file_scope,
            file_kind,
            std_scope: BodyContext::new(at.item.kind, file_kind).std_scope,
            at,
            enclosing: Enclosing::default(),
            scopes: Scopes::default(),
            function_of_param: BTreeMap::new(),
            type_params: Vec::new(),
            root: RootDecls::default(),
            uses: InitUses::default(),
            in_quiet_type: false,
            in_uses_clause: false,
            db_file_name: None,
            db_file_name_part: None,
            caseless: None,
            in_first_value_of: BTreeSet::new(),
            variables: BTreeMap::new(),
            assigned: None,
            new_variables: BTreeMap::new(),
            whole_value: None,
            first_value: None,
            called_with_one: None,
            standing_alone: None,
            names_of_file: OnceCell::new(),
            names_compared: 0,
            project,
            out: BodyResolution::default(),
        }
    }

    /// The diagnostic anchor naming `node` of this body.
    pub(super) fn anchor(&self, node: ResolveAnchor) -> Anchor {
        node.in_body(&self.at)
    }

    /// The name of the declaration this body belongs to, when it has one.
    pub(super) fn item_name(&self) -> Option<&Name> {
        self.at.item.name.ident().filter(|name| !name.is_missing())
    }

    /// Whether this body is one of the functions an `interface` lists, the one place `Self`
    /// is written (Types → Interfaces, rule 1).
    pub(super) fn in_interface(&self) -> bool {
        matches!(self.at.item.container, Some(Container::Interface(_)))
    }

    /// Whether this body is a function of an `impl`, the one place `self` is written (Types →
    /// Interfaces, rule 2).
    pub(super) fn in_impl(&self) -> bool {
        matches!(self.at.item.container, Some(Container::Impl(_)))
    }

    /// The name of the type that the `impl` is for whose head or function this body is.
    pub(super) fn impl_type(&self) -> Option<&str> {
        match (&self.at.item.name, &self.at.item.container) {
            // The key has the type as it's written, with a space between each two tokens.
            (ItemName::Impl(key), _) | (_, Some(Container::Impl(key))) => {
                key.target_type.as_str().split(' ').next()
            }
            _ => None,
        }
    }

    /// What `local`, a declaration of this body, is, as a redeclaration of its name says.
    pub(super) fn local_declared(&self, local: LocalId) -> Arg {
        let function = self.function_of_param.get(&local).copied();
        local_declared(self.body, &self.at, local, function)
    }

    /// Reports `message` at `node`.
    pub(super) fn report(&mut self, message: impl Into<Message>, node: ResolveAnchor) {
        let diagnostic = Diagnostic::new(message, self.anchor(node));
        self.out.diagnostics.push(diagnostic);
    }

    /// Reports `message` at the name `node`, with the edit that writes `right`, the name that's meant.
    pub(super) fn report_name(
        &mut self,
        message: impl Into<Message>,
        node: ResolveAnchor,
        right: Option<&Name>,
    ) {
        let at = self.anchor(node);
        let mut error = Diagnostic::new(message, at.clone());
        error.edit = right.map(|right| Edit::unsafe_replace(at, right.as_str()));
        self.out.diagnostics.push(error);
    }

    /// Runs `f` inside a fresh lexical scope.
    pub(super) fn in_scope<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.in_declaring_scope(f).0
    }

    /// Runs `f` inside a fresh lexical scope, giving back `f`'s result and what the scope
    /// declared.
    pub(super) fn in_declaring_scope<R>(
        &mut self,
        f: impl FnOnce(&mut Self) -> R,
    ) -> (R, Declared) {
        self.in_or_alternative(BTreeSet::new(), f)
    }

    /// Runs `f` inside a fresh scope for one alternative of an or-pattern, whose earlier
    /// alternatives bind `or_siblings`, giving back `f`'s result and what the scope declared.
    pub(super) fn in_or_alternative<R>(
        &mut self,
        or_siblings: BTreeSet<Name>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> (R, Declared) {
        self.scopes.push(or_siblings);
        let result = f(self);
        let declared = self.scopes.pop();
        (result, declared)
    }

    /// Runs `f` with `enclosing` in place of what encloses the code now.
    pub(super) fn with_enclosing<R>(
        &mut self,
        enclosing: Enclosing,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let outer = std::mem::replace(&mut self.enclosing, enclosing);
        let result = f(self);
        self.enclosing = outer;
        result
    }

    /// Makes `local` visible in the current scope without the redeclaration check, for names
    /// already checked where they were declared (a signature's parameters seen by its attribute
    /// arguments and defaults; an or-pattern's bindings seen by its arm). When the scope already
    /// holds the name, the first declaration keeps it, as it does after an `F005`.
    pub(super) fn bring_into_scope(&mut self, local: LocalId) {
        let body = self.body;
        let name = &body.locals[local].name;
        if name.is_missing() {
            self.lose_name_of(local);
            return;
        }
        self.scopes.reached(name);
        if self.scopes.in_current(name).is_none() {
            self.scopes.declare(name.clone(), local);
        }
    }

    /// The current scope holds `local`, whose name is missing. Any name found nowhere may be that
    /// one, unless `local` is a lost parameter: that one says which names it takes apart.
    fn lose_name_of(&mut self, local: LocalId) {
        if !matches!(
            self.body.locals[local].origin,
            LocalOrigin::LostParam { .. }
        ) {
            self.scopes.lose_a_name();
        }
    }

    /// Marks `local` as declared later in the current scope: a use before it is `F006` in a
    /// block, and `F009` or `F055` in a default.
    pub(super) fn declare_upcoming(&mut self, local: LocalId) {
        let body = self.body;
        let name = &body.locals[local].name;
        if !name.is_missing() {
            self.scopes.declare_upcoming(name.clone(), local);
        }
    }

    /// Declares `local` in the current scope, reporting `F005` when its name is already
    /// declared in this scope, any scope around it, or the file's scope (Scope, rule 3).
    pub(super) fn declare_local(&mut self, local: LocalId) {
        if let Some(first) = self.take_name(local) {
            let message = self.already_declared(local, &first);
            self.report(message, ResolveAnchor::Local(local));
        }
    }

    /// What `F005` says at `local`, whose name `first` has.
    pub(super) fn already_declared(&self, local: LocalId, first: &First) -> Message {
        let name = &self.body.locals[local].name;
        match first {
            First::Local(first) => F005::AnythingElse {
                name: name.clone(),
                first: self.local_declared(*first),
            }
            .into(),
            First::InFile(at) => taken_in_file(name, at, false),
        }
    }

    /// Declares `local` in the current scope, or gives back what has its name already.
    pub(super) fn take_name(&mut self, local: LocalId) -> Option<First> {
        let body = self.body;
        let name = &body.locals[local].name;
        if name.is_missing() {
            self.lose_name_of(local);
            return None;
        }
        if name.as_str() == "_" {
            return None;
        }
        self.scopes.reached(name);

        let first = match self.scopes.in_current(name) {
            Some(first) => Some(First::Local(first)),
            // An earlier alternative of the same or-pattern bound it: one variable, and any
            // shadowing of an outer name was reported there.
            None if self.scopes.is_or_sibling(name) => None,
            None => self.declared_around(name, local),
        };
        if first.is_some() {
            self.scopes.refuse(std::slice::from_ref(name));
        } else {
            // Standard library module names CAN be shadowed; record it for type checking.
            if is_std_module_name(name.as_str()) {
                self.out.shadowed_std_modules.insert(local, name.clone());
            }
            self.scopes.declare(name.clone(), local);
        }
        first
    }

    /// What `name`, which `declaring` takes, is already declared as around the current scope: in
    /// a scope around it, among the body's own declarations below it, or in the file's scope.
    fn declared_around(&self, name: &Name, declaring: LocalId) -> Option<First> {
        let local = self.scopes.around(name);
        if let Some(local) = local.or_else(|| self.declared_below(name, declaring)) {
            return Some(First::Local(local));
        }
        let at = self.file_scope.declared(name)?;
        Some(First::InFile(at.clone()))
    }

    /// The declaration of `name` at the root of the body that counts for a scope inside it
    /// although it's written further down: the body's functions are declared in any order, and
    /// `head` sees everything the body declares (Scope, rule 2). Of two declarations at the root
    /// itself, the second one is the mistake, so `declaring` meets none below it there.
    fn declared_below(&self, name: &Name, declaring: LocalId) -> Option<LocalId> {
        if self.root.by_local.contains_key(&declaring) {
            return None;
        }
        let declarations = if self.enclosing.sees_all_body_decls {
            &self.root.all
        } else {
            &self.root.functions
        };
        declarations.get(name).copied()
    }
}
