//! Top-level file, import, attribute, type, parameter, and declaration parsers.

mod attributes;
mod body;
mod config;
mod constants;
mod css_number;
mod dispatch;
mod file;
mod foreign_types;
mod foreign_words;
mod function;
mod header;
mod imports;
mod items;
mod lists;
mod members;
mod nameless;
mod names;
mod params;
mod refused;
mod setup;
mod store;
mod strings;
mod tokens;
mod typed_name;
mod types;

use self::attributes::parse_attributes;
use self::imports::take_word_touching_string;

pub(crate) use self::attributes::parse_attribute;
pub(crate) use self::config::parse_config_entries;
pub(crate) use self::dispatch::at_declaration;
pub(crate) use self::file::parse_source_file;
pub use self::foreign_types::laros_name_in_type;
pub(crate) use self::foreign_types::{
    allowing_null, laros_name_of, names_in_laros, scan_foreign_names, type_suffix_at,
};
pub(crate) use self::foreign_words::{is_async_before_function, refuse_async_before_function};
pub(crate) use self::function::parse_function_decl_body;
pub(crate) use self::lists::parse_fields;
pub(crate) use self::names::{parse_name_def, parse_name_ref, report_uppercase_constant};
pub(crate) use self::params::parse_lambda_param_list;
pub(crate) use self::refused::bump_through_names;
pub(crate) use self::setup::skip_with_lines_that_go_on;
pub(crate) use self::types::{
    at_type_start, parse_return_type, parse_type, parse_type_arg_list, parse_type_node,
};
