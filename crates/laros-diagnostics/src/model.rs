//! Position-free diagnostic data structures (safe to store inside Salsa queries).

use laros_base::{FilePath, Name, TextRange};

use crate::Code;

/// Which part of a top-level declaration an [`Anchor::Item`] points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemPart {
    Whole,
    Name,
    Param(u32),
    Field(u32),
    Attr(u32),
    Import(u32),
    ImportName(u32, u32),
}

/// Where a diagnostic points.
///
/// Only [`Anchor::Syntax`] and [`Anchor::Text`] carry byte ranges (parsing and
/// raw-text checks re-run on edits anyway). All semantic anchors carry stable
/// position-free IDs so editing comments/whitespace does not invalidate cached
/// diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Anchor {
    /// Lexer, parser, or structural CST validation error.
    Syntax { file: FilePath, range: TextRange },
    /// Non-`.lr` text error (CSS block mapped back to file, Markdown frontmatter, binding file).
    Text { file: FilePath, range: TextRange },
    /// A top-level item or signature part in a file.
    Item {
        file: FilePath,
        item_index: u32,
        part: ItemPart,
    },
    /// An expression inside an item body (`expr_id` is arena index).
    Expr {
        file: FilePath,
        item_index: u32,
        expr_id: u32,
    },
    /// A pattern inside an item body (`pat_id` is arena index).
    Pat {
        file: FilePath,
        item_index: u32,
        pat_id: u32,
    },
    /// A markup element inside an item body (`element_id` is arena index).
    Element {
        file: FilePath,
        item_index: u32,
        element_id: u32,
    },
    /// A whole-file diagnostic (e.g. file kind in wrong folder).
    File(FilePath),
    /// A project-wide diagnostic with no single file.
    Project,
}

impl Anchor {
    /// Returns the file associated with this anchor, or `None` for [`Anchor::Project`].
    #[must_use]
    pub fn file(&self) -> Option<&FilePath> {
        match self {
            Self::Syntax { file, .. }
            | Self::Text { file, .. }
            | Self::Item { file, .. }
            | Self::Expr { file, .. }
            | Self::Pat { file, .. }
            | Self::Element { file, .. }
            | Self::File(file) => Some(file),
            Self::Project => None,
        }
    }

    /// Returns the direct byte range if this anchor carries one (`Syntax` or `Text`).
    #[must_use]
    pub const fn direct_range(&self) -> Option<TextRange> {
        match self {
            Self::Syntax { range, .. } | Self::Text { range, .. } => Some(*range),
            Self::Item { .. }
            | Self::Expr { .. }
            | Self::Pat { .. }
            | Self::Element { .. }
            | Self::File(_)
            | Self::Project => None,
        }
    }
}

/// One typed argument substituted into a [`crate::CodeRow`]'s `{0}`, `{1}`, ... holes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arg {
    Name(Name),
    Ty(Box<str>),
    Count(u32),
    Text(Box<str>),
    Quote(Box<str>),
}

impl Arg {
    /// Renders this argument for substitution into a message template.
    #[must_use]
    pub fn format_value(&self) -> String {
        match self {
            Self::Name(name) => name.as_str().to_owned(),
            Self::Ty(ty) | Self::Text(ty) | Self::Quote(ty) => ty.to_string(),
            Self::Count(n) => n.to_string(),
        }
    }
}

/// One link in a diagnostic provenance chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    pub at: Anchor,
    pub text: Box<str>,
    pub note: Box<str>,
}

/// Where a [`Change::Text`] edit applies relative to its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    Before,
    After,
    Replace,
}

/// One atomic change within a suggested [`Edit`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Change {
    Text {
        at: Anchor,
        place: Place,
        text: String,
    },
    Rename {
        file: FilePath,
        to: FilePath,
    },
}

/// A machine-applicable fix proposed by a diagnostic (`laros fix` / LSP quick fix).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Edit {
    pub changes: Box<[Change]>,
    /// `true` when applying the edit preserves runtime semantics (spelling/syntax only).
    pub safe: bool,
}

