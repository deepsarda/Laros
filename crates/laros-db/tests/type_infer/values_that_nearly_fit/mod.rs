//! A value of the wrong type that's one small step away from the right one: it may be `null`, it's a text where a
//! number goes, it's a moment where a date goes, or it's missing its `Ok( )`. Each says that step. What's further away has the general sentence.

mod case_by_case;
mod fallbacks_of_another_type;
mod lists_of_one_case;
mod null;
mod one_step_away;
mod results;
mod texts_and_numbers;

use laros_diagnostics::messages::T010;

use crate::programs::Says;

/// The general sentence, for a value that isn't nearly right.
fn far_off(found: &str, expected: &str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}
