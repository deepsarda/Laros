//! The note catalogue: the fixed notes a chain line or a message can carry, each with holes of
//! its own (Compiler → 12. Diagnostics → What a diagnostic is, `Arg::Note`).
//!
//! A note is named by its [`NoteId`] in a diagnostic, never by its words, so a check makes
//! the value and the catalogue holds the text, as the code table does for messages.

/// Declares the catalogue: one [`NoteId`] per note, with its text.
///
/// It's the last link of a chain: each area's file defines a macro that appends its notes to
/// the ones it's given and calls the next macro named, so every note reaches this one after
/// the `;`.
macro_rules! define_notes {
    (; $( $(#[$doc:meta])* $id:ident => $text:literal, )*) => {
        /// A fixed note, filled from its own arguments when it's printed.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum NoteId {
            $( $(#[$doc])* $id, )*
        }

        impl NoteId {
            /// Every note, in catalogue order.
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            /// The note's text, with a hole `«N»` for each of its arguments. A
            /// [list](NoteId::list) has none: its arguments are its items.
            #[must_use]
            pub const fn text(self) -> &'static str {
                match self {
                    $(Self::$id => $text,)*
                }
            }
        }
    };
}

// The notes, one file per area. Each defines the macro that links it into the chain below,
// which starts with the lists: they're the catalogue's own, read by `NoteId::list`.
#[macro_use]
mod files_and_names;
#[macro_use]
mod syntax;
#[macro_use]
mod declarations;

file_and_name_notes! {
    syntax_notes, declaration_notes, define_notes ;
    // Lists: their arguments are their items, and an empty one prints "nothing".

    /// Names, each in backquotes: "`a`", "`a` and `b`", "`a`, `b` and `c`".
    Names => "",
    /// Names as they are: "a", "a and b", "a, b and c".
    BareNames => "",
    /// Names as they are, after a colon: "a", "a, b", "a, b, c".
    NamesAfterColon => "",
    /// The functions a call runs, in the order it calls them: "sum", "sum, which calls rate".
    CallPath => "",
    /// Lines of help, one for each thing that the reader could have meant.
    Lines => "",
    /// The end of a list cut short, after "and": how many items it leaves out.
    More => "«0» more",
}

/// How a list note joins its items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum List {
    /// Each in backquotes, the last after "and".
    Quoted,
    /// As they are, the last after "and".
    Bare,
    /// As they are, after commas.
    Commas,
    /// As they are, each after "which calls".
    Calls,
    /// As they are, each on a line of its own.
    Lines,
}

impl NoteId {
    /// Whether this note is a list, whose arguments are its items rather than its holes.
    #[must_use]
    pub const fn is_list(self) -> bool {
        self.list().is_some()
    }

    /// How this note joins its items, when it's a list.
    pub(crate) const fn list(self) -> Option<List> {
        if matches!(self, Self::Names) {
            Some(List::Quoted)
        } else if matches!(self, Self::BareNames) {
            Some(List::Bare)
        } else if matches!(self, Self::NamesAfterColon) {
            Some(List::Commas)
        } else if matches!(self, Self::CallPath) {
            Some(List::Calls)
        } else if matches!(self, Self::Lines) {
            Some(List::Lines)
        } else {
            None
        }
    }
}
