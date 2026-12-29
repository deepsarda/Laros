//! A declaration's signature as written, as data (Compiler → 10. The front end → Name
//! resolution: `file_items`): its names, parameters, fields, members and structural shape, with
//! no bodies, no written types, no positions and no comments.
//!
//! The item tree holds one [`Signature`] per declaration, of the declaration's own kind. Written
//! types live strictly in the declaration's signature body so type-only edits backdate
//! `file_items`. What's code (an attribute's arguments, a default, a constant's value, a config
//! setting's value) lives in the declaration's body or signature body instead; the signature
//! records only structural facts (such as whether a default or a constant's type is written, and
//! whether a union member is a type rather than a case).

mod lower;

use std::iter;

use laros_base::{ItemKind, Name};

use crate::declared::right_name;

pub(super) use lower::lower_signature;
pub(crate) use lower::{constraints, has_token, setting_key};

/// One declaration's signature, by its kind. Its variant is always the one of the item's
/// [`ItemKind`] ([`Signature::kind`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Signature {
    Function(FunctionSig),
    Component(CallableSig),
    Page(CallableSig),
    Layout(CallableSig),
    /// A store's signature is its name: everything else is its body.
    Store,
    Record(RecordSig),
    Union(UnionSig),
    /// A newtype's wrapped type lives in its signature body.
    Newtype,
    /// An interface's functions are items of their own.
    Interface,
    /// An `impl`'s types are its key's name, and its functions are items of their own.
    Impl,
    Collection(CollectionSig),
    Tag {
        params: Vec<Param>,
    },
    /// A session's type is its key's name.
    Session,
    /// A cookie's type lives in its signature body.
    Cookie,
    /// A metric's type lives in its signature body.
    Metric,
    /// The settings' names and the `env` entries, in written order. The settings' values are
    /// the config's body.
    Config {
        items: Vec<ConfigItem>,
    },
    Tokens {
        groups: Vec<TokenGroup>,
    },
    Theme {
        groups: Vec<TokenGroup>,
    },
    /// A test's name is its key's name, and the rest is its body.
    Test,
    /// A constant's value is its body and its written type is in its signature body.
    /// `has_type` distinguishes `const { a, b } = c` (no type, no lost name) from a value
    /// declaration whose name error recovery lost.
    Constant {
        has_type: bool,
    },
    /// A setup statement is all body.
    Setup,
}

impl Signature {
    /// The kind of declaration this signature is a signature of.
    #[must_use]
    pub fn kind(&self) -> ItemKind {
        match self {
            Self::Function(_) => ItemKind::Function,
            Self::Component(_) => ItemKind::Component,
            Self::Page(_) => ItemKind::Page,
            Self::Layout(_) => ItemKind::Layout,
            Self::Store => ItemKind::Store,
            Self::Record(_) => ItemKind::Record,
            Self::Union(_) => ItemKind::Union,
            Self::Newtype => ItemKind::Newtype,
            Self::Interface => ItemKind::Interface,
            Self::Impl => ItemKind::Impl,
            Self::Collection(_) => ItemKind::Collection,
            Self::Tag { .. } => ItemKind::Tag,
            Self::Session => ItemKind::Session,
            Self::Cookie => ItemKind::Cookie,
            Self::Metric => ItemKind::Metric,
            Self::Config { .. } => ItemKind::Config,
            Self::Tokens { .. } => ItemKind::Tokens,
            Self::Theme { .. } => ItemKind::Theme,
            Self::Test => ItemKind::Test,
            Self::Constant { .. } => ItemKind::Constant,
            Self::Setup => ItemKind::Setup,
        }
    }

    /// Whether a field or a case has no name that can be used, like the `async` of `boolean async`.
    pub(crate) fn has_part_without_name(&self) -> bool {
        if let Self::Record(RecordSig { fields, .. })
        | Self::Collection(CollectionSig { fields, .. }) = self
        {
            fields.iter().any(|field| field.name.is_missing())
        } else if let Self::Union(UnionSig { members, .. }) = self {
            // A member that is a type of its own may have none, like `Self`.
            members
                .iter()
                .any(|member| !member.is_type && member.name.is_missing())
        } else {
            false
        }
    }

