//! What the standard library's declarations say about its types ([`LibraryFile`]).

use laros_base::{ItemKind, Name};
use laros_diagnostics::{Message, messages::S035};
use laros_hir::{Item, LibraryFile, LibraryFunction, LibraryOwner, StdId, StdStatus};

use crate::decl::{DeclDb, TypeDeclKind, is_marked};
use crate::packages::type_of_browser;
use crate::ty::{Prim, Ty, TypeDefId, library_type};

/// The type parameters of a library's type, in order. `None` for a name with no declaration: one that
/// isn't a type, or a type that ships later.
#[must_use]
pub(crate) fn type_params_of(id: StdId) -> Option<&'static [Name]> {
    let key = &LibraryFile::declaration(id)?.key;
    let (signature, _) = LibraryFile::at(&key.file)?.signature(key)?;
    Some(&signature.type_params)
}

/// The error for the library's name `id`, a type or not, if it ships later.
pub(crate) fn ships_later(id: StdId) -> Option<Message> {
    let is_later = id.status() == StdStatus::Later;
    is_later.then(|| match id.name() {
        "Component" => S035::Component {}.into(),
        word @ ("t" | "messages" | "hreflang") => S035::Messages { word }.into(),
        name => S035::Type { name }.into(),
    })
}

/// Whether the library's type `id` is an interface, like `Comparable`.
#[must_use]
pub(crate) fn is_an_interface(id: StdId) -> bool {
    LibraryFile::declaration(id).is_some_and(|it| it.key.kind == ItemKind::Interface)
}

/// What a type parameter of a live type means where it's left off: `Async<Stats>` has no errors of its
/// own, and no progress. `None` for one that can't be.
#[must_use]
pub(crate) fn left_off(param: &Name) -> Option<Ty> {
    match param.as_str() {
        "E" => Some(Ty::Never),
        "S" => Some(Ty::Void),
        _ => None,
    }
}

/// The type arguments of the library's type `id` that code writes: all but those at the end that mean
/// the same when they're left off.
#[must_use]
pub(crate) fn written_args(id: StdId, args: &[Ty]) -> &[Ty] {
    let params = type_params_of(id).filter(|_| id.is_live());
    let params = params.unwrap_or_default();
    let mut written = args;
    while let [before @ .., last] = written
        && params.get(before.len()).and_then(left_off).as_ref() == Some(last)
    {
        written = before;
    }
    written
}

/// The type of the language itself that `id` is, which nothing declares.
#[must_use]
pub(crate) fn type_of_the_language(id: StdId) -> Option<Ty> {
    match id {
        StdId::STRING => Some(Ty::Prim(Prim::String)),
        StdId::NUMBER => Some(Ty::Prim(Prim::Number)),
        StdId::JS_VALUE => Some(Ty::JsValue),
        StdId::CURRENCY => Some(Ty::std_adt(id, [])),
        _ => match id.name() {
            "boolean" => Some(Ty::Prim(Prim::Boolean)),
            "void" => Some(Ty::Void),
            "never" => Some(Ty::Never),
            _ => None,
        },
    }
}

/// The type whose members a value of type `ty` has, with its type arguments: `string`, whose facts and
/// functions are in the library's file for it, as well as `List<T>` and a project's record. `Bgn` has
/// those of `Currency`. `None` for what has no members, like a `boolean`.
#[must_use]
pub(crate) fn members_of(ty: &Ty) -> Option<(TypeDefId, &[Ty])> {
    match ty {
        Ty::Prim(Prim::String) => Some((TypeDefId::Std(StdId::STRING), &[])),
        Ty::Prim(Prim::Number) => Some((TypeDefId::Std(StdId::NUMBER), &[])),
        Ty::JsValue => Some((TypeDefId::Std(StdId::JS_VALUE), &[])),
        Ty::Adt(adt) => Some(match &adt.def {
            TypeDefId::Currency(_) => (TypeDefId::Std(StdId::CURRENCY), &[]),
            TypeDefId::Item(_) | TypeDefId::Std(_) => (adt.def.clone(), &adt.args),
        }),
        Ty::Prim(Prim::Boolean)
        | Ty::Void
        | Ty::Never
        | Ty::Unknown
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Nullable(_)
        | Ty::Fn(_)
        | Ty::Pii(_)
        | Ty::Owned(_) => None,
    }
}

/// Whether the library declares the type `def`.
#[must_use]
pub(crate) fn is_of_library(def: &TypeDefId) -> bool {
    match def {
        TypeDefId::Std(_) => true,
        TypeDefId::Item(key) => LibraryFile::at(&key.file).is_some(),
        TypeDefId::Currency(_) => false,
    }
}

/// Where the functions are that the library gives a value of the type `def`: `add` of a `List` and of a
/// `Counter`, `set` of a cookie, `get` of `http.browser`.
#[must_use]
pub(crate) fn functions_of(def: &TypeDefId) -> Option<LibraryOwner> {
    match def {
        TypeDefId::Std(id) => Some(LibraryOwner::Std(*id)),
        TypeDefId::Item(key) => {
            let owner = LibraryFile::at(&key.file)?.owner();
            let has_them = match owner {
                LibraryOwner::Declaration(name) => name == def.name(),
                LibraryOwner::Std(id) => id.is_module(),
                LibraryOwner::Nullable
                | LibraryOwner::AnyValue
                | LibraryOwner::Everywhere
                | LibraryOwner::Attributes
                | LibraryOwner::Head
                | LibraryOwner::Types(_) => false,
            };
            has_them.then_some(owner)
        }
        TypeDefId::Currency(_) => None,
    }
}

