//! The lexical scopes around the code being resolved, and what each declares.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;

use crate::body::LocalId;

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

    pub(super) fn push(&mut self, or_siblings: BTreeSet<Name>) {
        self.frames.push(Frame {
            or_siblings,
            ..Frame::default()
        });
    }

    /// Closes the innermost scope, giving back what it declared.
    pub(super) fn pop(&mut self) -> Declared {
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
    pub(super) fn in_current(&self, name: &Name) -> Option<LocalId> {
        let depth = self.depth();
        self.declared
            .get(name)?
            .last()
            .filter(|binding| binding.depth == depth)
            .map(|binding| binding.local)
    }

    /// The innermost declaration of `name` in a scope around the innermost one.
    pub(super) fn around(&self, name: &Name) -> Option<LocalId> {
        let depth = self.depth();
        self.declared
            .get(name)?
            .iter()
            .rev()
            .find(|binding| binding.depth < depth)
            .map(|binding| binding.local)
    }

    pub(super) fn declare(&mut self, name: Name, local: LocalId) {
        let depth = self.depth();
        let frame = self.frames.last_mut().expect("a scope is open");
        frame.declared.push(name.clone());
        self.declared
            .entry(name)
            .or_default()
            .push(Binding { depth, local });
    }

    /// Marks `name` as declared later in the innermost scope; the first mark wins.
    pub(super) fn declare_upcoming(&mut self, name: Name, local: LocalId) {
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
    pub(super) fn reached(&mut self, name: &Name) {
        let depth = self.depth();
        pop_at(&mut self.upcoming, name, depth);
    }

    pub(super) fn is_or_sibling(&self, name: &Name) -> bool {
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
