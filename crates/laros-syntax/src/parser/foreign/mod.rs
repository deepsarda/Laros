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
//! - [`parse_pair`] reads them, and says what's wrong once.
//! - [`types_behind`] reports a type behind its name, or none, and makes one error of several.
//!
//! A new form of another language's is one more case in the first two. What a place decides for
//! itself is only whether something else could be meant there, as in a body, where a value or a
//! line of text can start the same way.

mod call;
mod colon_eq;
mod examples;
mod laros_type;
mod names;
mod pair;
mod read;
mod report;
mod type_at;
mod types_behind;

pub(crate) use self::call::close_of_type_args;
pub(crate) use self::colon_eq::{at_colon_eq, refuse_colon_of_assignment};
pub(crate) use self::examples::list_to_write;
pub(crate) use self::laros_type::{LarosType, in_laros};
pub use self::names::{TypeInLaros, foreign_type, type_in_laros};
pub(crate) use self::names::{
    is_foreign_function_word, is_foreign_null, is_word_before_a_types, laros_name_in_type,
    laros_name_of,
};
pub(crate) use self::pair::{After, Pair, Place, Takes, Word, is_declaring_word, pair_at};
pub(crate) use self::read::{
    parse_pair, parse_type_in_a_mistake, parse_void_before_name, refuse_declaring_word,
    void_before_name_at,
};
pub(crate) use self::report::value_in_laros;
pub(crate) use self::type_at::{
    Form, TypeAt, is_foreign_word, tokens_range, type_at, type_in_code_at, whole_type_at,
};
pub(crate) use self::types_behind::{
    ReturnType, join_type_errors, join_type_errors_of_function, report_no_return_type,
    report_no_type, report_return_type_behind,
};
pub(crate) use crate::name_case::in_upper_camel_case;
