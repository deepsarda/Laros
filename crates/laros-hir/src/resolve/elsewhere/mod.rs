//! A name that its file doesn't know and that another file of the project declares: which declarations
//! it can mean, and the lines of the error that say how it's reached there (Language specification →
//! Declarations → Scope, "To use the one in `lib/shop.lr`, import it at the top").
//!
//! Name lookup reads no other file for this. It only notes the name ([`MissingName`]), and what shows
//! the errors looks for the files. So a new declaration anywhere resolves no body again.

mod used_as;
mod way;

use std::cmp::Reverse;
use std::collections::BTreeSet;

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    Anchor, Arg, Code, Diagnostic, Edit, Message, NoteId,
    messages::{F007, F034, F061},
};

use crate::declared_names::DeclaredName;
use crate::new_import::ImportingFile;

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::Namespace;
use super::nearest::Wanted;

pub use used_as::UsedAs;
pub(super) use used_as::takes_an_impl;
use way::Way;

/// A name found nowhere, whose error another file could mend.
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

impl ResolveCtx<'_> {
    /// Notes `name`, found nowhere at `at`, for the error about it, which is the first one behind the
    /// `errors_before`. It's none where what's around the name has the error.
    pub(super) fn note_missing(
        &mut self,
        name: &Name,
        (namespace, wanted): (Namespace<'_>, Wanted),
        at: ResolveAnchor,
        errors_before: usize,
    ) {
        let used_as = if self.impl_type() == Some(name.as_str()) {
            Some(UsedAs::Implemented)
        } else {
            UsedAs::of(namespace, wanted)
        };
        let (Some(used_as), Some(error)) = (used_as, self.out.diagnostics.get(errors_before))
        else {
            return;
        };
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

/// The file that misses a name.
#[derive(Debug, Clone, Copy)]
pub struct FileOfUse<'a> {
    pub importing: ImportingFile<'a>,
    /// Whether it has an error about how it's written.
    pub is_broken: bool,
    /// The names that its bodies and signatures declare for variables, parameters and type parameters.
    pub names_in_bodies: &'a BTreeSet<Name>,
}

/// The error about the name `missing` in the file `user`, with what to do for each file that has it, of those
/// that `declare` it: the ones in the nearest folders first. It tells of the files where that takes the
/// [least](Way) alone. The near name that `error`, the one it has, offers stands below those, or above them
/// where the name can't be used yet or isn't the same. A word of another language, whose error says what Laros has
/// for it, keeps that one there.
///
/// With one file and nothing to do but an import, its edit writes that, unless the user is broken: where an import
/// goes, and what the file already imports, is only sure in a file that's written as Laros is.
///
/// `None` with no such file, where `error` says what there is to say.
#[must_use]
pub fn told_of_other_files(
    error: &Diagnostic,
    missing: &MissingName,
    user: &FileOfUse<'_>,
    declare: &[DeclaredName],
) -> Option<Diagnostic> {
    let reached = declare.iter().map(|one| (missing.way_to(one, user), one));
    let mut reached: Vec<(Way, &DeclaredName)> =
        reached.filter_map(|(way, one)| Some((way?, one))).collect();
    let way = reached.iter().map(|&(way, _)| way).min()?;
    if !way.is_likely_meant() && !only_says_missing(error, missing) {
        return None;
    }
    reached.retain(|&(other, _)| other == way);
    let mut files: Vec<&DeclaredName> = reached.into_iter().map(|(_, one)| one).collect();
    files.dedup_by_key(|declared| &declared.file);
    let path = user.importing.path;
    files.sort_by_key(|declared| Reverse(folders_in_common(&declared.file, path)));

    let told = files.iter().take(way.most_files());
    let mut ways: Vec<Arg> = told
        .flat_map(|declared| missing.help(way, declared, user))
        .collect();
    match files.len().saturating_sub(way.most_files()) {
        0 => {}
        1 => ways.push(NoteId::OneMoreFileHasOne.into()),
        more => {
            let more = Arg::Count(u32::try_from(more).unwrap_or(u32::MAX));
            ways.push(NoteId::MoreFilesHaveOne.with([more]));
        }
    }
    let near = error.message.word("near");
    if let Some(near) = near {
        let near = NoteId::DidYouMeanTheKeyword.with([near.clone()]);
        let at = if way.is_likely_meant() { ways.len() } else { 0 };
        ways.insert(at, near);
    }

    let (code, at) = missing.plain.clone();
    let name = missing.name.clone();
    let ways = NoteId::Lines.with(ways);
    let message: Message = if way == Way::MoveTheImpl {
        F061::InAnotherFile { name, ways }.into()
    } else if code == Code::F034 {
        F034::InOtherFiles { name, ways }.into()
    } else {
        F007::InOtherFiles { name, ways }.into()
    };
    let edit = match files[..] {
        [only] if way == Way::Import && !user.is_broken => Some(Edit {
            changes: Box::new([user.importing.import(&missing.name, &only.file)]),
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

/// Whether `error` says no more of the name `missing` than that nothing has it.
fn only_says_missing(error: &Diagnostic, missing: &MissingName) -> bool {
    let has_own_advice = error.message.row().is_some() || error.message.word("fix").is_some();
    error.code() == missing.plain.0 && !has_own_advice
}

/// How many folders, from the project's root on, both files are in.
fn folders_in_common(file: &FilePath, other: &FilePath) -> usize {
    let pairs = file.segments().zip(other.segments());
    pairs.take_while(|(one, other)| one == other).count()
}
