//! Whether an import from a binding file or a package can be read: the export is there, and each type that one of a
//! binding file is made of is written out (Compiler → 11. Type checking → At a package's and a binding file's boundary).

use std::collections::{BTreeSet, VecDeque};

use laros_base::{FilePath, Name};
use laros_diagnostics::messages::{F028, F063};
use laros_diagnostics::{Anchor, Arg, Message, NoteId, nearest_name};
use laros_hir::ImportTarget;
use laros_oxc::js::JsType;

use crate::decl::DeclDb;

use super::binding_file_at;

/// What's wrong with importing `name` from `target`, and the name that's meant if another one is near. The import calls it
/// `local`, which is `None` for a name behind an `import * as`.
#[must_use]
pub fn error_of_import(
    db: &dyn DeclDb,
    target: &ImportTarget,
    name: &Name,
    local: Option<&Name>,
) -> Option<(Message, Option<Name>)> {
    match target {
        ImportTarget::BindingFile(file) => error_in_binding_file(db, file, name),
        ImportTarget::Package(path) => error_in_package(db, path, name, local),
        ImportTarget::LarosFile { .. }
        | ImportTarget::Asset(..)
        | ImportTarget::PackageStylesheet(_) => None,
    }
}

/// The error where the entry point `path` of a saved package exports no `name`.
fn error_in_package(
    db: &dyn DeclDb,
    path: &str,
    name: &Name,
    local: Option<&Name>,
) -> Option<(Message, Option<Name>)> {
    let exports = db.package_exports(path)?;
    let names: Vec<&Name> = exports.names(path)?.collect();
    if names.contains(&name) {
        return None;
    }
    let named = || names.iter().filter(|it| it.as_str() != "default");
    // `import { Stripe } from "stripe"`: without the braces, a name of your own stands for the default export.
    let has_default = named().count() < names.len();
    let local = local.filter(|_| has_default).cloned();
    if name.as_str() == "default" {
        let name = (*named().next()?).clone();
        return Some((F028::NoDefaultInPackage { path, name }.into(), None));
    }
    let near = nearest_name(name.as_str(), named().map(|it| it.as_str())).map(Name::new);
    let (file, name) = (Arg::Ty(path.into()), name.clone());
    let names = Arg::names(NoteId::Names, named().map(|it| (*it).clone()));
    let has_names = named().next().is_some();
    let message = match (near.clone(), local) {
        (Some(near), _) => F028::Near { file, name, near }.into(),
        (None, Some(local)) if has_names => F028::DefaultAndOthers {
            path,
            name,
            local,
            names,
        }
        .into(),
        (None, Some(local)) => F028::OnlyDefault { path, name, local }.into(),
        (None, None) if has_names => F028::OtherNames { file, name, names }.into(),
        (None, None) => return None,
    };
    Some((message, near))
}

fn error_in_binding_file(
    db: &dyn DeclDb,
    file: &FilePath,
    name: &Name,
) -> Option<(Message, Option<Name>)> {
    let read = db.binding_exports(file)?;
    let at = |file: FilePath| Arg::At(Anchor::File(file));
    if !read.exports.contains_key(name.as_str()) {
        if read.exports_more {
            return None;
        }
        let file = at(file.clone());
        if name.as_str() == "default" {
            return Some((F028::NoDefault { file }.into(), None));
        }
        let names = read.exports.keys().map(String::as_str);
        let near = nearest_name(name.as_str(), names).map(Name::new);
        let name = name.clone();
        let message = match near.clone() {
            Some(near) => F028::Near { file, name, near }.into(),
            None => F028::NotExported { file, name }.into(),
        };
        return Some((message, near));
    }
    let (file, found) = worked_out_in(db, file, name.as_str())?;
    let (file, name) = (at(file), name.clone());
    let message = if found.is_empty() {
        F063::NoType { file, name }.into()
    } else {
        F063::WorkedOut { file, name, found }.into()
    };
    Some((message, None))
}

/// The first type that only TypeScript can work out, of those that the export `name` of `file` is made of, and the
/// file that has it. It's empty where a type belongs and none is written.
fn worked_out_in(db: &dyn DeclDb, file: &FilePath, name: &str) -> Option<(FilePath, String)> {
    let mut exports = VecDeque::from([(file.clone(), name.to_owned())]);
    let mut seen = BTreeSet::new();
    while let Some((file, name)) = exports.pop_front() {
        let Some(read) = db.binding_exports(&file) else {
            continue;
        };
        let export = read.exports.get(&name);
        let export = export.map(|export| export.ty.iter().chain(&export.value));
        let mut types: VecDeque<&JsType> = export.into_iter().flatten().collect();
        while let Some(ty) = types.pop_front() {
            types.extend(ty.parts());
            if let JsType::WorkedOut(text) = ty {
                return Some((file, text.clone()));
            } else if let JsType::Named { name, .. } = ty
                && let Some(object) = read.types.get(name)
                && seen.insert((file.clone(), name.clone()))
            {
                types.extend(object.parts());
            } else if let JsType::Imported { path, name, .. } = ty
                && let Some(other) = binding_file_at(&file, path)
                && seen.insert((other.clone(), format!("export {name}")))
            {
                exports.push_back((other, name.clone()));
            }
        }
    }
    None
}
