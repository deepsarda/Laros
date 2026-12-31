//! The types that `infer` gives a body, and its errors:
//! - `fits.rs`: all 12 `fits` rules & `join_types` order-independence.
//! - `infer_core.rs`: complete `InferenceResult` structural assertions & zero leaked `Ty::Var`.
//! - `into_a_union_and_back.rs`: the cases that a value or an error is put in, and those it's read out of.
//! - `matches`: which values the arms of a `match` have to cover, and what their patterns may say.
//! - `narrowing.rs`: flow-sensitive narrowing, combinators, loop invalidation, reactive lifetimes.
//! - `an_if_that_ends_a_block.rs`: an `if` with an `else` as the value of a function, a lambda, an arm or a branch.
//! - `marks_of_reads_and_writes.rs`: which functions need `@reads` or `@writes`, and that none has both.
//! - `where_a_functions_name_goes.rs`: the function of an action or a form, and an exposed one, named or called.
//! - `sessions_and_sources.rs`: a `session` without an end, and a `source` that's more than one call.
//! - `how_long_a_narrowing_lasts.rs`: what a test still says after a branch with an assignment in it.
//! - `tests_that_ended_before_their_value.rs`: the error at each use of a value that may be `null` again.
//! - `narrowing_of_state_and_constants.rs`: what a test says about state, which can change meanwhile, and a constant.
//! - `lost_parts/`: no type error about a part that the parser lost, and every other one stays.
//! - `names_of_other_languages.rs`: `names.push(x)` and the like, each word of the table with its error.
//! - `type_parameters_left_open.rs`: `T013` where nothing gives a type argument, and nowhere else.
//! - `diagnostics.rs`: exact `T010`–`T024` & `L001` diagnostics, triaged mistakes, zero cascades.
//! - `members_of_declarations/`: what a store, a collection, a metric, a cookie and an owned id have behind the `.`.
//! - `fields_named_by_a_field_error.rs`: the `confirm` of `FieldError { field: confirm, … }`, and who makes one.
//! - `fields_of_a_form`: what `form.title` gives, where it goes, and who sets it.
//! - `fields_of_a_head.rs`: what `title:` and the other fields of `head { … }` take, in a page and in a layout.
//! - `names_declared_further_down.rs`: a function called, and a value read by `head`, above the declaration.
//! - `or_and_and_beside_other_values.rs`: `||` in place of `??`, and `&&` in front of a tag.
//! - `packages`: calls into packages whose types are saved, and the values that they give. The browser's own types too.
//! - `binding_files`: what a query in `bindings/` hands back, and what it takes.
//! - `parts_of_a_mut`: who may assign or update a field, an item or an entry, and who may not.
//! - `units.rs`: every operator on every pair of numbers, units, amounts, dates and times.
//! - `dates_and_times_as_text.rs`: `PlainDate due = "2026-10-03"`, and the texts that are no date or time.
//! - `a_type_around_its_text.rs`: `PlainDate("2026-10-03")`, for where nothing says which type is expected.
//! - `braces_behind_a_type_without_fields.rs`: `Weight { value: 5 }` for a newtype, a union and other types.
//! - `cases_behind_their_unions_name.rs`: `Plan.Free`, and a slip in the name of the case.
//! - `cases_without_their_unions_name.rs`: `Free` alone, which the type that's expected says the union of.
//! - `a_case_where_a_type_goes`: `OrderError.Expired x`, where the type is `OrderError`, and other types with a dot.
//! - `cases_inside_another_case`: `Full` alone, where it goes in an `App(Full)`.
//! - `calls_of_a_unions_name.rs`: `Account(asha)`, for where nothing says which type is expected.
//! - `patterns_of_a_regex.rs`: a pattern and its flags, which are written right where `regex` is called.
//! - `chunks_of_a_stream.rs`: what `send(…)` gives in the function of a stream.
//! - `what_send_and_report_take.rs`: the chunk of a `Stream`, the record of a `reports`, and where neither works.
//! - `addresses_as_text.rs`: `href="/about"`, `Url site = "https://example.com"`, and the texts that are no address.
//! - `imported_files.rs`: the type of `import hero from "./hero.png"`, by the kind of file, and where it goes.
//! - `values_as_text.rs`: `Duration wait = "30s"`, `getByRole("button")` and `"Asia/Kolkata"`, and the texts that are none.
//! - `currencies_where_none_is_expected.rs`: `Currency.Inr`, which only a place that expects a currency calls `Inr`.
//! - `withdrawn_currencies.rs`: `Money(500, Bgn)`, and the `@allow` that silences its warning.
//! - `values_of_a_package.rs`: what's allowed on a package's value, and the errors that stay beside one.
//! - `values_that_nearly_fit`: a value that may be `null`, a text for a number, and a missing `Ok( )`.
//! - `the_expected_type.rs`: the places that say which type they want.
//! - `functions_given_to_an_option.rs`: a lambda where there may be none, and where a `void` would be passed.
//! - `plain_values_that_go_stale.rs`: a plain value in a body that reads what changes later.
//! - `defaults.rs`: the default of a parameter, a prop or a field, by the type in front of it.
//! - `calls_to_other_services.rs`: what `http.get<Rate>(url)` and `http.browser` give, and their options.
//! - `values_as_json.rs`: `json.parse<Config>(text)`, and the text that `json.stringify` gives.
//! - `what_a_call_gives`: the value, an `Async` or a `Result`, by the body that calls, and how it's used.
//! - `clauses`: what `requires` and `uses` may name, and a value that's read without one.
//! - `code_that_never_goes_on.rs`: `panic`, `redirect` and the like, and the code behind them.
//! - `keys_in_braces.rs`: what stands in front of a `:` in braces, a field's name or a map's key.
//! - `type_arguments`: what the type parameters of a call, a value and a tag become.
//! - `names_and_options.rs`: the parameters of a call, by position and by name.
//! - `names_of_modules.rs`: a value that's named like a built-in module.
//! - `names_of_types_as_values.rs`: `Admin a = Admin`, where nothing provides an `Admin`.
//! - `files_that_import_from_each_other.rs`: components, functions and constants of files that need one another.
//! - `a_test_with_is.rs`: what `is` may ask, also of a value that may be `null` and behind a first `is`.
//! - `an_item_by_its_index.rs`: what `[0]` gives, and on what it works.
//! - `equality.rs`: what `==` can compare.
//! - `keys_of_maps_and_items_of_sets.rs`: which types can be a key or an item.
//! - `a_misspelled_field_or_prop.rs`: one error for a slip in the name of a field or a prop.
//! - `a_misspelled_option.rs`: the same for the name of an argument, and the quick fix that mends it.
//! - `props_left_out.rs`: which props a tag may leave out, `children` and the slots included.
//! - `a_visitor_who_may_be_missing.rs`: what `uses Viewer?` gives a body.
//! - `an_entry_of_a_map.rs`: the types of a `MapEntry`, by its key and its value.
//! - `parts_of_personal_data.rs`: the label `Pii` on an entry, a match or an item of a labeled value.
//! - `what_a_test_of_personal_data_gives.rs`: what `<`, `==` and `is` give on a `Pii`.
//! - `what_a_lambda_gives/`: `items.map((Item i) => Ok(check(i)?))`, and values like `null` and `[]` beside others.
//! - `personal_data_in_a_lambda.rs`: a `Pii` in the test of `filter`, `find` and the like, in your own functions, and in
//!   the items of a labeled list.
//! - `personal_data_in_an_argument.rs`: `name.endsWith(email)`, and what takes no labeled argument.
//! - `personal_data_in_an_address.rs`: `href="/members/@{user.email}"`, and a `Url` or a `Link` in code.
//! - `where_personal_data_may_not_go.rs`: a reason, a metric, a cookie, an address, a package, and a log, which it may.
//! - `the_text_of_a_password.rs`: where `password.reveal("…")` may stand, and a record with a `Password` in it.
//! - `lists_of_personal_data.rs`: a labeled list, and what `map` and the like give for one.
//! - `what_an_action_runs.rs`: the types of an `Action` and a `Form`, by the function that they run.
//! - `options_of_an_action_and_a_form.rs`: `start:`, `onDone:`, `waiting:` and the others, and a slip in their names.
//! - `what_a_mock_gives.rs`: the value and the states that a `mock` takes.
//! - `what_a_slot_fills.rs`: where a `<slot>` may stand, and a prop that it fills twice or doesn't name.
//! - `what_an_insertion_shows.rs`: the values that `@{ }` between tags can show, and what the others say.
//! - `what_a_text_in_quotes_shows.rs`: the same for a `@{ }` inside a text in quotes.
//! - `what_a_choice_shows.rs`: `@{stock ?? "none"}`, where each value is asked by itself.
//! - `what_nothing_shows.rs`: a value or a tag on a line of its own that isn't on the page.
//! - `who_steers_a_live_value.rs`: `refresh`, `run`, `submit` and the like, which only the owner of the value calls.
//! - `types_that_ship_later.rs`: `Component<P>` and `Locale`, which this version doesn't have.
//! - `everyday_mistakes.rs`: mistakes that look like right code.
//! - `unions_with_a_type_that_is_missing.rs`: the one error where a union names a type that isn't imported yet.
//! - `a_member_with_a_label.rs`: a union with a `type Pii<User>`, whose user is personal data on each way to it.
//! - `a_method_without_its_call.rs`: `return input.trim`, and where a function goes by its name.
//! - `arguments_of_attributes.rs`: what `@rateLimit(…)` and the like take.
//! - `variables_of_env.rs`: the type of `env.name`, and of a default in the config.
//! - `attributes_and_bindings`: what an attribute, `field=`, `class:`, `style:`, `key` and `on:` take in markup.
//! - `where_a_redirect_may_stand.rs`: `redirect` in a page, and what a handler, an action and a server file write.
//! - `http_in_browser_code.rs`: `http`, which a component, a client file and a worker file can't call.
//! - `texts_split_at_nothing.rs`: `split("")`, in place of `characters`.
//! - `tags_that_are_no_component.rs`: a record, a union or a newtype as a tag.
//! - `refs_in_markup.rs`: what `ref=` takes.
//! - `the_language_of_the_page.rs`: `lang` and `dir` on `<html>`.
//! - `programs.rs`: tables of small programs, with the types of all expressions or the exact errors.
//! - `rows_in_a_project.rs`: the same, for rows that need other files beside them.

