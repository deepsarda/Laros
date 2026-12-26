//! Every message of the compiler, in one file for each area. A new one is a few lines in its file, and
//! stands in the list of all of them (`tests/all_messages.rs`).
//!
//! Its name is a type, which takes its words by their names, so the compiler sees one that's wrong or
//! missing (see [`Message`](crate::Message)):
//!
//! ```text
//! S022 { close, open }
//! F007::Near { name, near }
//! ```

// A message is called what its code is, and its holes are the names of its type parameters. The types stand
// only in the call that makes a `Message`, so nothing prints one.
#![allow(
    non_camel_case_types,
    non_upper_case_globals,
    non_snake_case,
    missing_debug_implementations
)]

use crate::MessageRow;

/// The messages of one area. Each code has one, or several with a name for each:
///
/// ```text
/// S022 {
///     holes: [close, open],
///     text: "`«close»` closes nothing",
///     help: ["Remove it."],
///     quick_fix: 0 => "removes it",
/// }
/// F007 {
///     Near { holes: …, text: …, help: … }
///     Unknown { … }
/// }
/// ```
///
/// Words that no sentence says any more stand in `unsaid`, until the code that writes them is gone:
///
/// ```text
/// S024 {
///     holes: [text, fix],
///     unsaid: "«text» «fix»",
///     text: "This looks like text for the page, but only code can stand here",
/// ```
///
/// `unsaid` isn't here to stay. Each step of the clean-up takes the words of its messages out, and its
/// last one, Z1 (what's left of the code that writes advice), takes `unsaid` out as well.
macro_rules! messages {
    ($($code:ident { $($body:tt)* })*) => {
        /// The messages of this file, in its order.
        pub(super) static ROWS: &[&[&$crate::MessageRow]] = &[$(messages!(@rows $code $($body)*)),*];

        $(messages!(@code $code $($body)*);)*
    };
    (@rows $code:ident holes: $($rest:tt)*) => { &[&$code] };
    (@rows $code:ident $($variant:ident { $($body:tt)* })+) => { &[$(&$code::$variant),+] };
    (@code $code:ident holes: $($rest:tt)*) => {
        messages!(@message $code, $code, "", holes: $($rest)*);
    };
    (@code $code:ident $($variant:ident { $($body:tt)* })+) => {
        pub mod $code {
            $(messages!(@message $code, $variant, stringify!($variant), $($body)*);)+
        }
    };
    (
        @message $code:ident, $name:ident, $variant:expr,
        holes: [$($hole:ident),* $(,)?],
        $(unsaid: $unsaid:literal,)?
        text: $text:literal,
        help: [$($help:literal),+ $(,)?],
        $(quick_fix: $line:literal => $writes:literal,)?
    ) => {
        pub struct $name<$($hole),*> {
            $(pub $hole: $hole,)*
        }

        pub static $name: $crate::MessageRow = $crate::MessageRow {
            code: $crate::Code::$code,
            variant: $variant,
            holes: &[$(stringify!($hole)),*],
            text: $text,
            help: &[$($help),+],
            quick_fix: messages!(@quick_fix $($line => $writes)?),
        }
        .checked(concat!($($unsaid)?));

        impl<$($hole: Into<$crate::Arg>),*> From<$name<$($hole),*>> for $crate::Message {
            fn from(words: $name<$($hole),*>) -> Self {
                let $name { $($hole),* } = words;
                Self::new(&$name, Box::new([$($hole.into()),*]))
            }
        }
    };
    (@quick_fix) => { None };
    (@quick_fix $line:literal => $writes:literal) => {
        Some($crate::QuickFixOf { line: $line, writes: $writes })
    };
}

mod brackets;
mod config;
mod declarations;
mod file_contents;
mod files;
mod lines;
mod markup;
mod missing;
mod names;
mod text;
mod types;
mod values;
mod words;

pub use self::{
    brackets::*, config::*, declarations::*, file_contents::*, files::*, lines::*, markup::*,
    missing::*, names::*, text::*, types::*, values::*, words::*,
};

impl MessageRow {
    /// Every message, in the order of the codes, and those of one code as its table has them.
    #[must_use]
    pub fn all() -> Vec<&'static Self> {
        let areas = [
            brackets::ROWS,
            config::ROWS,
            declarations::ROWS,
            file_contents::ROWS,
            files::ROWS,
            lines::ROWS,
            markup::ROWS,
            missing::ROWS,
            names::ROWS,
            text::ROWS,
            types::ROWS,
            values::ROWS,
            words::ROWS,
        ];
        let mut rows: Vec<&Self> = areas.concat().concat();
        rows.sort_by_key(|row| row.code);
        rows
    }
}
