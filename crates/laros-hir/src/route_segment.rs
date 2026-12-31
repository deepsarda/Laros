//! What a folder under `routes/` stands for in an address (API reference → 13.3 Files, folders and routes, its row
//! `[param]`, `[...path]`, `(group)`).

use std::fmt;

use laros_base::{FilePath, Name};

/// One part of an address, between two `/`, as the folder for it is named.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RouteSegment {
    /// `pricing`: this text and no other.
    Plain(Name),
    /// `[slug]`: any one part.
    Param(Name),
    /// `[...path]`: all the parts that are left, at least one.
    TheRest(Name),
}

impl RouteSegment {
    /// The address of `file`, a file under `routes/`. A folder in parentheses, like `(app)`, adds nothing to it.
    #[must_use]
    pub fn of_file(file: &FilePath) -> Vec<Self> {
        let folders = file.parent().unwrap_or_default().split('/').skip(1);
        let is_group = |it: &&str| it.starts_with('(') && it.ends_with(')');
        folders.filter(|it| !is_group(it)).map(Self::new).collect()
    }

    /// [`of_file`](Self::of_file) with the names of the groups in it, as somebody writes it who takes them for a part of
    /// the address: `/app/todos` for `routes/(app)/todos/page.lr`.
    #[must_use]
    pub fn of_file_with_groups(file: &FilePath) -> Vec<Self> {
        let folders = file.parent().unwrap_or_default().split('/').skip(1);
        let names = folders.map(|it| it.trim_matches(['(', ')']));
        names.map(Self::new).collect()
    }

    /// The parts of `address`, which is written like `/old-blog/[slug]`.
    #[must_use]
    pub fn of_address(address: &str) -> Vec<Self> {
        let parts = address.split('/').filter(|it| !it.is_empty());
        parts.map(Self::new).collect()
    }

    /// The part that's written as `text`: `[slug]`.
    fn new(text: &str) -> Self {
        let in_brackets = text.strip_prefix('[').and_then(|it| it.strip_suffix(']'));
        let Some(name) = in_brackets else {
            return Self::Plain(Name::new(text));
        };
        match name.strip_prefix("...") {
            Some(name) => Self::TheRest(Name::new(name)),
            None => Self::Param(Name::new(name)),
        }
    }

    /// The name of the parameter that it fills, for a folder in brackets.
    #[must_use]
    pub const fn param(&self) -> Option<&Name> {
        match self {
            Self::Plain(_) => None,
            Self::Param(name) | Self::TheRest(name) => Some(name),
        }
    }
}

impl fmt::Display for RouteSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain(name) => f.write_str(name.as_str()),
            Self::Param(name) => write!(f, "[{}]", name.as_str()),
            Self::TheRest(name) => write!(f, "[...{}]", name.as_str()),
        }
    }
}
