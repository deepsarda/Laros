//! What the checks of the types inside a body say, in one file for each area.

use crate::MessageRow;

mod attributes;
mod calls;
mod cases;
mod elements;
mod fits;
mod members;
mod operators;
mod results;
mod texts;
mod variables;
mod where_code_runs;

pub use self::{
    attributes::*, calls::*, cases::*, elements::*, fits::*, members::*, operators::*, results::*,
    texts::*, variables::*, where_code_runs::*,
};

/// The messages of each file here.
pub(super) static AREAS: &[&[&[&MessageRow]]] = &[
    attributes::ROWS,
    calls::ROWS,
    cases::ROWS,
    elements::ROWS,
    fits::ROWS,
    members::ROWS,
    operators::ROWS,
    results::ROWS,
    texts::ROWS,
    variables::ROWS,
    where_code_runs::ROWS,
];
