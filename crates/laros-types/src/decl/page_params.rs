//! What fills the parameters of a page: the folders in brackets on its path (Language specification → Components,
//! pages and layouts → Parameters, rule 5).

use laros_base::ItemKey;
use laros_diagnostics::{Anchor, Diagnostic, ItemPart, messages::T044};

use super::signature::ParamSig;

/// Checks that each of `params` has the name of a folder like `[slug]` or `[...path]` on the path of the page `key`.
pub(super) fn check_page_params(key: &ItemKey, params: &[ParamSig], out: &mut Vec<Diagnostic>) {
    let mut path = key.file.segments();
    // A page in any other folder has an error of its own.
    if path.next() != Some("routes") {
        return;
    }
    let folders: Vec<&str> = path
        .filter_map(|it| it.strip_prefix('[')?.strip_suffix(']'))
        .map(|it| it.trim_start_matches("..."))
        .collect();
    let is_filled = |param: &ParamSig| folders.contains(&param.name.as_str());
    let free = folders
        .iter()
        .find(|&&it| params.iter().all(|param| param.name.as_str() != it));
    for (idx, param) in params.iter().enumerate() {
        if param.is_lost || param.name.is_missing() || is_filled(param) {
            continue;
        }
        let name = param.name.as_str();
        let at = Anchor::Item {
            item: key.clone(),
            part: ItemPart::Param(idx as u32),
        };
        out.push(match free {
            Some(&folder) => Diagnostic::new(T044::OtherFolder { name, folder }, at),
            None => Diagnostic::new(T044::NoFolder { name }, at),
        });
    }
}
