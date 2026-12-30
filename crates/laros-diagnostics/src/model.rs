//! The diagnostic value every stage makes (Compiler → 12. Diagnostics → What a diagnostic is).
//!
//! It holds no words and no position except a [`Anchor::Syntax`] or [`Anchor::Text`] range:
//! its place is an anchor, and its sentences come from the message's table when it's printed. So an
//! answer that holds it comes out equal after an edit that only moves code.

use std::time::Duration;

use laros_base::{FilePath, Name};

use crate::messages::T015;
use crate::{Anchor, Code, Message, NoteId, nearest_name};

/// One thing a message names, filling one hole of its sentences.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Arg {
    /// A name of the code.
    Name(Name),
    /// A type, as Laros writes it. Until type checking has its type value, the printed text.
    Ty(Box<str>),
    /// A number.
    Count(u32),
    /// A length of time, printed like `60 s`.
    Duration(Duration),
    /// Any other text that names one thing: a package's name, a route's path, the code a fix says
    /// to write. A line shows as much of it as of a quote. A file of the project is an
    /// [`Self::At`] with its [`Anchor::File`], whose path always stands whole.
    Text(Box<str>),
    /// Code to quote, by its anchor: printed from the tree, never retyped.
    Quote(Anchor),
    /// Another place, by its anchor: printed `path:line` when the message is printed, the path
    /// from the project root, as at the end of a message's first line.
    At(Anchor),
    /// The line of another place in the same file, by its anchor: printed as its number.
    Line(Anchor),
    /// A fixed note from the catalogue, with holes of its own.
    Note(NoteId, Box<[Arg]>),
}

/// One line of a chain: the code at `at`, quoted, and its note.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    pub at: Anchor,
    pub note: Arg,
}

/// Where a [`Change::Text`] writes, relative to its anchored node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    Before,
    After,
    Replace,
}

/// One change of an [`Edit`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Change {
    /// Writes `text` before, after or in place of the anchored node.
    Text {
        at: Anchor,
        place: Place,
        text: String,
    },
    /// Renames a file, changing nothing in it.
    Rename { file: FilePath, to: FilePath },
}

/// What `laros fix` can write for a diagnostic, and the editor offers as a quick fix.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Edit {
    pub changes: Box<[Change]>,
    /// `true` when applying it can't change what the code does: only its spelling changes.
    pub safe: bool,
}

impl Edit {
    /// One safe change writing `text` in place of the node at `at`.
    #[must_use]
    pub fn safe_replace(at: Anchor, text: impl Into<String>) -> Self {
        Self {
            safe: true,
            ..Self::unsafe_replace(at, text)
        }
    }

    /// [`Self::safe_replace`], where what was meant is a guess, or the code does something else afterwards.
    #[must_use]
    pub fn unsafe_replace(at: Anchor, text: impl Into<String>) -> Self {
        Self {
            changes: Box::new([Change::Text {
                at,
                place: Place::Replace,
                text: text.into(),
            }]),
            safe: false,
        }
    }
}

/// One error or warning the compiler reports.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    /// What it says.
    pub message: Message,
    /// Where it points.
    pub anchor: Anchor,
    /// The links between two ends: empty for most.
    pub chain: Box<[Link]>,
    /// What `laros fix` can write, when it can.
    pub edit: Option<Edit>,
    /// A lint's: the declaration whose `@allow` silences it.
    pub allow_on: Option<Anchor>,
    /// Other copies of the same mistake, set when the list is collected; 0 for most.
    pub more: u32,
    /// It only says again what another error does, on its line or another, or may only follow from one, as
    /// far as the stage that found it can tell. [One per line](crate::one_per_line()) leaves it out.
    pub repeats: bool,
    /// It's about a word that [gives way](crate::words::WordRow::yields) to the row of a name on its
    /// line, like the `new` of `new Date()`.
    pub yields: bool,
}

impl Diagnostic {
    /// A diagnostic with no chain, edit or `@allow` target.
    #[must_use]
    pub fn new(message: impl Into<Message>, anchor: Anchor) -> Self {
        Self {
            message: message.into(),
            anchor,
            chain: Box::new([]),
            edit: None,
            allow_on: None,
            more: 0,
            repeats: false,
            yields: false,
        }
    }

