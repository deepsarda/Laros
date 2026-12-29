//! The standard library's own declarations: Laros files that the compiler carries with it, one
//! for each type or module (`files/List.lr`), read by the same parser and lowered by the same
//! code as a project's files. Three rules say how a file is read:
//!
//! 1. A function whose first parameter has the file's type is called on a value, `names.has(x)`.
//!    Any other is called on the type's name, `List.range(0, 5)`.
//! 2. A fact, like `length`, is a field of the record with the type's name. `string` can't be
//!    declared as a record, so its record is named `Facts`.
//! 3. A name declared more than once has one form for each of its declarations: `sum` of a
//!    `List<number>`, and of a `List<Duration>`.
//!
//! `@updates("append")` on `appended` declares both: `append` takes the same arguments, changes
//! the `mut` it's called on, and gives nothing back.
//!
//! A file is read once per process, when it's first asked for, and it's no input of a query, so
//! no edit reads it again.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

use laros_base::{FilePath, Name};

use super::StdId;
use crate::body::{Body, BodyOwner, Expr, TypeRef, lower_signature_body};
use crate::file_kind::FileKind;
use crate::item_tree::{Item, ItemKey, ItemKind, ItemTree, lower_item_tree};
use crate::literal::Literal;
use crate::resolve::{BodyResolution, Resolution, resolve_signature_body};
use crate::scope::{FileScope, ProjectModules};

/// Where the library's files are: a file of a project in a folder whose name starts with a dot
/// is no source file ([`FileKind::Ignored`]).
const FOLDER: &str = ".laros/std/";

/// What a library file's functions belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LibraryOwner {
    /// A name of the library's table: the type `List`.
    Std(StdId),
    /// Every `T?`.
    Nullable,
    /// Nothing: they're called by their name alone, `redirect("/blog")`.
    Everywhere,
}

/// One function of a library file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFunction {
    pub key: ItemKey,
    /// Whether its first parameter is the value before the dot.
    pub on_a_value: bool,
    /// The name that changes a `mut` instead of giving a copy: `append` for `appended`.
    pub updates: Option<Name>,
}

/// One library file, as the front end reads it.
pub struct LibraryFile {
    owner: LibraryOwner,
    items: Arc<ItemTree>,
    signatures: BTreeMap<ItemKey, (Arc<Body>, Arc<BodyResolution>)>,
    functions: Vec<LibraryFunction>,
}

/// A library file before it's read.
struct Source {
    name: &'static str,
    owner: LibraryOwner,
    text: &'static str,
    read: OnceLock<LibraryFile>,
}

macro_rules! sources {
    ($($name:literal: $owner:expr,)*) => {
        [$(Source {
            name: $name,
            owner: $owner,
            text: include_str!(concat!("files/", $name, ".lr")),
            read: OnceLock::new(),
        },)*]
    };
}

static SOURCES: [Source; 7] = sources! {
    "List": LibraryOwner::Std(StdId::must("List")),
    "Map": LibraryOwner::Std(StdId::must("Map")),
    "Result": LibraryOwner::Std(StdId::must("Result")),
    "everywhere": LibraryOwner::Everywhere,
    "nullable": LibraryOwner::Nullable,
    "number": LibraryOwner::Std(StdId::must("number")),
    "string": LibraryOwner::Std(StdId::must("string")),
};

impl Source {
    fn read(&self) -> &LibraryFile {
        self.read.get_or_init(|| {
            let path = FilePath::new(&format!("{FOLDER}{}.lr", self.name))
                .expect("a library file's path is relative");
            LibraryFile::new(self.owner, &path, self.text)
        })
    }
}

