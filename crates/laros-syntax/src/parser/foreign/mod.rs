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
//! - [`parse_refused_type`] and [`parse_pair`] read them, and say what's wrong once.
//!
//! A new form of another language's is one more case in the first three. What a place decides for
//! itself is only whether something else could be meant there, as in a body, where a value or a
//! line of text can start the same way.

mod examples;
mod laros_type;
mod names;
mod pair;
mod read;
mod report;
mod type_at;

pub(crate) use self::examples::{MOST_PARTS, in_upper_camel_case, record_example, union_example};
pub(crate) use self::laros_type::{LarosType, in_laros};
pub use self::names::laros_name_in_type;
pub(crate) use self::names::laros_name_of;
pub(crate) use self::pair::{After, Pair, Place, Word, has_value, is_declaring_word, pair_at};
pub(crate) use self::read::{
    at_colon_eq, name_to_write, parse_pair, parse_refused_type, parse_type_in_a_mistake,
    parse_void_before_name, refuse_colon_of_assignment, refuse_declaring_word, report_colon_eq,
    void_before_name_at,
};
pub(crate) use self::report::{
    quote_line, report_no_type, report_type_after, report_undeclared, report_word, report_word_as,
    value_in_laros, written_in,
};
pub(crate) use self::type_at::{Form, TypeAt, tokens_range, type_at, type_in_code_at};
