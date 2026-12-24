//! The header of a loop or a condition of another language, as a message about it writes it in Laros
//! (Language specification → Statements → Statements of other languages).
//!
//! **Its code is read as [tokens](pieces), so a string or a comment in it is one of them**, whatever
//! it holds: no `;`, bracket or `of` in it is the header's. What a message then shows of someone's
//! code is read back first ([`Parser::kind_of_inserted`](super::Parser::kind_of_inserted)), and is a
//! `…` when Laros may write it some other way: a fix shows only what compiles.

mod advice;
mod angular;
mod condition;
mod counter;
mod header;
mod item;
mod list;
mod membership;
mod names;
mod numbers;
mod operators;
mod pieces;
mod start;
mod tested_types;

use laros_diagnostics::MessageLine;

pub(super) use self::advice::{PairOf, advice_for, is_call_for_pairs, loop_over_pairs};
pub(super) use self::angular::{has_track, tells_positions};
pub(super) use self::condition::{test_at, test_both_ways_at, while_instead};
pub(super) use self::counter::count_instead;
pub(super) use self::header::type_of_item;
pub(super) use self::list::list_to_search;
pub(super) use self::membership::{InLaros, header_in_laros, holds_condition, opposite_in_laros};
pub(super) use self::names::{names_of_catch, one_of, one_of_type};
pub(super) use self::numbers::{DOTS, numbers_in_laros};
pub(super) use self::pieces::Tokens;
pub(super) use self::start::LoopStart;

/// The most characters of the person's own list, type or test that a message writes out: as many as
/// it shows.
const MAX_LIST_CHARS: usize = MessageLine::Fix.most_chars();
