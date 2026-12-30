//! Every error name resolution finds in a whole project, read through the database: a member of
//! `db`, `env` or `content` that isn't there, what `import * as` reaches, a statement at a file's
//! top level, a name written twice in one list, a name JavaScript has and Laros doesn't, and
//! which unknown names stay quiet beside a declaration that lost its own (Language specification
//! → Modules → Imports, Declarations → Scope; Compiler → 10. The front end → Name resolution).
//!
//! A project is written with each error's place marked, `db.«nope».all()`, and checked against
//! the whole list of its errors: one more, one fewer, or one at another place fails.

mod addresses_without_their_quotes;
mod advice_put_into_the_program;
mod attributes;
mod awaits_outside_of_a_derived;
mod bare_keys_in_braces;
mod bodies_with_very_many_unknown_names;
mod braces_in_page_text;
mod calls_from_elsewhere_after_a_const;
mod capitalized_names_where_no_case_can_stand;
mod children_of_a_layout;
mod code_in_the_messages;
mod colon_equals_in_a_values_place;
mod components_written_as_in_react;
mod config_errors;
mod config_values;
mod correct_code_like_another_languages;
mod correct_code_like_names_from_elsewhere;
mod correct_defaults_unions_and_values;
mod currencies_in_front_of_a_dot;
mod declarations_behind_words_of_other_languages;
mod declarations_in_their_place;
mod declarations_with_a_slip;
mod declarations_without_a_value;
mod default_exports_of_a_package;
mod edits;
mod edits_that_write_the_declaration;
mod empty_import_names;
mod events_that_no_element_sends;
mod first_letters_in_other_files;
mod first_letters_of_names;
mod fragments_of_react;
mod generic_types_of_other_languages;
mod holes_left_open_before_a_quote;
mod html_and_body_tags;
mod import_lists_without_a_comma;
mod import_paths;
mod import_paths_between_folders;
mod import_paths_of_other_tools;
mod imports_from_a_binding_file;
mod imports_of_a_misnamed_file;
mod imports_of_scripts;
mod js_names;
mod lambdas_given_to_words_of_laros;
mod lists_of_many_names;
mod loops_with_track_and_index;
mod lost_names;
mod members_of_a_binding_file;
mod members_without_their_self;
mod misnamed_and_used_above;
mod misnamed_database_files;
mod misspelled_keywords_alone;
mod names_a_lost_one_cannot_be;
mod names_a_package_does_not_have;
mod names_behind_an_else_without_its_if;
mod names_beside_a_type_after_parts;
mod names_declared_as_in_react;
mod names_declared_twice;
mod names_from_elsewhere;
mod names_in_blocks_without_braces_between_tags;
mod names_in_other_files;
mod names_like_a_misspelled_keyword;
mod names_of_a_refused_catch;
mod names_of_fields;
mod names_written_after_react;
mod near_names_of_each_kind;
mod new_before_a_class;
mod new_with_no_class_behind_it;
mod outside_services;
mod packages_that_cannot_be_read;
mod project_members;
mod records_and_maps_in_every_place;
mod refused_declarations;
mod refused_type_parameters;
mod repeated_names;
mod rest_parameters;
mod returns_in_a_body_of_markup;
mod sentences_below_an_open_insertion;
mod setup_statements;
mod several_names_exported_in_one;
mod several_variables_in_one_declaration;
mod stores_named_in_clauses;
mod strings_with_an_f_before_them;
mod tags_of_html_with_a_capital_letter;
mod tags_out_of_a_package;
mod tests_against_undefined;
mod this_and_props_of_react;
mod this_before_a_member;
mod type_in_an_import_list;
mod type_parameters_declared_around;
mod types_and_names_alone_in_a_body;
mod types_and_names_in_every_place;
mod types_in_lowercase;
mod types_of_other_languages;
mod types_of_other_languages_before_a_value;
mod types_of_react_and_the_browser;
mod types_through_star;
mod types_without_a_name;
mod undeclared_names_in_every_place;
mod undefined_as_a_variables_value;
mod unions_with_no_members;
mod unknown_attributes;
mod unknown_types_inside_types_of_other_languages;
mod value_signs;
mod values_behind_is;
mod values_directly_in_a_store;
mod values_taken_apart;
mod values_through_star;
mod variables_declared_in_a_condition;
mod what_a_file_holds;
mod what_a_refused_dotted_name_resolves_to;
mod words_of_laros_called_as_functions;

// What the tests are written with.
mod assertions;
mod but_the_types;
mod common_errors;
mod expected;
mod projects;

pub(crate) use assertions::{
    assert_declares, assert_errors, assert_errors_and_misnamed, assert_no_errors, assert_reported,
    assert_undeclared, compare, variable_to_make,
};
pub(crate) use common_errors::{
    declared, imported, joined_types, leftover, misspelled, near_in_file, no_foreign_type,
    no_foreign_type_like, no_function, no_function_name, no_name_after, no_sign, no_type,
    no_type_near, no_type_parameter, no_value, no_value_at_the_top, not_in_file, not_laros,
    of_word, on_line, only_a_type, sign_behind, unknown, unknown_component, unknown_function,
    unknown_or_text, unknown_tag, wrong_letter,
};
pub(crate) use expected::{Expected, Over, error, error_in_full};
pub(crate) use projects::{Line, errors_as, fp, line_of, project, sentences, unmark};
