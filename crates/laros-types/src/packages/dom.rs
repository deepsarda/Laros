//! The types of the browser (API reference → 12.6 The `dom` module). They're data in the form of a package's saved
//! file, `dom/types.txt`, which `cargo xtask dom-types` makes. The file has a line for each type, in the order of the
//! names, and only the types that a program names are read.
//!
//! Each type is declared in a file of its own, as if it were a package: `.laros/dom/MouseEvent`. So one is asked for
//! as any other declaration is, without the others.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use laros_base::FilePath;
use laros_diagnostics::words::{MemberWord, member_word};
use laros_oxc::js::{JsExport, JsField, JsObject, JsType, SavedPackage};
use serde::Deserialize;

use crate::decl::DeclDb;
use crate::ty::Ty;

use super::path_of_binding_file;
use super::translate::of_javascript;

/// Where the files are that the types are declared in. No project has one there, as in the library's folder.
const FOLDER: &str = ".laros/dom/";

/// What stands in front of the name of a value: `dom.Event` is an `Event` as a type, and a `typeof Event` as a value.
pub(super) const VALUE: &str = "typeof ";

/// The calls that can't fail, so each gives its value and no `Result`: they only read or change the page. A type without
/// names has them all, with those that it gets from other types.
const NEVER_FAIL: [(&str, &str); 10] = [
    ("CSSStyleDeclaration", ""),
    ("CSSStyleProperties", ""),
    ("CanvasRenderingContext2D", ""),
    ("DOMTokenList", ""),
    ("Path2D", ""),
    (
        "Element",
        "getAttribute getAttributeNames getBoundingClientRect getClientRects hasAttribute hasAttributes \
        removeAttribute scroll scrollBy scrollIntoView scrollTo setAttribute toggleAttribute",
    ),
    (
        "Event",
        "preventDefault stopImmediatePropagation stopPropagation",
    ),
    ("HTMLOrSVGElement", "blur focus"),
    ("History", "back forward"),
    ("Window", "blur focus scroll scrollBy scrollTo"),
];

static LINES: LazyLock<Vec<&str>> =
    LazyLock::new(|| include_str!("dom/types.txt").lines().collect());

/// What the file has for a name: an object, or what another type is called.
#[derive(Deserialize)]
#[serde(untagged)]
enum Line {
    Type(JsType),
    Object(JsObject),
}

/// The type `name` of the browser with the type arguments `args`. `None` where it has none with that name.
pub(crate) fn type_of_browser(db: &dyn DeclDb, name: &str, args: Vec<Ty>) -> Option<Ty> {
    if !has(name) {
        return of_javascript(name, args);
    }
    let path = path_of_binding_file(&file_of(name)?);
    let exports = db.package_exports(&path)?;
    Some(exports.type_with(&path, name, args))
}

/// The file that the type `name` is declared in.
pub(super) fn file_of(name: &str) -> Option<FilePath> {
    FilePath::new(&format!("{FOLDER}{name}")).ok()
}

/// The type of the browser that's declared in `file`.
#[must_use]
pub fn type_declared_in(file: &FilePath) -> Option<&str> {
    file.as_str().strip_prefix(FOLDER)
}

/// Whether `ty` is a list with the type of an element for each tag, like `HTMLElementTagNameMap`.
pub(crate) fn is_list_of_elements(ty: &Ty) -> bool {
    let key = if let Ty::Adt(adt) = ty {
        adt.def.key()
    } else {
        None
    };
    let name = key.and_then(|key| type_declared_in(&key.file));
    name.is_some_and(|name| name.ends_with("TagNameMap"))
}

/// The type `name` as code writes it.
pub(crate) fn written(name: &str) -> String {
    match name.strip_prefix(VALUE) {
        Some(name) => format!("{VALUE}dom.{name}"),
        None if name.starts_with('{') => name.to_owned(),
        None => format!("dom.{name}"),
    }
}

/// What Laros has for the `member` of the type of the browser that's declared in `file`, where `dom` leaves it out. An
/// assignment to a field is called `innerHTML =`.
pub(crate) fn word_of_browser(file: &FilePath, member: &str) -> Option<MemberWord> {
    let with_parents = read(type_declared_in(file)?)?.types;
    let mut types = with_parents.keys();
    types.find_map(|name| member_word(&written(name), member))
}

/// The names of the browser's types that code can write.
pub(crate) fn names_of_types() -> impl Iterator<Item = &'static str> {
    let names = LINES.iter().filter_map(|line| line.split_once('\t'));
    let names = names.map(|(name, _)| name);
    names.filter(|name| !name.contains([' ', '{']))
}

pub(super) fn has(name: &str) -> bool {
    json_of(name).is_some()
}

fn json_of(name: &str) -> Option<&'static str> {
    let name_in = |line: &&'static str| line.split_once('\t').map_or("", |(name, _)| name);
    let at = LINES.binary_search_by_key(&name, name_in).ok()?;
    Some(LINES[at].split_once('\t')?.1)
}

fn line(name: &str) -> Option<Line> {
    serde_json::from_str(json_of(name)?).ok()
}

/// The type `name` with those that it extends, as a package that exports it.
pub(super) fn read(name: &str) -> Option<SavedPackage> {
    let mut types = BTreeMap::new();
    let ty = match line(name)? {
        Line::Type(ty) => ty,
        Line::Object(object) => {
            let params = object.type_params.iter();
            let args = params.map(|it| it.default.clone().or_else(|| it.limit.clone()));
            let args = args.map(|arg| arg.unwrap_or(JsType::Unknown)).collect();
            let never_fail = |name: &str| {
                let row = NEVER_FAIL.iter().find(|(of, _)| *of == name);
                row.map(|&(_, functions)| functions)
            };
            let none_fails = never_fail(name) == Some("");
            let mut left = vec![(name.to_owned(), object)];
            while let Some((name, mut object)) = left.pop() {
                for parent in &object.parents {
                    if let JsType::Named { name, .. } = parent
                        && !types.contains_key(name)
                        && let Some(Line::Object(object)) = line(name)
                    {
                        left.push((name.clone(), object));
                    }
                }
                if name == "Window" {
                    object.fields.extend(values());
                }
                let is_there = |member: &str| member_word(&written(&name), member).is_none();
                object.fields.retain(|field| is_there(&field.name));
                object.functions.retain(|function| is_there(&function.name));
                let own = never_fail(&name).unwrap_or_default();
                for function in &mut object.functions {
                    let is_named = own.split(' ').any(|name| name == function.name);
                    function.signature.nothrow |= none_fails || is_named;
                }
                types.insert(name, object);
            }
            let name = name.to_owned();
            JsType::Named { name, args }
        }
    };
    let entry = format!("./{FOLDER}{name}");
    let export = JsExport {
        can_change: false,
        ty: Some(ty),
        value: None,
    };
    let exports = BTreeMap::from([(entry, BTreeMap::from([(name.to_owned(), export)]))]);
    Some(SavedPackage { exports, types })
}

/// What the window has besides what its type says: each class of the browser, like `WebSocket`.
fn values() -> impl Iterator<Item = JsField> {
    let names = LINES.iter().filter_map(|line| line.split_once('\t'));
    names.filter_map(|(value, _)| {
        let name = value.strip_prefix(VALUE)?.to_owned();
        let (value, args) = (value.to_owned(), Vec::new());
        let ty = JsType::Named { name: value, args };
        let optional = false;
        Some(JsField { name, ty, optional })
    })
}
