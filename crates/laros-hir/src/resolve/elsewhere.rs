//! A name that its file doesn't know and that another file of the project declares: which declarations
//! it can mean, and the lines of the error that say how to import them (Language specification →
//! Declarations → Scope, "To use the one in `lib/shop.lr`, import it at the top").
//!
//! Name lookup reads no other file for this. It only notes the name ([`MissingName`]), and what shows
//! the errors looks for the files. So a new declaration anywhere resolves no body again.

use std::cmp::Reverse;

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Code, Diagnostic, Edit, Message, NoteId,
    messages::{F007, F034},
};

use crate::declared_names::{DeclaredName, Sharing};
use crate::exports::is_visible_to;
use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::{ItemKind, Shared};
use crate::new_import::ImportingFile;
use crate::scope::path_from_root;

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::{Namespace, Next, Place};
use super::nearest::Wanted;

/// A name found nowhere, whose error an import could mend.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MissingName {
    pub name: Name,
    pub used_as: UsedAs,
    /// The code and the place of an error that only says that the name is missing: `F034` for a type.
    pub plain: (Code, Anchor),
    /// Those of the error it has: another one for a word that has a row of its own, like `Error`. That
    /// error may be gone again, where one about the code around it stands for it.
    pub reported: (Code, Anchor),
}

/// What a name found nowhere is used as, as far as that says which declaration it can mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UsedAs {
    /// A value by itself, like the `cart` of `show(cart)`.
    Value,
    /// What's called: `cart()`, or `UserId("u_1")`.
    Called,
    /// What has a member or an item: `cart.total`, `carts[0]`.
    Holder,
    /// The function that gives the paths of a page when the app is built: `@shared(paths: articlePaths())`.
    PathsOfAPage,
    /// The function that a `mock` replaces.
    Mocked,
    /// The tag of a `@reads` or a `@writes`.
    Tag,
    /// A type.
    Type,
    /// What a `uses` clause names: a type or a store.
    Used,
    /// A tag in markup: `<Card />`.
    Element,
}

impl UsedAs {
    /// What a name is used as that's looked up in `namespace` and written as `wanted`, or `None` where
    /// no import of the project's could mend it.
    fn of(namespace: Namespace<'_>, wanted: Wanted) -> Option<Self> {
        Some(match namespace {
            Namespace::Value { next, place } => match (place, next) {
                // What's imported can't be set, and no function of the project is the tag of a string.
                (Place::Target, _) | (_, Next::Text { .. }) => return None,
                (Place::Tag, _) => Self::Tag,
                (Place::Paths, _) => Self::PathsOfAPage,
                (Place::Mocked, _) => Self::Mocked,
                (Place::Indexed, _) | (Place::Any, Next::Member { .. }) => Self::Holder,
                (Place::Any, Next::Arguments) => Self::Called,
                (Place::Any, Next::Other) => Self::Value,
            },
            // A case, or a name that the pattern itself declares.
            Namespace::CasePattern { qualified: false } => return None,
            Namespace::Type if wanted == Wanted::TypeHead => return None,
            Namespace::Type if wanted == Wanted::Used => Self::Used,
            Namespace::Type | Namespace::IsTarget | Namespace::CasePattern { qualified: true } => {
                Self::Type
            }
            Namespace::Component => Self::Element,
        })
    }

    /// Whether a declaration of `kind` can stand there. A cookie and a metric never do: they belong in a
    /// server file, which shares neither.
    fn takes(self, kind: ItemKind) -> bool {
        match self {
            Self::Value => matches!(
                kind,
                ItemKind::Function | ItemKind::Constant | ItemKind::Tag
            ),
            // `UserId("u_1")` builds a newtype, and `Account(asha)` a union's value.
            Self::Called => matches!(
                kind,
                ItemKind::Function | ItemKind::Tag | ItemKind::Newtype | ItemKind::Union
            ),
            Self::Holder => {
                kind.is_type()
                    || matches!(kind, ItemKind::Constant | ItemKind::Tag | ItemKind::Store)
            }
            Self::PathsOfAPage | Self::Mocked => kind == ItemKind::Function,
            Self::Tag => kind == ItemKind::Tag,
            Self::Type => kind.is_type(),
            Self::Used => kind.is_type() || kind == ItemKind::Store,
            Self::Element => matches!(
                kind,
                ItemKind::Component | ItemKind::Store | ItemKind::Page | ItemKind::Layout
            ),
        }
    }

    /// Whether the function that a file of the kind `declared_in` shares with `word` can be used so in a
    /// file of the kind `used_in` (Language specification → Modules → What a module shares).
    fn may_run(self, word: Shared, declared_in: FileKind, used_in: FileKind) -> bool {
        if self == Self::Mocked {
            return word == Shared::Expose;
        }
        let is_server = matches!(used_in, FileKind::Server | FileKind::RouteServer);
        match declared_in {
            // "It holds database calls only" (rule 5).
            FileKind::Server | FileKind::RouteServer | FileKind::Client | FileKind::Worker
                if used_in == FileKind::Database =>
            {
                false
            }
            FileKind::Server | FileKind::RouteServer => {
                word == Shared::Expose || is_server || self == Self::PathsOfAPage
            }
            FileKind::Client | FileKind::Worker => !is_server,
            FileKind::Page
            | FileKind::Layout
            | FileKind::NotFound
            | FileKind::Forbidden
            | FileKind::Database
            | FileKind::Component
            | FileKind::Store
            | FileKind::Content
            | FileKind::Test
            | FileKind::Tokens
            | FileKind::Config
            | FileKind::Ordinary
            | FileKind::Ignored => true,
        }
    }
}

