//! Position-free data structures for [`BodyResolution`].

use std::fmt::Write as _;

use laros_base::{ArenaMap, FilePath, Name};
use laros_diagnostics::Diagnostic;

use crate::body::{ElementId, ExprId, InnerBodyId, LocalId, PatId, StmtId, TypeRefId};
use crate::item_tree::ItemKey;
use crate::scope::FileBinding;
use crate::std_lib::{CurrencyId, StdId};

use super::elsewhere::MissingName;

/// What a single identifier or path head resolved to (Compiler → 10. The front end → Name
/// resolution → Scopes inside a body).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolution {
    /// A parameter, local variable, loop variable, pattern binding, or nested body function.
    Local(LocalId),
    /// A declaration of this file or an imported `.lr` item.
    Item(ItemKey),
    /// A declaration's generic type parameter (e.g. `T`).
    TypeParam(Name),
    /// `Self` in a function an `interface` lists: the type that implements it.
    SelfType,
    /// An imported binding file export, npm package export, namespace, or static asset.
    External(FileBinding),
    /// A standard library module, project module (`db`/`content`/`env`), type, function, or test helper.
    Std(StdId),
    /// A currency written bare where one is expected: `Inr` in `Money<Inr>`.
    Currency(CurrencyId),
    /// A capitalized name that is no type in scope (union case waiting for type checking).
    CaseWaiting,
    /// A field's bare name, in one of its three places, like `confirm` in
    /// `FieldError { field: confirm, … }`: whether the record has that field waits for type
    /// checking.
    FieldWaiting,
    /// Unresolved name (after emitting its single diagnostic, or from a failed import), or a key
    /// whose diagnostic waits in [`BodyResolution::key_errors`].
    Unknown,
}

/// What a member of a module made from the project (`db`, `content`, `env`), or of a Laros file
/// imported whole, names (Compiler → 10. The front end → Name resolution → Imports, item 3;
/// Language specification → Modules → Imports, rule 7).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProjectMember {
    /// `db.todos`: the file `db/todos.lr`.
    DbFile(FilePath),
    /// `db.todos.forUser`: a function of a `db/` file.
    DbFunction(ItemKey),
    /// `content.posts`: a collection.
    Collection(ItemKey),
    /// `env.API_KEY`: an entry of the config file's `env` block.
    EnvVar(Name),
    /// `lib.parse`, after `import * as lib from "./lib"`: a declaration that file shares, and
    /// never a type, which is imported by its own name.
    Shared(ItemKey),
    /// A name that isn't there, after its one error.
    Unknown,
}

/// A node of a body a resolution diagnostic is about: the typed form of a
/// [`laros_diagnostics::BodyNode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveAnchor {
    Expr(ExprId),
    Local(LocalId),
    TypeRef(TypeRefId),
    /// One part of a type's name, counted from `0`: `Strpe` in `Strpe.Checkout.Session`, or `list` in
    /// `list<string>`.
    TypeSegment {
        ty: TypeRefId,
        segment: u32,
    },
    /// A dotted type's name from its start to the part `last`, counted from `0`: `lib.Box` in
    /// `lib.Box<string>`.
    TypePath {
        ty: TypeRefId,
        last: u32,
    },
    /// A name an expression writes, counted from `0`: `todos`, the one name of `db.todos`, the
    /// `name`th field a record literal sets, or the name of a call's `name`th argument.
    ExprName {
        expr: ExprId,
        name: u32,
    },
    Pat(PatId),
    /// One part of a case pattern's path, counted from `0`: `Circle` in `Shape.Circle(r)`.
    PatSegment {
        pat: PatId,
        segment: u32,
    },
    /// A case pattern's path from its start to the part `last`, counted from `0`: `lib.Shape`
    /// in `lib.Shape.Circle(r)`.
    PatPath {
        pat: PatId,
        last: u32,
    },
    /// A type parameter of a function declared inside the body, counted from `0`.
    TypeParam {
        function: InnerBodyId,
        param: u32,
    },
    Element(ElementId),
    /// An element's name in its opening tag: `Card` in `<Card title="a">…</Card>`.
    ElementName(ElementId),
    ElementEndName(ElementId),
    /// An attribute's name in an element's opening tag, counted from `0`.
    AttrName {
        element: ElementId,
        attr: u32,
    },
    Stmt(StmtId),
    /// The word that starts a statement, like the `if` of `if (ok) { … }`.
    StmtWord(StmtId),
    StmtHead(StmtId),
}