mod a_case_where_a_type_goes;
mod a_choice_on_a_line_of_its_own;
mod a_lambdas_parameter_without_a_type;
mod a_list_given_to_math;
mod a_member_with_a_label;
mod a_method_without_its_call;
mod a_misspelled_field_or_prop;
mod a_misspelled_option;
mod a_null_beside_other_values;
mod a_result_that_nothing_takes;
mod a_test_with_is;
mod a_type_around_its_text;
mod a_visitor_who_may_be_missing;
mod a_wrong_test_with_is;
mod a_yes_or_no_about_personal_data;
mod addresses_as_text;
mod amounts_and_their_currency;
mod an_entry_by_its_key;
mod an_entry_of_a_map;
mod an_exclamation_mark_before_other_values;
mod an_if_that_ends_a_block;
mod an_index_of_what_may_be_missing;
mod an_item_by_its_index;
mod arguments_of_attributes;
mod arms_that_narrow;
mod attributes_and_bindings;
mod binding_files;
mod braces_behind_a_type_without_fields;
mod calls_of_a_function_that_may_be_null;
mod calls_of_a_unions_name;
mod calls_to_other_services;
mod cases_behind_their_unions_name;
mod cases_inside_another_case;
mod cases_ruled_out;
mod cases_without_their_unions_name;
mod chunks_of_a_stream;
mod clauses;
mod code_that_never_goes_on;
mod compare_of_types_with_an_order;
mod constants_of_a_file_imported_whole;
mod currencies_where_none_is_expected;
mod dates_and_times_as_text;
mod defaults;
mod diagnostics;
mod equality;
mod everyday_mistakes;
mod fallbacks_that_are_never_used;
mod fields_named_by_a_field_error;
mod fields_of_a_form;
mod fields_of_a_head;
mod fields_of_a_union;
mod fields_of_self_after_a_test;
mod files_that_import_from_each_other;
mod fits;
mod functions_given_to_an_option;
mod functions_given_to_sorted;
mod groups_in_a_replacement;
mod how_long_a_narrowing_lasts;
mod http_in_browser_code;
mod imported_files;
mod infer_core;
mod into_a_union_and_back;
mod items_without_an_order;
mod keys_in_braces;
mod keys_in_texts;
mod keys_of_maps_and_items_of_sets;
mod leaving_a_loop;
mod lists_of_personal_data;
mod lists_without_their_nulls;
mod lost_parts;
mod marks_of_reads_and_writes;
mod matches;
mod members_of_declarations;
mod members_that_a_type_argument_makes_alike;
mod messages_of_a_log_line;
mod names_and_options;
mod names_declared_further_down;
mod names_in_another_letter_case;
mod names_of_library_functions;
mod names_of_modules;
mod names_of_modules_as_values;
mod names_of_other_languages;
mod names_of_types_as_values;
mod names_that_are_taken;
mod narrowing;
mod narrowing_of_state_and_constants;
mod options_of_an_action_and_a_form;
mod options_without_a_default;
mod or_and_and_beside_other_values;
mod packages;
mod parts_of_a_mut;
mod parts_of_an_amount;
mod parts_of_personal_data;
mod passwords_that_are_kept;
mod patterns_of_a_regex;
mod personal_data_in_a_lambda;
mod personal_data_in_an_address;
mod personal_data_in_an_argument;
mod places_of_personal_data;
mod plain_values_that_go_stale;
mod programs;
mod props_left_out;
mod reasons_written_out;
mod records_without_fields;
mod refs_in_markup;
mod regressions;
mod rows_in_a_project;
mod sessions_and_sources;
mod soundness;
mod standard_errors_in_a_union;
mod tags_that_are_no_component;
mod tests_of_a_path_with_a_question_mark;
mod tests_that_ended_before_their_value;
mod texts_split_at_nothing;
mod texts_with_personal_data;
mod the_expected_type;
mod the_language_of_the_page;
mod the_text_of_a_password;
mod times_of_timers;
mod totals_of_personal_data;
mod type_arguments;
mod type_parameters_left_open;
mod types_named_like_a_standard_error;
mod types_that_hold_bigger_ones_of_each_other;
mod types_that_ship_later;
mod types_with_too_many_parts;
mod unions_with_a_type_that_is_missing;
mod units;
mod values_as_json;
mod values_as_text;
mod values_of_a_package;
mod values_that_nearly_fit;
mod variables_of_env;
mod variables_of_env_after_a_test;
mod what_a_call_gives;
mod what_a_choice_shows;
mod what_a_lambda_gives;
mod what_a_mock_gives;
mod what_a_slot_fills;
mod what_a_test_of_personal_data_gives;
mod what_a_text_in_quotes_shows;
mod what_an_action_runs;
mod what_an_insertion_shows;
mod what_has_no_written_form;
mod what_nothing_shows;
mod what_only_a_test_may_make;
mod what_send_and_report_take;
mod what_stands_behind_a_question_mark;
mod where_a_functions_name_goes;
mod where_a_redirect_may_stand;
mod where_a_type_parameter_cant_go;
mod where_personal_data_may_not_go;
mod who_steers_a_live_value;
mod withdrawn_currencies;

