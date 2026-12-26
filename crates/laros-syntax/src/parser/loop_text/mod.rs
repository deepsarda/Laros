//! A condition of another language, as a message about it writes it in Laros
//! (Language specification → Statements → Statements of other languages).
//!
//! **Its code is read as [tokens](pieces), so a string or a comment in it is one of them**, whatever
//! it holds: no bracket in it is the header's. What a message then shows of someone's
//! code is read back first ([`Parser::kind_of_inserted`](super::Parser::kind_of_inserted)), and is a
//! `…` when Laros may write it some other way: a fix shows only what compiles.

mod condition;
mod membership;
mod names;
mod numbers;
mod operators;
mod pieces;
mod tested_types;

use laros_diagnostics::MessageLine;

pub(super) use self::condition::{test_at, test_both_ways_at};
pub(super) use self::membership::{InLaros, header_in_laros, holds_condition, opposite_in_laros};
pub(super) use self::names::names_of_catch;
pub(super) use self::pieces::Tokens;

/// The most characters of the person's own type or test that a message writes out: as many as
/// it shows.
const MAX_LIST_CHARS: usize = MessageLine::Fix.most_chars();
