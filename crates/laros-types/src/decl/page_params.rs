//! What fills the parameters of a page, of a public URL and of a raw route: the folders in brackets on the path, and
//! for the last two also what's behind the `?` of the address (Language specification → Components, pages and layouts
//! → Parameters, rules 4 and 5; API reference → 5.1 Declaring an endpoint).

use laros_base::{FilePath, ItemKey, Name};
use laros_diagnostics::{Anchor, Diagnostic, ItemPart, Message, messages::T044};
use laros_hir::{Item, METHODS, RouteSegment};

use crate::fits::{WrittenIn, as_list_ty, is_std_named, without_text_form};
use crate::ty::{Prim, Ty, print_ty};

use super::signature::{FnSig, ParamSig};
use super::written::at_type;
use super::{DeclDb, Runs};

/// The error for the parameter `param`, where that can't hold what the folder of its name gives.
fn misfit(db: &dyn DeclDb, folder: &RouteSegment, param: &ParamSig) -> Option<Message> {
    if !matches!(folder, RouteSegment::TheRest(_)) {
        return without_text_form(db, &param.ty, WrittenIn::Path, print_ty);
    }
    let is_right = as_list_ty(&param.ty) == Some(&Ty::Prim(Prim::String));
    let name = param.name.as_str();
    (!is_right && !param.ty.contains_unknown()).then(|| T044::TakesTheRest { name }.into())
}

/// The folders in brackets on the path of `file`.
fn folders(file: &FilePath) -> Vec<RouteSegment> {
    let mut address = RouteSegment::of_file(file);
    address.retain(|it| it.param().is_some());
    address
}

/// The one of `folders` that fills the parameter `name`.
fn folder_of<'a>(folders: &'a [RouteSegment], name: &Name) -> Option<&'a RouteSegment> {
    folders.iter().find(|it| it.param() == Some(name))
}

/// Checks that each of `params` has the name of a folder like `[slug]` or `[...path]` on the path of the page `key`, and
/// a type that can hold what the folder gives.
pub(super) fn check_page_params(
    db: &dyn DeclDb,
    key: &ItemKey,
    params: &[ParamSig],
    out: &mut Vec<Diagnostic>,
) {
    // A page in any other folder has an error of its own.
    if key.file.segments().next() != Some("routes") {
        return;
    }
    let folders = folders(&key.file);
    let mut names = folders.iter().filter_map(RouteSegment::param);
    let free = names.find(|name| params.iter().all(|param| param.name != **name));
    let body = db.signature_body(key);
    let written = &body.signature_types.params;
    for (idx, (param, &written)) in params.iter().zip(written).enumerate() {
        if param.is_lost || param.name.is_missing() {
            continue;
        }
        let name = param.name.as_str();
        if let Some(folder) = folder_of(&folders, &param.name) {
            let error = misfit(db, folder, param);
            out.extend(error.map(|it| at_type(key, it, written)));
            continue;
        }
        let at = Anchor::Item {
            item: key.clone(),
            part: ItemPart::Param(idx as u32),
        };
        out.push(match free {
            Some(folder) => {
                let folder = folder.as_str();
                Diagnostic::new(T044::OtherFolder { name, folder }, at)
            }
            None => Diagnostic::new(T044::NoFolder { name }, at),
        });
    }
}

/// Checks that each parameter which the public URL or the raw route `item` takes from its address can be read from a
/// text.
pub(super) fn check_params_from_the_address(
    db: &dyn DeclDb,
    item: &Item,
    function: &FnSig,
    out: &mut Vec<Diagnostic>,
) {
    let methods = item.attrs.iter().map(|it| it.as_str());
    let methods: Vec<&str> = methods.filter(|it| METHODS.contains(it)).collect();
    if methods.is_empty() || !matches!(function.runs, Runs::Exposed | Runs::Server) {
        return;
    }
    // A public URL takes the others from its body, as JSON. A raw route reads its body itself.
    let has_a_body =
        function.runs == Runs::Exposed && !methods.iter().any(|it| matches!(*it, "get" | "delete"));
    let folders = folders(&item.key.file);
    let body = db.signature_body(&item.key);
    for (param, &written) in function.params.iter().zip(&body.signature_types.params) {
        let error = match folder_of(&folders, &param.name) {
            _ if is_std_named(&param.ty, "Request") => None,
            Some(folder) => misfit(db, folder, param),
            None if has_a_body => None,
            None => without_text_form(db, &param.ty, WrittenIn::Query, print_ty),
        };
        out.extend(error.map(|it| at_type(&item.key, it, written)));
    }
}