use std::ops::Range;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, ItemName};
use laros_db::{
    DbLocate, ItemId, LarosDb, TypeDefKeyId, file_exports, file_items, impls_of, infer, inhabited,
    item, package_exports, provided, signature, signature_body, signature_resolution, signed_in,
    type_decl,
};
use laros_diagnostics::{Code, Diagnostic, Locate, Message, NoSource};
use laros_hir::{
    Body, BodyResolution, FileExports, Item, LibraryFile, LibraryOwner, StdId, StdKind,
};
use laros_types::{
    DeclDb, ImplsOf, InferenceResult, InhabitedFn, ItemSignature, MemberRef, PackageExports,
    Provided, SignedIn, Ty, TypeDecl, TypeDefId, saved_file_of,
};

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

pub fn std_id(name: &str) -> StdId {
    StdId::of(name, StdKind::Type)
        .or_else(|| StdId::of(name, StdKind::Api))
        .or_else(|| StdId::of(name, StdKind::Module))
        .unwrap_or_else(|| panic!("missing StdId `{name}`"))
}

/// The declaration of this name, or the `test` with this title.
pub fn item_key(db: &LarosDb, path: &str, name: &str) -> ItemKey {
    let lf = db.laros_file(&fp(path)).expect("Laros file");
    file_items(db, lf)
        .all_items()
        .find(|i| i.name.as_str() == name || i.key.name == ItemName::Test(name.into()))
        .unwrap_or_else(|| panic!("no item `{name}` in `{path}`"))
        .key
        .clone()
}

