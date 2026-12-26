//! The notes of the declaration errors, S100 to S119: what stands where it can't, and the fixes
//! that differ from one case of a code to the next.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! declaration_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // Declarations' phrases (S100 to S119).

            // What a declared name lacks before it.

            /// The type of a parameter, a field or a constant.
            Type => "type",
            /// A function's.
            ReturnType => "return type",

            /// `theme dark { … }`.
            ATheme => "a theme",
        }
    };
}