/// Complete, position-free name resolution results for one [`crate::Body`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BodyResolution {
    pub expr_resolutions: ArenaMap<ExprId, Resolution>,
    pub type_resolutions: ArenaMap<TypeRefId, Resolution>,
    pub pat_resolutions: ArenaMap<PatId, Resolution>,
    pub element_resolutions: ArenaMap<ElementId, Resolution>,
    /// What each field expression names whose member names alone settle ([`ProjectMember`]), an
    /// error included. A member that needs types, like a record's field, is left out.
    pub member_resolutions: ArenaMap<ExprId, ProjectMember>,
    /// Records locals whose name shadows a standard library module (e.g. `string format = "short"`),
    /// so type checking emits the exact diagnostic if `format.date(d)` is later attempted.
    pub shadowed_std_modules: ArenaMap<LocalId, Name>,
    /// Every name error in the body, anchored at its nodes.
    pub diagnostics: Vec<Diagnostic>,
    /// The errors of bare keys that stand beside a string key, like the `mode` of
    /// `{ mode: 1, "function": tool }`, each with its key. Where an npm package's type is
    /// expected those are the names of an object's fields, which nothing need declare, so type
    /// checking reports an error here only once the braces turn out to be a map (Language
    /// specification → Expressions → Literals).
    pub key_errors: Vec<(ExprId, Diagnostic)>,
    /// The names found nowhere that another file of the project may share: their errors name the
    /// files, once people see them.
    pub missing: Vec<MissingName>,
}

impl BodyResolution {
    /// Produces a complete, deterministic textual dump for exhaustive testing.
    #[must_use]
    pub fn dump(&self) -> String {
        let mut out = String::new();
        if !self.expr_resolutions.is_empty() {
            out.push_str("expr_resolutions:\n");
            for (id, res) in self.expr_resolutions.iter() {
                let _ = writeln!(out, "  e{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.type_resolutions.is_empty() {
            out.push_str("type_resolutions:\n");
            for (id, res) in self.type_resolutions.iter() {
                let _ = writeln!(out, "  t{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.pat_resolutions.is_empty() {
            out.push_str("pat_resolutions:\n");
            for (id, res) in self.pat_resolutions.iter() {
                let _ = writeln!(out, "  p{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.element_resolutions.is_empty() {
            out.push_str("element_resolutions:\n");
            for (id, res) in self.element_resolutions.iter() {
                let _ = writeln!(out, "  el{}: {:?}", id.into_raw(), res);
            }
        }
        if !self.member_resolutions.is_empty() {
            out.push_str("member_resolutions:\n");
            for (id, member) in self.member_resolutions.iter() {
                let _ = writeln!(out, "  e{}: {:?}", id.into_raw(), member);
            }
        }
        if !self.shadowed_std_modules.is_empty() {
            out.push_str("shadowed_std_modules:\n");
            for (loc, name) in self.shadowed_std_modules.iter() {
                let _ = writeln!(out, "  l{}: {}", loc.into_raw(), name);
            }
        }
        if !self.diagnostics.is_empty() {
            out.push_str("diagnostics:\n");
            for d in &self.diagnostics {
                let _ = writeln!(out, "  {}", dump_diagnostic(d));
            }
        }
        if !self.key_errors.is_empty() {
            out.push_str("key_errors:\n");
            for (key, d) in &self.key_errors {
                let _ = writeln!(out, "  e{}: {}", key.into_raw(), dump_diagnostic(d));
            }
        }
        if !self.missing.is_empty() {
            out.push_str("missing:\n");
            for missing in &self.missing {
                let MissingName {
                    name,
                    used_as,
                    plain,
                    reported,
                } = missing;
                let _ = write!(out, "  {name}: {used_as:?} {}@{:?}", plain.0, plain.1);
                if reported != plain {
                    let _ = write!(out, " in place of {}@{:?}", reported.0, reported.1);
                }
                out.push('\n');
            }
        }
        out
    }
}

fn dump_diagnostic(d: &Diagnostic) -> String {
    format!(
        "{}@{:?} (chain={:?}): {:?}",
        d.code(),
        d.anchor,
        d.chain,
        d.message.args()
    )
}
