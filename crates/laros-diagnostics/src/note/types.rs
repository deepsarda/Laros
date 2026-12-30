//! The notes of the T area: types.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! type_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // What a `match` leaves out.

            /// The numbers or texts that no arm names, `«0»` being `number` or `string`.
            AnyOther => "any other `«0»`",

            // What tests for a case that's inside another one, where only its name was behind an `is`.

            /// `e == App(Full)`.
            ComparedWithAll => "«0» == «1»",
            /// `e is App`, which says all where the case holds the value itself.
            Tested => "«0» is «1»",
            /// `e is App && e.error is TooLong`.
            TestedInside => "«0» is «1» && «0»«2» is «3»",
            /// `match (e) { Down(Wrapped(Square(side))) => … }`.
            LookedInside => "match («0») { «1» => … }",
            /// One of the places that it could be in.
            WriteThis => "Write `«0»`.",
        }
    };
}
