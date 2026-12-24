//! A type and a name written as in another language: `string[] names`, `name: string | null`,
//! `const int x`, `readonly string a`.
//!
//! "A type and a name written as in another language are one error, the same one wherever a type
//! and a name can stand" (Language specification → Declarations → Scope). So there's one of each
//! part here, and every such place uses them:
//!
//! - [`type_at`] reads a type ahead, however it's written, and [`pair_at`] reads a type and a name
//!   with what stands around them: words before, a type after.
//! - [`in_laros`] writes a type as Laros does.
//! - [`value_type`] has the type of a declaration that says none, as its value shows it.
//! - [`parse_refused_type`] and [`parse_pair`] read them, and say what's wrong once.
//!
//! A new form of another language's is one more case in the first three. What a place decides for
//! itself is only whether something else could be meant there, as in a body, where a value or a
//! line of text can start the same way.

mod call;
mod colon_eq;
mod examples;
mod laros_type;
mod names;
mod none;
mod pair;
mod read;
mod report;
mod stands;
mod type_at;
mod undeclared;
mod value_type;

pub(crate) use self::call::{NamedCall, call_at, close_of_type_args};
pub(crate) use self::colon_eq::{
    at_colon_eq, refuse_colon_of_assignment, refuse_colon_of_statement, report_colon_eq,
};
pub(crate) use self::examples::{fills_a_message, list_to_write, record_example, union_example};
pub(crate) use self::laros_type::{LarosType, RefusedTypes, in_laros, refused_in_laros};
pub use self::laros_type::{TypeTokens, WrittenOut};
pub use self::names::{TypeInLaros, foreign_type, type_in_laros};
pub(crate) use self::names::{
    is_element, is_foreign_function_word, is_foreign_null, is_word_before_a_declaration,
    is_word_before_a_types, laros_name_in_type, laros_name_of,
};
pub(crate) use self::none::{is_foreign_none, is_none_of};
pub(crate) use self::pair::{
    After, Pair, Place, Word, at_foreign_null, has_value, is_declaring_word, pair_at,
};
pub(crate) use self::read::{
    name_to_write, parse_covered_value, parse_pair, parse_pair_of_statement, parse_refused_type,
    parse_type_as_error, parse_type_in_a_mistake, parse_void_before_name, refuse_declaring_word,
    void_before_name_at,
};
pub(crate) use self::report::{
    quote_line, report_no_type, report_no_type_with, report_type_after, report_word,
    report_word_as, value_in_laros, what_to_write, words_before, written_in,
};
pub(crate) use self::stands::Stands;
pub(crate) use self::type_at::{
    Form, TypeAt, is_foreign_word, tokens_range, type_at, type_in_code_at, whole_type_at,
};
pub(crate) use self::undeclared::{Takes, report_undeclared};
pub(crate) use self::value_type::told_by_body;
pub(crate) use crate::name_case::in_upper_camel_case;
