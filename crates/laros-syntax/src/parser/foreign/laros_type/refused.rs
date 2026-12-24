//! The types that are refused for a `?` too many, one of which may stand in the next at every
//! level: `List<List<string??>??>??`.
//!
//! Each error says how Laros writes its whole type. So that no level reads the ones inside it again,
//! a type that's written is kept until the one around it is, and stands there as one token.

use laros_base::TextRange;
use laros_diagnostics::enough_to_show;

use crate::parser::Parser;
use crate::parser::foreign::laros_type::{AnyValue, LarosType, write};

/// A refused type, as Laros writes it without its `?`. It's only [as much](enough_to_show) as a
/// message shows, so an edit never writes it.
#[derive(Debug, Clone)]
pub(super) struct RefusedType {
    /// Where it's written, each `?` included.
    pub(super) written: TextRange,
    pub(super) bare: String,
    pub(super) is_function: bool,
}

/// The refused types read so far that stand in no other, in the order of the text.
#[derive(Debug, Default)]
pub(crate) struct RefusedTypes(Vec<RefusedType>);

/// The type in `written`, a part of the refused type `whole` without the `?`s too many, as a message
/// says to write it before its one `?`. `None` where that's how it's written.
pub(crate) fn refused_in_laros(
    p: &mut Parser<'_>,
    written: TextRange,
    whole: TextRange,
) -> Option<String> {
    let refused = &mut p.refused_types.0;
    let first_inside = refused.partition_point(|ty| ty.written.start() < whole.start());
    let inside = refused.split_off(first_inside);
    let LarosType {
        mut bare,
        is_function,
        mut changed,
        lacks,
        ..
    } = write(p, written, AnyValue::AsExample, &inside);
    if lacks.is_some() {
        // No type stands for that one, and its own error says what does.
        (bare, changed) = (p.text()[written].to_owned(), false);
    }
    bare.truncate(enough_to_show(&bare).len());
    let instead = changed.then(|| {
        if is_function {
            format!("({bare})")
        } else {
            bare.clone()
        }
    });
    p.refused_types.0.push(RefusedType {
        written: whole,
        bare,
        is_function,
    });
    instead
}