/// Each form of the function `name` of the type `def`, the library's or a package's: one that's called
/// `on_a_value` of it, or on its name. A package's type that is called itself has a function of its own name.
#[must_use]
pub(crate) fn forms_of(
    db: &dyn DeclDb,
    def: &TypeDefId,
    name: &Name,
    on_a_value: bool,
) -> Vec<LibraryFunction> {
    if let Some(owner) = functions_of(def) {
        return LibraryFile::forms(owner, name, on_a_value);
    }
    let decl = def.key().and_then(|key| db.type_decl(key));
    let Some(TypeDeclKind::Foreign { functions, .. }) = decl.as_ref().map(|decl| &decl.kind) else {
        return Vec::new();
    };
    let is_meant = |function: &&LibraryFunction| {
        function.on_a_value == on_a_value && function.key.name.ident() == Some(name)
    };
    functions.iter().filter(is_meant).cloned().collect()
}

/// The type `name<of>` that a declaration of a project has where code uses its name: `cookie string theme`
/// is a `Cookie<string>`, and `content.Recipe` a `Collection<Recipe>`.
#[must_use]
pub(crate) fn declared_as(name: &'static str, of: impl Into<Box<[Ty]>>) -> Ty {
    let file = LibraryFile::of(LibraryOwner::Declaration(name));
    let Some(declared) = file.and_then(|file| file.type_named(name)) else {
        return Ty::Unknown;
    };
    Ty::adt(TypeDefId::Item(declared.key.clone()), of)
}

/// The type of a form's input, where `ty` is what the form's fields start as: a `Start` of the file `Task.lr`.
#[must_use]
pub(crate) fn input_of_start(ty: &Ty) -> Option<&Ty> {
    let Ty::Adt(adt) = ty else { return None };
    let is_one = adt.def.as_item()?.file.in_library()? == "Task.lr" && adt.def.name() == "Start";
    adt.args.first().filter(|_| is_one)
}

/// The type `id` of the library, if code reads a value by its name, as behind `uses Location`.
#[must_use]
pub(crate) fn provided_type(id: StdId) -> Option<&'static Item> {
    LibraryFile::declaration(id).filter(|item| is_marked(item, "provides"))
}

/// The type of the name of `module`, where its functions are about a type of the project: `session` is a
/// `Session<SessionData>`. What's behind `dom` is what a browser's window has. `None` for every other module, whose
/// name has none.
#[must_use]
pub(crate) fn type_of_module(db: &dyn DeclDb, module: StdId) -> Option<Ty> {
    if module == StdId::DOM {
        return type_of_browser(db, "Window", Vec::new());
    }
    let file = LibraryFile::of(LibraryOwner::Std(module))?;
    let (declared, of) = if let Some(session) = file.type_named("Session") {
        (session, db.signed_in().session.clone())
    } else {
        (
            file.type_named("Identity")?,
            db.signed_in().identity.clone(),
        )
    };
    let of = of.unwrap_or(Ty::Unknown);
    Some(Ty::adt(TypeDefId::Item(declared.key.clone()), [of]))
}

/// What `f` holds in the `Failed(e, f)` of a run that started with `input`, where `status` is the state of the
/// run: the record `FailedRun` in the file of its type.
#[must_use]
pub(crate) fn facts_of_a_failed_run(status: &Ty, input: &Ty) -> Option<Ty> {
    let Ty::Adt(status) = status else {
        return None;
    };
    let TypeDefId::Std(id) = status.def else {
        return None;
    };
    let file = LibraryFile::of(LibraryOwner::Std(id))?;
    let run = &file.type_named("FailedRun")?.key;
    let (signature, _) = file.signature(run)?;
    let args = signature.type_params.iter().map(|param| {
        let at = type_params_of(id)?.iter().position(|name| name == param);
        Some(at.map_or(input, |at| &status.args[at]).clone())
    });
    Some(Ty::adt(
        TypeDefId::Item(run.clone()),
        args.collect::<Option<Vec<_>>>()?,
    ))
}

/// What the `err` of a `@catch` is, where what it may catch raises `raised` (Markup → @catch, rule 2).
#[must_use]
pub(crate) fn caught(raised: Ty) -> Option<Ty> {
    let declared = type_of_a_caught_failure()?;
    Some(Ty::adt(TypeDefId::Item(declared.key.clone()), [raised]))
}

/// Whether `def` is the type that [`caught`] gives.
#[must_use]
pub(crate) fn is_caught(def: &TypeDefId) -> bool {
    let declared = type_of_a_caught_failure();
    declared.is_some_and(|declared| def.as_item() == Some(&declared.key))
}

fn type_of_a_caught_failure() -> Option<&'static Item> {
    LibraryFile::of(LibraryOwner::Std(library_type("BoundaryContext")?))?.type_named("CatchErr")
}

/// The record with the fields that every entry of a collection has.
#[must_use]
pub(crate) fn entry_of_a_collection() -> Option<&'static Item> {
    LibraryFile::of(LibraryOwner::Declaration("Collection"))?.type_named("Entry")
}

/// Whether code may write a record of type `def` with `{ }`, and copy one with `.with(…)`: each of a
/// project, and each of the library that has no file of its own.
#[must_use]
pub(crate) fn is_written_with_braces(def: &TypeDefId) -> bool {
    match def {
        TypeDefId::Item(key) => LibraryFile::at(&key.file).is_none(),
        TypeDefId::Std(id) => LibraryFile::of(LibraryOwner::Std(*id)).is_none(),
        TypeDefId::Currency(_) => false,
    }
}