    /// A config's `env` entries, nested settings' included, in written order; none for any
    /// other declaration.
    #[must_use]
    pub fn env_entries(&self) -> Vec<&EnvEntry> {
        let Self::Config { items } = self else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut stack: Vec<std::slice::Iter<'_, ConfigItem>> = vec![items.iter()];
        while let Some(level) = stack.last_mut() {
            match level.next() {
                Some(ConfigItem::Env(entry) | ConfigItem::StrayEnv(entry)) => out.push(entry),
                Some(ConfigItem::Setting(setting)) => stack.push(setting.items.iter()),
                None => {
                    stack.pop();
                }
            }
        }
        out
    }
}

/// A function's signature names: its type parameters and parameters. Its return type, parameter
/// types and clauses live in its signature body.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FunctionSig {
    pub type_params: Vec<Name>,
    pub params: Vec<Param>,
}

/// A component's, page's or layout's signature names. A page and a layout have no type parameters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CallableSig {
    pub type_params: Vec<Name>,
    pub params: Vec<Param>,
}

/// One parameter: `@attr Type name = default`, or one written as a function,
/// `void mark(boolean done)`. One lost to an error, like the `{ id }` of `f({ id }, number n)`,
/// keeps its place in its list, with no name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    pub attrs: Vec<Name>,
    pub name: Name,
    /// The parameters of a parameter written as a function.
    pub params: Option<Vec<Param>>,
    /// Whether it has a default. The default is code, in the signature body.
    pub has_default: bool,
}

/// A record's signature: its type parameters and fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct RecordSig {
    pub type_params: Vec<Name>,
    pub fields: Vec<Field>,
}

/// A collection's signature: its folder and fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CollectionSig {
    /// The folder its entries are read from, as the string spells it.
    pub folder: Option<Box<str>>,
    pub fields: Vec<Field>,
}

/// One field of a record or a collection: `@attr Type name = default`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Field {
    pub attrs: Vec<Name>,
    pub name: Name,
    /// Whether it has a default. The default is code, in the signature body.
    pub has_default: bool,
}

/// A union's signature: its type parameters and members.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct UnionSig {
    pub type_params: Vec<Name>,
    pub members: Vec<Member>,
}

impl UnionSig {
    /// The names of the cases, in written order: a member that is a type of its own is none,
    /// and neither is one that lost its name to an error.
    pub fn cases(&self) -> impl Iterator<Item = &Name> {
        self.members
            .iter()
            .filter(|member| !member.is_type && !member.name.is_missing())
            .map(|member| &member.name)
    }

    /// The names a use of a case may have, in written order: the cases', and after one that
    /// starts with a lowercase letter the name it's to have. The use has no error of its own
    /// with either (Lexical structure → Names, rule 7).
    pub fn names_of_cases(&self) -> impl Iterator<Item = Name> {
        self.cases()
            .flat_map(|case| iter::once(case.clone()).chain(right_name(case, true)))
    }
}

/// One member of a union: a type (`string`), a tag (`Empty`), or a tag with fields
/// (`Circle(number radius)`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Member {
    pub attrs: Vec<Name>,
    /// Whether this member is a type of its own rather than a named case.
    pub is_type: bool,
    pub name: Name,
    pub params: Option<Vec<Param>>,
}

/// One thing a config holds, in written order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConfigItem {
    Setting(Setting),
    Env(EnvEntry),
    /// A variable of `env` with no `env` block around it, which is an error, or in one with a `:`
    /// after the `env`. It's declared all the same.
    StrayEnv(EnvEntry),
}

/// One config setting: its name and what's nested in it. Its value is code, in the body, where
/// `Stmt::Setting` holds it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Setting {
    pub key: SettingKey,
    pub items: Vec<ConfigItem>,
}

/// A setting's name: a name, or a map's key written as a string.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SettingKey {
    Name(Name),
    Text(Box<str>),
    /// No name is written (a list's entry), or error recovery lost it.
    Missing,
}

impl SettingKey {
    /// The key it spells. A map's key may be written as a name or as a string, and both spell
    /// the one key.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Name(name) => Some(name.as_str()),
            Self::Text(text) => Some(text),
            Self::Missing => None,
        }
    }
}

/// One `env` entry: `@attr public Type NAME = default`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvEntry {
    pub attrs: Vec<Name>,
    pub is_public: bool,
    pub name: Name,
    /// Whether it has a default. The default is code, in the config's body.
    pub has_default: bool,
}

/// A named group of design tokens in `tokens` or a `theme`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TokenGroup {
    pub name: Name,
    pub entries: Vec<TokenEntry>,
}

/// One design token: its name and its value as written, tokens one space apart.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TokenEntry {
    pub name: Name,
    pub value: Box<str>,
}
