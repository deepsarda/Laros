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

            /// The fix for what has no place there: `«0»` is the text.
            RemoveIt => "Remove `«0»`.",

            /// `theme dark { … }`.
            ATheme => "a theme",
            /// `impl Eq for Money { … }`, whole.
            AnImpl => "an `impl`",
            /// `Paged` in `impl Paged { … }`.
            TheTypeInAnImpl => "the type in an `impl`",
            /// What does the work of a method on every `Paged<T>`.
            WriteAGenericFunction => "Write a generic function instead, like `function boolean isEmpty<T>(Paged<T> page)`.",

            /// The fix for an attribute after `export`: `«0»` is the attribute, and `«1»` the word
            /// it stands after.
            WriteItBefore => "Write `«0»` before `«1»`.",

            /// The fix for a word that touches the string after it: `«0»` is the word.
            SpaceBeforeString => "Put a space after `«0»`: a name that touches a string tags it.",

        }
    };
}