/// A call of the library's function `name` on a value of the type `owner`: its form with the number
/// `nth`, counted from 0.
pub fn library_function(owner: &str, name: &str, nth: u32, updates: bool) -> MemberRef {
    let file = LibraryFile::of(LibraryOwner::Std(std_id(owner))).expect("a file for the type");
    let mut functions = file.functions().iter();
    let is_it =
        |key: &ItemKey| key.name.ident().is_some_and(|it| it.as_str() == name) && key.nth == nth;
    let function = functions.find(|it| is_it(&it.key));
    MemberRef::StdMember {
        key: function.expect("the function's form").key.clone(),
        updates,
    }
}

pub fn infer_named(db: &LarosDb, path: &str, name: &str) -> Arc<InferenceResult> {
    let res = infer(db, ItemId::new(db, item_key(db, path, name)));
    assert_no_leaked_vars(&res);
    res
}

/// Enforces that ZERO `Ty::Var` may ever escape `infer(item)`.
pub fn assert_no_leaked_vars(res: &InferenceResult) {
    for types in [&res.block, &res.signature] {
        for (id, ty) in types.expr_ty.iter() {
            assert!(
                !ty.contains_var(),
                "leaked Ty::Var in expr_ty[{id:?}]: {ty:?}"
            );
        }
        for (id, ty) in types.pat_ty.iter() {
            assert!(
                !ty.contains_var(),
                "leaked Ty::Var in pat_ty[{id:?}]: {ty:?}"
            );
        }
        for (id, ty) in types.local_ty.iter() {
            assert!(
                !ty.contains_var(),
                "leaked Ty::Var in local_ty[{id:?}]: {ty:?}"
            );
        }
        for (id, inst) in &types.instantiations {
            for ty in &inst.type_args {
                assert!(
                    !ty.contains_var(),
                    "leaked Ty::Var in instantiations[{id:?}]: {ty:?}"
                );
            }
        }
        for (id, tys) in &types.tag_type_args {
            assert!(
                !tys.iter().any(Ty::contains_var),
                "leaked Ty::Var in tag_type_args[{id:?}]: {tys:?}"
            );
        }
        for site in &types.plain_try_sites {
            assert!(
                !site.value_ty.contains_var(),
                "leaked Ty::Var in plain_try_site {site:?}"
            );
        }
        for (id, arm) in &types.arm_narrowings {
            for (_, nar) in arm {
                assert!(
                    !nar.ty.contains_var(),
                    "leaked Ty::Var in arm_narrowings[{id:?}]: {nar:?}"
                );
            }
        }
        for (id, n) in &types.narrowings {
            for (_, nar) in n.if_true.iter().chain(&n.if_false) {
                assert!(
                    !nar.ty.contains_var(),
                    "leaked Ty::Var in narrowing[{id:?}]: {nar:?}"
                );
            }
        }
    }
}

