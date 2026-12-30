//! Which markup a browser builds another way than it's written (Compiler → The parse-back check, and Language
//! specification → Markup → Tags, rule 9): the misfits of each body, with what's blamed.
//!
//! - `kinds.rs`: each kind of misfit, and beside each the correct markup that looks most like it.
//! - `everyday_markup.rs`: whole components with the mistakes that are made most, and the same ones mended.
//! - `branches.rs`: mistakes in a branch, in all of them and in only one.
//! - `code_with_errors.rs`: no misfit that only follows from another error.
//! - `whole_shapes.rs`: what the check reads of a body, all of it.
//! - `edits.rs`: which edits give the same shape, so that nothing is checked again.
//! - `used/`: the same where the markup of two bodies meets: a component that doesn't fit where it's used.
//! - `said/`: the sentence of each mistake with its place, and what `laros fix` writes.
//! - `random_markup.rs`: a misfit is found exactly when the page that a browser builds is another one.
//! - `size.rs`: very deep markup, and hundreds of mistakes.
//!
//! That none of the correct programs has a misfit is checked beside them, in `correct_programs`, and that broken code
//! of any kind goes through the check, in `random_projects`.

mod branches;
mod code_with_errors;
mod edits;
mod everyday_markup;
mod finished_page;
mod kinds;
mod random_markup;
mod said;
mod shapes;
mod shown;
mod size;
mod used;
mod whole_shapes;
mod written_markup;
