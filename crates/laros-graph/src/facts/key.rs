//! What a key is made of: the inputs that a value depends on (Compiler → 13. The fact engine → Key).

use std::time::Duration;

use laros_base::{ItemKey, Name};
use laros_hir::{Ambient, Literal, LocalId};
use laros_types::TypeDefId;

use crate::inputs::InputKind;

/// One thing that an answer depends on. The build is in every key, so it isn't here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Input {
    /// A path parameter, or the first value of a `url` field.
    Url(Name),
    /// The path of the address, `Location.path`.
    Path,
    Presence,
    Admission(TypeDefId),
    Identity(TypeDefId),
    Provided(TypeDefId),
    Zone,
    Data(DataRef),
    Environment,
    Request,
    State(StateRef),
    Saved(StateRef),
    Browser(BrowserInput),
    /// The clock, the zone or a random number, read by a function that's tied to no place. Which input it is depends on
    /// where the function gets called.
    Ambient(Ambient),
}

impl Input {
    /// The same for a caller that passes `arg(i)` as the parameter `i`.
    #[must_use]
    pub fn filled(&self, arg: &dyn Fn(u32) -> Term) -> Self {
        if let Self::Data(data) = self {
            Self::Data(data.filled(arg))
        } else {
            self.clone()
        }
    }

    /// Whether it's a variable of the declaration itself, which is no input of any other code.
    #[must_use]
    pub const fn is_its_own(&self) -> bool {
        matches!(
            self,
            Self::State(StateRef::Local(_))
                | Self::Saved(StateRef::Local(_))
                | Self::Browser(BrowserInput::Value(StateRef::Local(_)))
        )
    }

    /// Which row of the table of inputs it has. `None` as long as that depends on the place of a call.
    #[must_use]
    pub const fn kind(&self) -> Option<InputKind> {
        Some(match self {
            Self::Url(_) | Self::Path => InputKind::Url,
            Self::Presence => InputKind::Presence,
            Self::Admission(_) => InputKind::Admission,
            Self::Identity(_) => InputKind::Identity,
            Self::Provided(_) => InputKind::Provided,
            Self::Zone => InputKind::Zone,
            Self::Data(_) => InputKind::Data,
            Self::Environment => InputKind::Environment,
            Self::Request => InputKind::Request,
            Self::State(_) => InputKind::State,
            Self::Saved(_) => InputKind::Saved,
            Self::Browser(_) => InputKind::Browser,
            Self::Ambient(_) => return None,
        })
    }
}

/// The declaration of a value that changes on the page.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StateRef {
    /// One of the same declaration's body. It never leaves that body.
    Local(LocalId),
    /// A field of a store.
    StoreField(ItemKey, Name),
}

/// What only the browser has.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BrowserInput {
    /// A source, or what a `mount` made.
    Value(StateRef),
    Ambient(Ambient),
    /// What code gives that only the browser runs, like a function of a worker, or what stands in a picked file.
    Answer,
    /// What stands behind the `#` of the address, `Location.hash`.
    Hash,
}

/// Data by its tag: which rows a read is of, or a write changes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DataRef {
    pub tag: TagRef,
    pub args: Box<[Term]>,
    /// How long `@fresh` lets an answer be held.
    pub fresh: Option<Duration>,
}

impl DataRef {
    /// The same for a caller that passes `arg(i)` as the parameter `i`.
    #[must_use]
    pub fn filled(&self, arg: &dyn Fn(u32) -> Term) -> Self {
        let args = self.args.iter().map(|term| term.filled(arg)).collect();
        Self {
            args,
            ..self.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TagRef {
    /// That of a bare `@reads()` or `@writes()`.
    Untagged,
    Tag(ItemKey),
    /// Another service, by its name in the config file.
    Destination(Name),
}

/// An argument of a tag, as far as the code says what it is: `Viewer.userId`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Term {
    root: TermRoot,
    path: Box<[Name]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermRoot {
    /// What the caller passes as this parameter.
    Param(u32),
    /// The value of a provider.
    Provided(TypeDefId),
    Const(ConstValue),
    /// Nothing says which value it is, so it may be each one.
    Any,
}

impl Default for Term {
    /// Any value.
    fn default() -> Self {
        Self::any()
    }
}

impl Term {
    /// The fields `path` of `root`, outermost first.
    #[must_use]
    pub fn new(root: TermRoot, path: impl IntoIterator<Item = Name>) -> Self {
        // A field of any value is any value too.
        let is_any = root == TermRoot::Any;
        let path = path.into_iter().filter(|_| !is_any).collect();
        Self { root, path }
    }

    /// The one that nobody knows.
    #[must_use]
    pub fn any() -> Self {
        Self::new(TermRoot::Any, [])
    }

    fn filled(&self, arg: &dyn Fn(u32) -> Self) -> Self {
        let TermRoot::Param(param) = self.root else {
            return self.clone();
        };
        let Self { root, path } = arg(param);
        Self::new(root, path.into_iter().chain(self.path.iter().cloned()))
    }

    #[must_use]
    pub const fn root(&self) -> &TermRoot {
        &self.root
    }

    #[must_use]
    pub const fn path(&self) -> &[Name] {
        &self.path
    }
}

/// A value that's written out.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConstValue {
    Text(Box<str>),
    /// The bits of its `f64`, so the order of two says nothing about which is larger.
    Number(u64),
    Boolean(bool),
    /// A case of a union that has no fields.
    Case(TypeDefId, Name),
}

impl ConstValue {
    /// The value of `literal`. `None` for a number that isn't one, and for the kinds that no tag tells apart so far,
    /// like `5MB`.
    #[must_use]
    pub fn of(literal: &Literal) -> Option<Self> {
        match literal {
            Literal::String(text) => Some(Self::Text(text.as_str().into())),
            Literal::Number(number) => Some(Self::Number(number.to_f64()?.to_bits())),
            Literal::Bool(value) => Some(Self::Boolean(*value)),
            Literal::Duration { .. }
            | Literal::Size { .. }
            | Literal::Percent(_)
            | Literal::Rate { .. } => None,
        }
    }
}
