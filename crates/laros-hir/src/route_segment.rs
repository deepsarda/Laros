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
        folders.filter_map(Self::of_folder).collect()
    }

    /// What `folder` adds to an address, or `None` for a group.
    fn of_folder(folder: &str) -> Option<Self> {
        let between = |start, end| folder.strip_prefix(start)?.strip_suffix(end);
        if between('(', ')').is_some() {
            return None;
        }
        let Some(name) = between('[', ']') else {
            return Some(Self::Plain(Name::new(folder)));
        };
        Some(match name.strip_prefix("...") {
            Some(name) => Self::TheRest(Name::new(name)),
            None => Self::Param(Name::new(name)),
        })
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