    /// The error that `callee` has no parameter called `name`, a name that stands `at`. Gives the one of `left`, the
    /// parameters without an argument yet, that it's nearly the name of, or names them all. Each says whether it's an
    /// option, which is shown with its `:`.
    #[must_use]
    pub fn no_parameter(at: Anchor, callee: &str, name: &str, left: &[(Name, bool)]) -> Self {
        let Some(near) = nearest_name(name, left.iter().map(|(name, _)| name.as_str())) else {
            if left.is_empty() {
                return Self::new(T015::NothingByName { callee, name }, at);
            }
            let colon = |is_option| if is_option { ":" } else { "" };
            let left = left.iter();
            let left = left.map(|(name, is_option)| format!("{name}{}", colon(*is_option)));
            let left = Arg::names(NoteId::Names, left.map(|it| Name::new(&it)));
            return Self::new(T015::UnknownArgName { callee, name, left }, at);
        };
        let edit = Edit::unsafe_replace(at.clone(), near);
        Self::new(T015::NearArgName { callee, name, near }, at).with_edit(edit)
    }

    /// The error that an argument of `callee` has no name in front, where it could be for each of `names`. Where
    /// that's one, `has_fix` says whether a quick fix writes it.
    #[must_use]
    pub fn without_name(at: Anchor, callee: &str, names: &[&Name], has_fix: bool) -> Self {
        let &[name] = names else {
            let names = names.iter().map(|name| Name::new(&format!("{name}:")));
            let names = Arg::names(NoteId::Names, names);
            return Self::new(T015::SeveralOptions { callee, names }, at);
        };
        let name = name.clone();
        let (place, text) = (Place::Before, format!("{name}: "));
        let mut error = Self::new(T015::OptionByPosition { name, callee }, at.clone());
        let changes = Box::new([Change::Text { at, place, text }]);
        let safe = false;
        error.edit = has_fix.then_some(Edit { changes, safe });
        error
    }

    /// Its message's code.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.message.code()
    }

    /// Attaches what `laros fix` can write.
    #[must_use]
    pub fn with_edit(mut self, edit: Edit) -> Self {
        self.edit = Some(edit);
        self
    }

    /// Attaches the chain's links.
    #[must_use]
    pub fn with_chain(mut self, chain: impl Into<Box<[Link]>>) -> Self {
        self.chain = chain.into();
        self
    }

    /// Sets the declaration whose `@allow(lint, "reason")` silences this lint.
    #[must_use]
    pub fn with_allow_on(mut self, allow_on: Anchor) -> Self {
        self.allow_on = Some(allow_on);
        self
    }

    /// Every anchor this diagnostic holds, its own first: the chain's, the edit's changes',
    /// its `@allow` target's and its quotes', nested notes included.
    pub fn anchors_mut(&mut self) -> impl Iterator<Item = &mut Anchor> {
        let args = self.message.args_mut().iter_mut();
        let args = args.flat_map(Arg::anchors_mut);
        let chain = self
            .chain
            .iter_mut()
            .flat_map(|link| std::iter::once(&mut link.at).chain(link.note.anchors_mut()));
        let edit = self
            .edit
            .iter_mut()
            .flat_map(|edit| edit.changes.iter_mut())
            .filter_map(|change| match change {
                Change::Text { at, .. } => Some(at),
                Change::Rename { .. } => None,
            });
        std::iter::once(&mut self.anchor)
            .chain(args)
            .chain(chain)
            .chain(edit)
            .chain(self.allow_on.iter_mut())
    }
}

/// The most names that a message lists (Compiler -> 12. Diagnostics -> A nearest name, rule 5).
const MOST_LISTED: usize = 10;

impl From<Name> for Arg {
    fn from(name: Name) -> Self {
        Self::Name(name)
    }
}