/// Thin `DeclDb` adapter over `LarosDb` for direct `fits` / `join_types` tests.
#[derive(Debug)]
pub struct TestDeclDb<'a>(pub &'a LarosDb);

impl DeclDb for TestDeclDb<'_> {
    fn item(&self, key: &ItemKey) -> Option<Arc<Item>> {
        item(self.0, ItemId::new(self.0, key.clone()))
    }

    fn file_exports(&self, file: &FilePath) -> Option<Arc<FileExports>> {
        let lf = self.0.laros_file(file)?;
        Some(file_exports(self.0, lf))
    }

    fn signature_body(&self, key: &ItemKey) -> Arc<Body> {
        signature_body(self.0, ItemId::new(self.0, key.clone()))
    }

    fn signature_resolution(&self, key: &ItemKey) -> Arc<BodyResolution> {
        signature_resolution(self.0, ItemId::new(self.0, key.clone()))
    }

    fn signature(&self, key: &ItemKey) -> Arc<ItemSignature> {
        signature(self.0, ItemId::new(self.0, key.clone()))
    }

    fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>> {
        type_decl(self.0, ItemId::new(self.0, key.clone()))
    }

    fn impls_of(&self, def: &TypeDefId) -> Arc<ImplsOf> {
        impls_of(self.0, TypeDefKeyId::new(self.0, def.clone()))
    }

    fn package_exports(&self, path: &str) -> Option<Arc<PackageExports>> {
        package_exports(self.0, self.0.source_file(&saved_file_of(path)?)?)
    }

    fn inhabited(&self, def: &TypeDefId) -> InhabitedFn {
        inhabited(self.0, TypeDefKeyId::new(self.0, def.clone()))
    }

    fn provided(&self, def: &TypeDefId) -> Option<Provided> {
        provided(self.0, TypeDefKeyId::new(self.0, def.clone()))
    }

    fn signed_in(&self) -> Arc<SignedIn> {
        signed_in(self.0)
    }
}

/// Rendered diagnostic for exact structural comparison in tests.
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

pub fn infer_diags_rendered(db: &LarosDb, path: &str, name: &str) -> Vec<RenderedDiag> {
    let res = infer_named(db, path, name);
    render_diags(db, &res.diagnostics)
}
