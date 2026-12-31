//! The types that declarations give, and the errors in them:
//! - Full-structure assertions for `signature`, `type_decl`, `impls_of`, and `inhabited`.
//! - Exact diagnostic assertions for `T001`–`T009` and zero-cascade suppression.
//! - Tables of small files with their errors: interfaces, the members of a union, and names outside the code.
//! - Automated `explain` compilation check for every `T001`–`T009` code.

mod a_currency_behind_its_dot;
mod checks_in_front_of_a_field;
mod defaults_of_parameters;
mod each_name_of_the_library_as_a_type;
mod each_name_of_the_library_as_a_value;
mod errors_in_a_written_type;
mod errors_in_an_impl;
mod explain_examples;
mod impls;
mod impls_of_a_type;
mod inhabited;
mod interfaces;
mod keys_of_maps_and_sets;
mod library_types_with_an_impl_or_a_dot;
mod marked_rows;
mod members_of_a_union;
mod names_of_fields_outside_the_code;
mod one_mistake_one_error;
mod parameters_of_a_page;
mod places_of_a_type;
mod places_of_an_owned_value;
mod types_from_the_address;
mod what_a_declaration_writes_down;
mod what_a_metric_takes;
mod what_a_signature_says;
mod what_a_type_consists_of;
mod what_an_app_has_only_once;
mod what_an_exposed_function_sends;

use std::ops::Range;

use laros_base::{FilePath, ItemKey, ItemKind};
use laros_db::{
    DbLocate, ItemId, LarosDb, TypeDefKeyId, file_diagnostics, file_items, placed_diagnostics,
};
use laros_diagnostics::{Code, CommandKind, Diagnostic, Locate, Message, NoSource};
use laros_hir::{StdId, StdKind};
use laros_types::TypeDefId;

pub fn fp(s: &str) -> FilePath {
    FilePath::new(s).expect("valid test path")
}

pub fn make_db(files: &[(&str, &str)]) -> LarosDb {
    let mut db = LarosDb::new();
    for &(path, src) in files {
        db.set_file(fp(path), src);
    }
    db
}

pub fn item_key_by_name(db: &LarosDb, path: &str, name: &str) -> ItemKey {
    let lf = db.laros_file(&fp(path)).expect("Laros file");
    file_items(db, lf)
        .all_items()
        .find(|i| i.name.as_str() == name)
        .unwrap_or_else(|| panic!("no item `{name}` in `{path}`"))
        .key
        .clone()
}

pub fn item_id_by_name<'db>(db: &'db LarosDb, path: &str, name: &str) -> ItemId<'db> {
    ItemId::new(db, item_key_by_name(db, path, name))
}

pub fn type_def_key_by_name<'db>(db: &'db LarosDb, path: &str, name: &str) -> TypeDefKeyId<'db> {
    TypeDefKeyId::new(db, TypeDefId::Item(item_key_by_name(db, path, name)))
}

pub fn std_id(name: &str) -> StdId {
    StdId::of(name, StdKind::Type)
        .or_else(|| StdId::of(name, StdKind::Api))
        .unwrap_or_else(|| panic!("missing StdId `{name}`"))
}

pub fn impl_keys(db: &LarosDb, path: &str) -> Vec<ItemKey> {
    let lf = db.laros_file(&fp(path)).expect("Laros file");
    file_items(db, lf)
        .items
        .iter()
        .filter(|i| i.kind() == ItemKind::Impl)
        .map(|i| i.key.clone())
        .collect()
}

/// A rendered diagnostic for exact structural comparison in tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedDiag {
    pub code: Code,
    pub file: String,
    pub range: Option<Range<u32>>,
    pub text: Option<String>,
    pub message: String,
    pub fix: String,
}

impl RenderedDiag {
    pub fn expected(
        msg: impl Into<Message>,
        file: &str,
        src: &str,
        needle: &str,
        nth: usize,
    ) -> Self {
        let msg = msg.into();
        let (start, _) = src
            .match_indices(needle)
            .nth(nth)
            .unwrap_or_else(|| panic!("`{needle}` #{nth} not found in `{file}`"));
        let range = start as u32..(start + needle.len()) as u32;
        Self {
            code: msg.code(),
            file: file.to_owned(),
            range: Some(range),
            text: Some(needle.to_owned()),
            message: msg.text(&NoSource),
            fix: msg.help(&NoSource),
        }
    }
}

pub fn render_diags(db: &LarosDb, diags: &[Diagnostic]) -> Vec<RenderedDiag> {
    let locate = DbLocate::new(db);
    diags
        .iter()
        .map(|d| {
            let file = d
                .anchor
                .file()
                .map(|f| f.as_str().to_owned())
                .unwrap_or_default();
            let range = locate
                .range(&d.anchor)
                .map(|r| u32::from(r.start())..u32::from(r.end()));
            let text = range.clone().map(|r| {
                let sf = db
                    .source_file(d.anchor.file().expect("placed anchor has file"))
                    .expect("source file exists");
                sf.text(db)[r.start as usize..r.end as usize].to_owned()
            });
            RenderedDiag {
                code: d.code(),
                file,
                range,
                text,
                message: d.message.text(&locate),
                fix: d.message.help(&locate),
            }
        })
        .collect()
}

pub fn file_diags_rendered(db: &LarosDb, path: &str) -> Vec<RenderedDiag> {
    let lf = db.laros_file(&fp(path)).expect("Laros file");
    render_diags(db, &file_diagnostics(db, lf))
}

pub fn placed_codes(db: &LarosDb) -> Vec<Code> {
    placed_diagnostics(db, CommandKind::Check)
        .into_iter()
        .map(|d| d.code)
        .collect()
}