impl From<&str> for Arg {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<&String> for Arg {
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<String> for Arg {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<u32> for Arg {
    fn from(count: u32) -> Self {
        Self::Count(count)
    }
}

/// A note with no holes.
impl From<NoteId> for Arg {
    fn from(note: NoteId) -> Self {
        Self::Note(note, Box::new([]))
    }
}

impl NoteId {
    /// The note with its holes filled, or with the items of its [list](Self::is_list).
    #[must_use]
    pub fn with<T: Into<Arg>>(self, args: impl IntoIterator<Item = T>) -> Arg {
        Arg::Note(self, args.into_iter().map(Into::into).collect())
    }
}

impl Arg {
    /// The names there are, as the list `list`: the first ten, and then how many more.
    #[must_use]
    pub fn names(list: NoteId, names: impl IntoIterator<Item = Name>) -> Self {
        let mut names = names.into_iter();
        let mut items: Vec<Self> = names.by_ref().take(MOST_LISTED).map(Self::Name).collect();
        let more = names.count();
        if more > 0 {
            let more = Self::Count(u32::try_from(more).unwrap_or(u32::MAX));
            items.push(Self::Note(NoteId::More, Box::new([more])));
        }
        Self::Note(list, items.into())
    }

    /// The anchors this argument quotes or names the place of, a note's arguments' included.
    fn anchors_mut(&mut self) -> Box<dyn Iterator<Item = &mut Anchor> + '_> {
        match self {
            Self::Quote(anchor) | Self::At(anchor) | Self::Line(anchor) => {
                Box::new(std::iter::once(anchor))
            }
            Self::Note(_, args) => Box::new(args.iter_mut().flat_map(Self::anchors_mut)),
            Self::Name(_) | Self::Ty(_) | Self::Count(_) | Self::Duration(_) | Self::Text(_) => {
                Box::new(std::iter::empty())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use laros_base::{ItemKey, ItemKind, ItemName, TextSize};

    use super::*;
    use crate::messages::F020;
    use crate::{BodyNode, BodyPart, BodyRef, ItemPart, MessageLine, ShownCode, Source};

    fn item_key(file: &FilePath) -> ItemKey {
        ItemKey {
            file: file.clone(),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new("f")),
            nth: 0,
            container: None,
        }
    }

    fn body_anchor(file: &FilePath, node: BodyNode) -> Anchor {
        Anchor::Body {
            body: BodyRef {
                item: item_key(file),
                part: BodyPart::Block,
            },
            node,
        }
    }

    #[test]
    fn anchor_file_and_direct_range_cover_all_variants() {
        let f = FilePath::new("routes/page.lr").unwrap();
        let r = laros_base::TextRange::new(TextSize::from(2), TextSize::from(8));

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
                    item: item_key(&f),
                    part: ItemPart::Name,
                },
                Some(&f),
                None,
            ),
            (body_anchor(&f, BodyNode::Expr(1)), Some(&f), None),
            (body_anchor(&f, BodyNode::Pat(2)), Some(&f), None),
            (body_anchor(&f, BodyNode::Element(3)), Some(&f), None),
            (Anchor::File(f.clone()), Some(&f), None),
            (Anchor::Project, None, None),
        ];

        for (anchor, expected_file, expected_range) in cases {
            assert_eq!(anchor.file(), expected_file);
            assert_eq!(anchor.direct_range(), expected_range);
        }
    }

    /// Quotes every anchor as the same code.
    struct FixedSource(&'static str);

    impl Source for FixedSource {
        fn quote(&self, _anchor: &Anchor, line: MessageLine) -> Option<ShownCode> {
            Some(ShownCode::of(self.0, line))
        }
    }

    #[test]
    fn arg_format_value_and_diagnostic_builders_work_for_all_variants() {
        let source = FixedSource("`===`");
        assert_eq!(
            Arg::Name(Name::new("x")).print(&source, MessageLine::First),
            "x"
        );
        assert_eq!(
            Arg::Ty("List<Todo>".into()).print(&source, MessageLine::First),
            "List<Todo>"
        );
        assert_eq!(Arg::Count(42).print(&source, MessageLine::First), "42");
        assert_eq!(
            Arg::Text("hello".into()).print(&source, MessageLine::First),
            "hello"
        );
        assert_eq!(
            Arg::Quote(Anchor::Project).print(&source, MessageLine::First),
            "`===`"
        );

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
            note: Arg::Text("here".into()),
        };
        let message = || {
            Message::from(F020 {
                found: "m",
                right: "n",
                kind: "fix",
            })
        };
        let d = Diagnostic::new(message(), Anchor::File(f.clone()))
            .with_edit(edit.clone())
            .with_chain([link.clone()])
            .with_allow_on(Anchor::File(f.clone()));
        assert_eq!(
            d,
            Diagnostic {
                message: message(),
                anchor: Anchor::File(f.clone()),
                chain: Box::new([link]),
                edit: Some(edit),
                allow_on: Some(Anchor::File(f)),
                more: 0,
                repeats: false,
                yields: false,
            }
        );
    }
}