/// One structured compiler diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    pub code: Code,
    pub anchor: Anchor,
    pub args: Box<[Arg]>,
    pub chain: Box<[Link]>,
    pub edit: Option<Edit>,
    pub allow_on: Option<Anchor>,
    pub more: u32,
}

impl Diagnostic {
    /// Constructs a simple diagnostic with no chain, edit, or `@allow` target.
    #[must_use]
    pub fn new(code: Code, anchor: Anchor, args: impl Into<Box<[Arg]>>) -> Self {
        Self {
            code,
            anchor,
            args: args.into(),
            chain: Box::new([]),
            edit: None,
            allow_on: None,
            more: 0,
        }
    }

    /// Attaches a machine-applicable [`Edit`] to this diagnostic.
    #[must_use]
    pub fn with_edit(mut self, edit: Edit) -> Self {
        self.edit = Some(edit);
        self
    }

    /// Attaches chain links to this diagnostic.
    #[must_use]
    pub fn with_chain(mut self, chain: impl Into<Box<[Link]>>) -> Self {
        self.chain = chain.into();
        self
    }

    /// Sets the declaration anchor where `@allow(lint, "reason")` can silence this diagnostic.
    #[must_use]
    pub fn with_allow_on(mut self, allow_on: Anchor) -> Self {
        self.allow_on = Some(allow_on);
        self
    }
}

#[cfg(test)]
mod tests {
    use laros_base::TextSize;

    use super::*;

    #[test]
    fn anchor_file_and_direct_range_cover_all_variants() {
        let f = FilePath::new("routes/page.lr").unwrap();
        let r = TextRange::new(TextSize::from(2), TextSize::from(8));

        let cases = [
            (
                Anchor::Syntax {
                    file: f.clone(),
                    range: r,
                },
                Some(&f),
                Some(r),
            ),
            (
                Anchor::Text {
                    file: f.clone(),
                    range: r,
                },
                Some(&f),
                Some(r),
            ),
            (
                Anchor::Item {
                    file: f.clone(),
                    item_index: 0,
                    part: ItemPart::Name,
                },
                Some(&f),
                None,
            ),
            (
                Anchor::Expr {
                    file: f.clone(),
                    item_index: 0,
                    expr_id: 1,
                },
                Some(&f),
                None,
            ),
            (
                Anchor::Pat {
                    file: f.clone(),
                    item_index: 0,
                    pat_id: 2,
                },
                Some(&f),
                None,
            ),
            (
                Anchor::Element {
                    file: f.clone(),
                    item_index: 0,
                    element_id: 3,
                },
                Some(&f),
                None,
            ),
            (Anchor::File(f.clone()), Some(&f), None),
            (Anchor::Project, None, None),
        ];

        for (anchor, expected_file, expected_range) in cases {
            assert_eq!(anchor.file(), expected_file);
            assert_eq!(anchor.direct_range(), expected_range);
        }
    }

    #[test]
    fn arg_format_value_and_diagnostic_builders_work_for_all_variants() {
        assert_eq!(Arg::Name(Name::new("x")).format_value(), "x");
        assert_eq!(Arg::Ty("List<Todo>".into()).format_value(), "List<Todo>");
        assert_eq!(Arg::Count(42).format_value(), "42");
        assert_eq!(Arg::Text("hello".into()).format_value(), "hello");
        assert_eq!(Arg::Quote("`===`".into()).format_value(), "`===`");

        let f = FilePath::new("a.lr").unwrap();
        let edit = Edit {
            changes: vec![Change::Rename {
                file: f.clone(),
                to: FilePath::new("b.lr").unwrap(),
            }]
            .into(),
            safe: true,
        };
        let link = Link {
            at: Anchor::File(f.clone()),
            text: "a".into(),
            note: "here".into(),
        };
        let d = Diagnostic::new(Code::F001, Anchor::File(f.clone()), [Arg::Text("m".into())])
            .with_edit(edit.clone())
            .with_chain([link.clone()])
            .with_allow_on(Anchor::File(f));
        assert_eq!(d.edit, Some(edit));
        assert_eq!(d.chain.as_ref(), &[link]);
        assert!(d.allow_on.is_some());
        assert_eq!(d.more, 0);
    }
}
