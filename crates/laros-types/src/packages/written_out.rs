//! Whether an import from a binding file can be read: the export is there, and each type that it's made of is written
//! out (Compiler → 11. Type checking → At a package's and a binding file's boundary).

use std::collections::{BTreeSet, VecDeque};

use laros_base::{FilePath, Name};
use laros_diagnostics::messages::{F028, F063};
use laros_diagnostics::{Anchor, Arg, Message, nearest_name};
use laros_oxc::js::{JsObject, JsType, JsTypeParam};

use crate::decl::DeclDb;

use super::binding_file_at;

/// What's wrong with importing `name` from the binding file `file`, and the name that's meant if another one is near.
#[must_use]
pub fn error_of_binding_import(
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
            if let JsType::WorkedOut(text) = ty {
                return Some((file, text.clone()));
            } else if let JsType::Union(members) = ty {
                types.extend(members);
            } else if let JsType::Named { name, args } = ty {
                types.extend(args);
                if let Some(object) = read.types.get(name)
                    && seen.insert((file.clone(), name.clone()))
                {
                    types.extend(parts_of(object));
                }
            } else if let JsType::Imported { path, name, args } = ty {
                types.extend(args);
                if let Some(other) = binding_file_at(&file, path)
                    && seen.insert((other.clone(), format!("export {name}")))
                {
                    exports.push_back((other, name.clone()));
                }
            }
        }
    }
    None
}

fn parts_of(object: &JsObject) -> Vec<&JsType> {
    let mut parts: Vec<&JsType> = object.fields.iter().map(|field| &field.ty).collect();
    let mut type_params: Vec<&JsTypeParam> = object.type_params.iter().collect();
    let functions = object.functions.iter().map(|function| &function.signature);
    for signature in functions.chain(&object.calls).chain(&object.news) {
        parts.extend(signature.params.iter().map(|param| &param.ty));
        parts.push(&signature.returns);
        type_params.extend(&signature.type_params);
    }
    let type_params = type_params.into_iter();
    parts.extend(type_params.flat_map(|param| param.limit.iter().chain(&param.default)));
    parts
}
