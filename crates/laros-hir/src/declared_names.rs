//! Which files declare a name, for one that its own file doesn't know (Language specification →
//! Declarations → Scope, "To use the one in `lib/shop.lr`, import it at the top").

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laros_base::{FilePath, Name};

use crate::declared::{as_renamed, is_named_capitalized};
use crate::exports::{ExportVisibility, FileExports};
use crate::item_tree::{ItemKind, Shared};

/// One file's declaration of a name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeclaredName {
    pub file: FilePath,
    /// The name that it's to have, where it starts with the wrong letter for its kind (Lexical structure →
    /// Names, rule 7).
    pub name: Name,
    pub kind: ItemKind,
    /// How other files get it, or `None` when it's private to its file.
    pub sharing: Option<Sharing>,
}

/// How a file shares a declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sharing {
    /// Which files may import it.
    pub visibility: ExportVisibility,
    /// The word in front of it, which decides where a server's function may be called.
    pub word: Shared,
}

/// Every name that a file of the project declares at its top level.
///
/// It's made again whenever one comes or goes, so it copies none of them. It holds what each file shares,
/// as it is, and a list to find the files by a name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeclaredNames {
    files: Vec<(FilePath, Arc<FileExports>)>,
    /// For each declaration the [`hash_of`] its name and the place of its file in the list above, sorted.
    by_hash: Vec<(u64, u32)>,
}

impl DeclaredNames {
    /// The names that `files` declare.
    #[must_use]
    pub fn new(files: Vec<(FilePath, Arc<FileExports>)>) -> Self {
        let mut by_hash: Vec<(u64, u32)> = Vec::new();
        for (nth, (_, exports)) in (0..).zip(&files) {
            let names = declarations(exports).map(|(name, ..)| (hash_of(&name), nth));
            by_hash.extend(names);
        }
        by_hash.sort_unstable();
        by_hash.dedup();
        Self { files, by_hash }
    }

    /// The declarations called `name`, in any letter case, in the order of their files.
    pub fn called(&self, name: &Name) -> impl Iterator<Item = DeclaredName> {
        let hash = hash_of(name);
        let first = self.by_hash.partition_point(|&(other, _)| other < hash);
        self.by_hash[first..]
            .iter()
            .take_while(move |&&(other, _)| other == hash)
            .flat_map(move |&(_, nth)| {
                let (file, exports) = &self.files[nth as usize];
                declarations(exports)
                    .filter(|(other, ..)| other.as_str().eq_ignore_ascii_case(name.as_str()))
                    .map(|(name, kind, sharing)| DeclaredName {
                        file: file.clone(),
                        name,
                        kind,
                        sharing,
                    })
            })
    }
}

/// What a file with these `exports` declares: each name [as it's to be called](as_renamed), its kind, and
/// how it's shared.
fn declarations(exports: &FileExports) -> impl Iterator<Item = (Name, ItemKind, Option<Sharing>)> {
    let shared = exports.entries.iter().map(|entry| {
        let sharing = Sharing {
            visibility: entry.visibility,
            word: entry.shared,
        };
        (&entry.name, entry.kind, Some(sharing))
    });
    let private = exports.private_names.iter();
    shared
        .chain(private.map(|(name, &kind)| (name, kind, None)))
        .map(|(name, kind, sharing)| {
            let name = as_renamed(name, is_named_capitalized(kind));
            (name, kind, sharing)
        })
}

/// A number that's the same for each spelling of `name` in other letter cases. A name has only the letters
/// of ASCII.
fn hash_of(name: &Name) -> u64 {
    let mut hasher = DefaultHasher::new();
    for letter in name.as_str().bytes() {
        letter.to_ascii_lowercase().hash(&mut hasher);
    }
    hasher.finish()
}