impl ResolveCtx<'_> {
    /// Notes `name`, found nowhere at `at`, for the error about it, which is the first one behind the
    /// `errors_before`. It's none where what's around the name has the error. An `impl`'s own type isn't
    /// noted in it: the `impl` only works in the file that declares the type, so an import doesn't mend it.
    pub(super) fn note_missing(
        &mut self,
        name: &Name,
        (namespace, wanted): (Namespace<'_>, Wanted),
        at: ResolveAnchor,
        errors_before: usize,
    ) {
        let (Some(used_as), Some(error)) = (
            UsedAs::of(namespace, wanted),
            self.out.diagnostics.get(errors_before),
        ) else {
            return;
        };
        if self.impl_type() == Some(name.as_str()) {
            return;
        }
        let reported = (error.code(), error.anchor.clone());
        let code = if matches!(namespace, Namespace::Type | Namespace::IsTarget) {
            Code::F034
        } else {
            Code::F007
        };
        self.out.missing.push(MissingName {
            name: name.clone(),
            used_as,
            plain: (code, self.anchor(at)),
            reported,
        });
    }
}

/// How many files an error names.
const MOST_FILES: usize = 3;

/// The error about the name `missing` in the file `user`, with a line for each file that it can be
/// imported from, of those that `declare` it: the ones in the nearest folders first. Below them stands the
/// near name that `error`, the one it has, offers.
///
/// With one such file, its edit writes the import, unless the user `is_broken`: where an import goes, and what
/// the file already imports, is only sure in a file that's written as Laros is.
///
/// `None` with no such file, where `error` says what there is to say.
#[must_use]
pub fn with_imports(
    error: &Diagnostic,
    missing: &MissingName,
    user: ImportingFile<'_>,
    is_broken: bool,
    declare: &[DeclaredName],
) -> Option<Diagnostic> {
    let mut files: Vec<&FilePath> = declare
        .iter()
        .filter(|&declared| missing.can_mean(declared, user.path))
        .map(|declared| &declared.file)
        .collect();
    files.dedup();
    files.sort_by_key(|file| Reverse(folders_in_common(file, user.path)));
    if files.is_empty() {
        return None;
    }

    let import = |file: &FilePath| {
        let place = Arg::At(Anchor::File(file.clone()));
        let name = Arg::Name(missing.name.clone());
        NoteId::ImportFromFile.with([place, name, path_from_root(file).into()])
    };
    let mut lines: Vec<Arg> = files
        .iter()
        .take(MOST_FILES)
        .map(|&file| import(file))
        .collect();
    match files.len().saturating_sub(MOST_FILES) {
        0 => {}
        1 => lines.push(NoteId::OneMoreFileHasOne.into()),
        more => {
            let more = Arg::Count(u32::try_from(more).unwrap_or(u32::MAX));
            lines.push(NoteId::MoreFilesHaveOne.with([more]));
        }
    }
    let near = error.message.word("near");
    if let Some(near) = near {
        lines.push(NoteId::DidYouMeanTheKeyword.with([near.clone()]));
    }

    let (code, at) = missing.plain.clone();
    let name = missing.name.clone();
    let imports = NoteId::Lines.with(lines);
    let message: Message = if code == Code::F034 {
        F034::InOtherFiles { name, imports }.into()
    } else {
        F007::InOtherFiles { name, imports }.into()
    };
    let edit = match files[..] {
        [only] if !is_broken => Some(Edit {
            changes: Box::new([user.import(&missing.name, only)]),
            // With a near name, it goes by one of two meanings.
            safe: near.is_none(),
        }),
        _ => None,
    };
    Some(Diagnostic {
        repeats: error.repeats,
        edit,
        ..Diagnostic::new(message, at)
    })
}

impl MissingName {
    /// Whether `declared` is what the name means in the file `user`, once it's imported there.
    fn can_mean(&self, declared: &DeclaredName, user: &FilePath) -> bool {
        let Some(Sharing { visibility, word }) = declared.sharing else {
            return false;
        };
        let (declared_in, used_in) = (
            classify_file_kind(&declared.file).kind,
            classify_file_kind(user).kind,
        );
        declared.name == self.name
            && declared.file != *user
            && self.used_as.takes(declared.kind)
            && is_visible_to(visibility, used_in)
            && (declared.kind != ItemKind::Function
                || self.used_as.may_run(word, declared_in, used_in))
    }
}

/// How many folders, from the project's root on, both files are in.
fn folders_in_common(file: &FilePath, other: &FilePath) -> usize {
    let pairs = file.segments().zip(other.segments());
    pairs.take_while(|(one, other)| one == other).count()
}
