//! Top-level file, import, attribute, type, parameter, and declaration parsers.

mod attributes;
mod body;
mod bounds;
mod config;
mod constants;
mod css_number;
mod dispatch;
mod fields_in_parens;
mod file;
mod foreign_words;
mod function;
mod header;
mod heritage;
mod imports;
mod interface;
mod items;
mod lists;
mod members;
mod nameless;
mod names;
mod newtype;
mod no_item;
mod one_block;
mod params;
mod react;
mod refused;
mod rest_param;
mod script_function;
mod self_param;
mod setup;
mod store;
mod strings;
mod tokens;
mod two_imports;
mod typed_name;
mod types;
mod union;
mod union_member;
mod value_as_body;
mod words_before;

use self::attributes::parse_attributes;
use self::imports::take_word_touching_string;

pub(crate) use self::attributes::parse_attribute;
pub(crate) use self::config::parse_config_entries;
pub(in crate::parser) use self::dispatch::is_declaration_word;
pub(crate) use self::dispatch::{at_declaration, is_declaration_at};
pub(crate) use self::fields_in_parens::fields_after;
pub(crate) use self::file::parse_source_file;
pub(crate) use self::function::parse_function_decl_body;
pub(crate) use self::heritage::{
    JoinedTypes, bump_heritage, bump_types_after_name, end_of_heritage,
};
pub(crate) use self::lists::parse_fields;
pub(crate) use self::names::{parse_name_def, parse_name_ref};
pub use self::no_item::runs_on_a_server;
pub(crate) use self::params::parse_lambda_param_list;
pub(crate) use self::react::{class_at, parse_class};
pub(crate) use self::refused::bump_through_names;
pub(crate) use self::script_function::{
    ScriptFunction, UNTOLD, constant_function_at, end_of_type_params, end_of_where,
    header_after_name, header_of, kept_function_at, opens_params_after, params_in_other_language,
    parse_constant_function, parse_kept_function, returned_in_other_language, type_given_by,
    type_params_after, type_shown_by_body,
};
pub(crate) use self::setup::skip_with_lines_that_go_on;
pub(in crate::parser) use self::strings::string_left_open_at;
pub(crate) use self::typed_name::refuse_question_behind_name;
pub(crate) use self::types::{
    at_type_start, parse_return_type, parse_tested_type, parse_type, parse_type_arg_list,
    parse_type_node, parse_type_of_value,
};
pub(crate) use self::words_before::{
    MOST_WORDS, refuse_words_before_function, skip_words_before_function, words_before_constant,
    words_before_declaration, words_before_function,
};