impl LibraryFile {
    /// Every file, sorted by name.
    pub fn all() -> impl ExactSizeIterator<Item = &'static Self> {
        SOURCES.iter().map(Source::read)
    }

    /// The file that holds the declarations of `owner`, if there's one.
    #[must_use]
    pub fn of(owner: LibraryOwner) -> Option<&'static Self> {
        let source = SOURCES.iter().find(|source| source.owner == owner)?;
        Some(source.read())
    }

    /// The library file at `path`: `None` for a file of the project.
    #[must_use]
    pub fn at(path: &FilePath) -> Option<&'static Self> {
        let name = path.as_str().strip_prefix(FOLDER)?.strip_suffix(".lr")?;
        let source = SOURCES.iter().find(|source| source.name == name)?;
        Some(source.read())
    }

    fn new(owner: LibraryOwner, path: &FilePath, text: &str) -> Self {
        let root = laros_syntax::parse_file(path, text).syntax();
        let (items, source_map) = lower_item_tree(path, &root);
        let mut signatures = BTreeMap::new();
        let mut functions = Vec::new();
        for item in items.all_items() {
            let owner_node = source_map
                .item_ptr(&item.key)
                .and_then(|ptr| BodyOwner::cast(ptr.to_node(&root)));
            let Some(node) = owner_node else { continue };
            let (body, _) = lower_signature_body(&node, &[]);
            // A test file sees every name that code can write, the test helpers' too.
            let resolution = resolve_signature_body(
                &item.key,
                FileKind::Test,
                &body,
                &FileScope::default(),
                &ProjectModules::default(),
            );
            if item.kind() == ItemKind::Function {
                functions.push(LibraryFunction {
                    key: item.key.clone(),
                    on_a_value: is_on_a_value(owner, &body, &resolution),
                    updates: updates(&body),
                });
            }
            signatures.insert(item.key.clone(), (Arc::new(body), Arc::new(resolution)));
        }
        Self {
            owner,
            items: Arc::new(items),
            signatures,
            functions,
        }
    }

    #[must_use]
    pub fn owner(&self) -> LibraryOwner {
        self.owner
    }

    #[must_use]
    pub fn items(&self) -> &Arc<ItemTree> {
        &self.items
    }

    /// The signature body of the declaration `key`, and the names in it.
    #[must_use]
    pub fn signature(&self, key: &ItemKey) -> Option<&(Arc<Body>, Arc<BodyResolution>)> {
        self.signatures.get(key)
    }

    /// The record whose fields are the owner's facts.
    #[must_use]
    pub fn facts(&self) -> Option<&Item> {
        let mut records = self.items.items.iter().filter(|item| {
            let name = item.name.as_str();
            item.kind() == ItemKind::Record && (name == "Facts" || self.is_the_owners_name(name))
        });
        records.next()
    }

    /// The functions, in written order.
    #[must_use]
    pub fn functions(&self) -> &[LibraryFunction] {
        &self.functions
    }

    fn is_the_owners_name(&self, name: &str) -> bool {
        matches!(self.owner, LibraryOwner::Std(id) if id.name() == name)
    }
}

impl fmt::Debug for LibraryFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("LibraryFile").field(&self.owner).finish()
    }
}

/// Whether the first parameter of the function with the signature `body` has the type `owner`.
fn is_on_a_value(owner: LibraryOwner, body: &Body, resolution: &BodyResolution) -> bool {
    let Some(&first) = body.signature_types.params.first() else {
        return false;
    };
    match owner {
        LibraryOwner::Std(id) => {
            resolution.type_resolutions.get(first) == Some(&Resolution::Std(id))
        }
        LibraryOwner::Nullable => matches!(body.types[first], TypeRef::Nullable(_)),
        LibraryOwner::Everywhere => false,
    }
}

/// The text of the `@updates("…")` in the signature `body`.
fn updates(body: &Body) -> Option<Name> {
    let attrs = &body.signature_entries.attr_args;
    let attr = attrs.iter().find(|attr| attr.attr.as_str() == "updates")?;
    let argument = attr.args.as_ref()?.first()?;
    let Expr::Lit(Literal::String(text)) = &body.exprs[argument.value] else {
        return None;
    };
    Some(Name::new(text))
}
